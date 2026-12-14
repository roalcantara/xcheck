//! Decides where `next` goes when the command line leaves it out, and parses through it.

use crate::cli::XcCli;
use std::ffi::{OsStr, OsString};
use usage_rs::Flag;
use usage_rs::diagnostic::{self, Style};
use xc_core::words::lex;

/// Parses the process arguments, inserting `next` before a leading filter or one of its flags.
///
/// Every other command line reaches the parser untouched, so its errors, tips and exit codes stay as they are.
///
/// # Errors
/// Returns the rendered parse failure, ready for stderr, when the inserted command line does not parse; the caller
/// exits with status 2. A help or version request is handed back to [`XcCli::parse`], which answers it and exits.
pub fn parse() -> Result<XcCli, String> {
    let argv: Vec<OsString> = std::env::args_os().collect();
    let refs: Vec<&OsStr> = argv.iter().map(OsString::as_os_str).collect();
    let words = refs.get(1..).unwrap_or_default();
    let Some(at) = next_position(words) else {
        return Ok(XcCli::parse());
    };

    let mut implicit: Vec<&OsStr> = Vec::with_capacity(refs.len() + 1);
    implicit.push(refs[0]);
    implicit.extend_from_slice(&words[..at]);
    implicit.push(OsStr::new("next"));
    implicit.extend_from_slice(&words[at..]);

    match XcCli::try_parse_from(&implicit) {
        Ok(cli) => Ok(cli),
        Err(err) => {
            let text = diagnostic::render(XcCli::spec(), &implicit[1..], &err, Style::auto());
            if text.is_empty() {
                // A help or version request: the parser renders it as nothing, so let `parse` take today's path.
                Ok(XcCli::parse())
            } else {
                Err(text)
            }
        }
    }
}

/// Where to insert `next` in the arguments without the program name, or `None` to leave them alone.
///
/// A leading filter (`@web`, `+cli`, `due:eom`) or a flag of `next`'s own implies it. A plain word is read as a
/// command, and anything unrecognised stays with the parser so its error and its tips survive.
fn next_position(args: &[&OsStr]) -> Option<usize> {
    let root = XcCli::command();
    let next = root.subcommands.iter().find(|cmd| cmd.name == "next")?;
    let mut first_flag = None;
    let mut index = 0;
    while let Some(word) = args.get(index) {
        let word = word.to_str()?;

        if let Some(flag) = flag_named(word, root.flags) {
            index = after_flag(args, index, word, flag)?;
            continue;
        }
        if let Some(flag) = flag_named(word, next.flags) {
            first_flag.get_or_insert(index);
            index = after_flag(args, index, word, flag)?;
            continue;
        }

        if word.starts_with('-') && !word.starts_with("-+") && !word.starts_with("-@") {
            return None;
        }
        if !lex(word).is_filter() {
            return None;
        }
        return Some(first_flag.unwrap_or(index));
    }
    first_flag
}

/// The flag `word` names, if any.
fn flag_named<'f>(word: &str, flags: &'f [&'f Flag<'f>]) -> Option<&'f Flag<'f>> {
    let long = word
        .strip_prefix("--")
        .map(|rest| rest.split_once('=').map_or(rest, |(name, _)| name));
    let short = word.strip_prefix('-').and_then(|rest| rest.chars().next());
    flags.iter().copied().find(|flag| {
        long.is_some_and(|long| flag.longs.contains(&long))
            || short.is_some_and(|short| flag.shorts.iter().any(|&b| char::from(b) == short))
    })
}

/// The index of the word after the flag at `index`, or `None` when a value it needs is missing.
fn after_flag(args: &[&OsStr], index: usize, word: &str, flag: &Flag<'_>) -> Option<usize> {
    if flag.takes_value && !attached(word, flag) {
        return args.get(index + 1).map(|_| index + 2);
    }
    Some(index + 1)
}

/// Whether `word` carries the flag's value in the same argument (`--file=x`, `-fx`).
fn attached(word: &str, flag: &Flag<'_>) -> bool {
    if let Some(rest) = word.strip_prefix("--") {
        return flag.longs.iter().any(|long| rest.starts_with(&format!("{long}=")));
    }
    let Some(rest) = word.strip_prefix('-') else {
        return false;
    };
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    chars.next().is_some() && flag.shorts.iter().any(|&short| char::from(short) == first)
}
