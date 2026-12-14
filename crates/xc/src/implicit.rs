//! Decides where `next` goes when the command line leaves it out, and parses through it.

use crate::cli::XcCli;
use std::ffi::{OsStr, OsString};
use usage_rs::Flag;
use usage_rs::diagnostic::{self, Style};
use xc_core::words::{Word, lex};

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
/// A leading filter (`@web`, `+cli`, `due:eom`) or a flag of `next`'s own implies it. Text may follow a filter, but a
/// command name may not, nor a filter be keyed by one (`done:GWY9`): those are mistakes, and a search that finds nothing
/// would hide them. Anything unrecognised stays with the parser, so its error and its tips survive.
fn next_position(args: &[&OsStr]) -> Option<usize> {
    let root = XcCli::command();
    let next = root.subcommands.iter().find(|cmd| cmd.name == "next")?;
    let is_command = |name: &str| {
        root.subcommands
            .iter()
            .any(|cmd| cmd.name == name || cmd.aliases.contains(&name))
    };
    let mut position = None;
    let mut filtered = false;
    let mut index = 0;
    while let Some(arg) = args.get(index) {
        let arg = arg.to_str()?;
        let is_sigil = arg.starts_with("-+") || arg.starts_with("-@");
        if arg.starts_with('-') && arg != "--" && !is_sigil {
            let flags = read_flags(arg, root.flags, next.flags)?;
            if flags.any_of_next {
                position.get_or_insert(index);
            }
            index += if flags.value_follows { 2 } else { 1 };
            continue;
        }
        let word = lex(arg);
        if let Word::Text(name) | Word::Meta { key: name, .. } = &word
            && is_command(name)
        {
            return None;
        }
        if !word.is_filter() {
            return position.filter(|_| filtered);
        }
        filtered = true;
        position.get_or_insert(index);
        index += 1;
    }
    // Past the end, the last flag is missing its value.
    position.filter(|_| index == args.len())
}

/// What one flag argument holds: `--long`, `--long=value`, or short flags, bundled (`-lf`) or with a value (`-fx`).
struct Flags {
    any_of_next: bool,
    value_follows: bool,
}

/// Reads `arg` as flags of the root or of `next`, or `None` when it holds any other.
fn read_flags(arg: &str, root: &[&Flag<'_>], next: &[&Flag<'_>]) -> Option<Flags> {
    let find = |matches: &dyn Fn(&Flag<'_>) -> bool| {
        let in_root = root
            .iter()
            .find(|flag| matches(flag))
            .map(|flag| (flag.takes_value, false));
        in_root.or_else(|| {
            next.iter()
                .find(|flag| matches(flag))
                .map(|flag| (flag.takes_value, true))
        })
    };
    if let Some(long) = arg.strip_prefix("--") {
        let (name, attached) = long.split_once('=').map_or((long, false), |(name, _)| (name, true));
        let (takes_value, any_of_next) = find(&|flag| flag.longs.contains(&name))?;
        return Some(Flags {
            any_of_next,
            value_follows: takes_value && !attached,
        });
    }
    let shorts = arg.strip_prefix('-').filter(|rest| !rest.is_empty())?.as_bytes();
    let mut any_of_next = false;
    for (at, short) in shorts.iter().enumerate() {
        let (takes_value, of_next) = find(&|flag| flag.shorts.contains(short))?;
        any_of_next |= of_next;
        if takes_value {
            // The rest of the argument, if any, is the value.
            return Some(Flags {
                any_of_next,
                value_follows: at + 1 == shorts.len(),
            });
        }
    }
    Some(Flags {
        any_of_next,
        value_follows: false,
    })
}
