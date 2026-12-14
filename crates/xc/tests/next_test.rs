//! Integration tests for `xc next` (alias `nx`), covering every stress-story moment (1–14).

use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;
use unicode_width::UnicodeWidthStr;

const FIXTURE: &str = include_str!("../../xc-core/tests/fixtures/next.yaml");
const TODAY: &str = "2026-12-03";

struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn run_xc(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_xc"))
        .args(args)
        .current_dir(dir)
        .env("XC_TODAY", TODAY)
        .env_remove("XC_FILE")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("COLUMNS")
        .envs(envs.iter().copied())
        .output()
        .expect("xc binary runs");
    Run {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

fn run_table(dir: &Path, args: &[&str], cols: &str) -> Run {
    run_xc(dir, args, &[("CLICOLOR_FORCE", "1"), ("COLUMNS", cols)])
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn fixture_dir() -> TempDir {
    let dir = tempfile::tempdir().expect("temp dir");
    fs::write(dir.path().join("TODO.yaml"), FIXTURE).expect("write fixture");
    dir
}

fn strip_sgr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn raw_ids(stdout: &str) -> Vec<&str> {
    stdout.lines().filter_map(|line| line.split('\t').next()).collect()
}

#[test]
fn s01_default_table() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx"], "120");
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    assert_eq!(run.stderr, "");
    insta::assert_snapshot!("next_default_table", run.stdout);
}

#[test]
fn s02_long_table() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx", "-l"], "120");
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    insta::assert_snapshot!("next_long_table", run.stdout);
}

#[test]
fn s03_project_filters() {
    let dir = fixture_dir();
    let acme = run_xc(dir.path(), &["nx", "@acme", "--raw"], &[]);
    assert_eq!(raw_ids(&acme.stdout), ["aaaa", "cccc", "dddd"]);

    let agentic = run_xc(dir.path(), &["nx", "@dots.agentic", "--raw"], &[]);
    assert_eq!(raw_ids(&agentic.stdout), ["jjjj"]);

    let both = run_xc(dir.path(), &["nx", "@dots", "@acme", "--raw"], &[]);
    assert_eq!(raw_ids(&both.stdout).len(), 6);
}

#[test]
fn s04_tag_and_meta() {
    let dir = fixture_dir();
    let r1 = run_xc(dir.path(), &["nx", "+series", "purposes:branding", "--raw"], &[]);
    assert_eq!(raw_ids(&r1.stdout), ["bbbb"]);

    let r2 = run_xc(dir.path(), &["nx", "lead:showcase", "--raw"], &[]);
    assert_eq!(raw_ids(&r2.stdout), ["eeee"]);
}

#[test]
fn s05_empty() {
    let dir = fixture_dir();
    let run = run_xc(dir.path(), &["nx", "@nope"], &[]);
    assert_eq!(run.code, 0);
    assert_eq!(run.stdout, "No tasks found.\n");
}

#[test]
fn s06_search() {
    let dir = fixture_dir();
    let raw = run_xc(dir.path(), &["nx", "résumé", "--raw"], &[]);
    assert_eq!(raw_ids(&raw.stdout), ["ffff"]);

    let table = run_table(dir.path(), &["nx", "résumé"], "120");
    assert_eq!(table.code, 0);
    assert!(
        table.stdout.contains("\u{1b}[4;") || table.stdout.contains(";4;"),
        "expected underline SGR 4 in: {}",
        table.stdout
    );
    insta::assert_snapshot!("next_search_underline", table.stdout);

    let empty = run_xc(dir.path(), &["nx", "term", "+series", "+foo", "@dots", "@acme"], &[]);
    assert_eq!(empty.code, 0);
    assert_eq!(empty.stdout, "No tasks found.\n");
}

#[test]
fn s07_long_description_cut() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx"], "120");
    assert_eq!(run.code, 0);
    let ffff_line = run.stdout.lines().map(strip_sgr).find(|line| line.contains("ffff"));
    assert!(ffff_line.is_some(), "missing ffff row");
    if let Some(line) = ffff_line {
        assert_eq!(UnicodeWidthStr::width(line.as_str()), 120);
        assert!(
            line.trim_end().ends_with("+alpha +beta +gamma +delta"),
            "unexpected ffff line: {line}"
        );
    }
}

#[test]
fn s08_many_tags_long() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx", "-l"], "120");
    assert_eq!(run.code, 0);
    let ffff_line = run.stdout.lines().map(strip_sgr).find(|line| line.contains("ffff"));
    assert!(ffff_line.is_some());
    if let Some(line) = ffff_line {
        assert!(
            line.contains("+alpha +beta +ga…"),
            "expected truncated tags cell in: {line}"
        );
    }
}

#[test]
fn s09_long_project_cut() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx"], "120");
    assert_eq!(run.code, 0);
    let kkkk_line = run.stdout.lines().map(strip_sgr).find(|line| line.contains("kkkk"));
    assert!(kkkk_line.is_some());
    if let Some(line) = kkkk_line {
        assert!(
            line.contains("@a-very-long-…"),
            "expected 14-cell truncated project in: {line}"
        );
    }
}

#[test]
fn s10_wide_text_alignment() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx"], "120");
    assert_eq!(run.code, 0);
    for line in run.stdout.lines() {
        let plain = strip_sgr(line);
        assert_eq!(UnicodeWidthStr::width(plain.as_str()), 120, "misaligned line: {plain}");
    }
}

#[test]
fn s11_odd_values() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx", "-l"], "120");
    assert_eq!(run.code, 0);
    let lines: Vec<String> = run.stdout.lines().map(strip_sgr).collect();
    let eeee = lines.iter().find(|l| l.contains("eeee"));
    let ffff = lines.iter().find(|l| l.contains("ffff"));
    assert!(eeee.is_some_and(|l| l.contains("-3.2")));
    assert!(ffff.is_some_and(|l| l.contains("    -     -    ")));
}

#[test]
fn s12_narrow_80() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx", "-l"], "80");
    assert_eq!(run.code, 0);
    let mut lines = run.stdout.lines().map(strip_sgr);
    let header = lines.next().unwrap_or_default();
    assert!(!header.contains("WHY"), "header should drop WHY: {header}");
    assert!(!header.contains("TAGS"), "header should drop TAGS: {header}");
    assert!(UnicodeWidthStr::width(header.as_str()) <= 80);
    for line in lines {
        assert!(
            UnicodeWidthStr::width(line.as_str()) <= 80,
            "line exceeded 80 cells: {line}"
        );
    }
}

#[test]
fn s13_pipe_raw_json() {
    let dir = fixture_dir();
    let piped = run_xc(dir.path(), &["nx"], &[]);
    let raw = run_xc(dir.path(), &["nx", "--raw"], &[]);
    assert_eq!(piped.code, 0);
    assert_eq!(piped.stdout, raw.stdout);

    let bbbb = raw.stdout.lines().find(|l| l.starts_with("bbbb\t"));
    assert_eq!(
        bbbb,
        Some("bbbb\tL\t\t@dots.blog\t(doing) Series: account-wide numbers +series")
    );

    let json = run_xc(dir.path(), &["nx", "--json"], &[]);
    assert_eq!(json.code, 0);
    let parsed: Result<Vec<serde_json::Value>, _> = serde_json::from_str(&json.stdout);
    assert!(parsed.as_ref().is_ok_and(|v| v.len() == 11));

    let empty_json = run_xc(dir.path(), &["nx", "--json", "@nope"], &[]);
    assert_eq!(empty_json.code, 0);
    assert_eq!(empty_json.stdout.trim(), "[]");
}

#[test]
fn s14_outside_folder() {
    let dir = tempfile::tempdir();
    assert!(dir.is_ok());
    if let Ok(dir) = dir {
        let run = run_xc(dir.path(), &["nx"], &[]);
        assert_eq!(run.code, 1);
        assert_eq!(run.stderr.trim(), "error: no TODO file found in directory");
    }
}

#[test]
fn sanitised_row() {
    let dir = fixture_dir();
    let raw = run_xc(dir.path(), &["nx", "--raw"], &[]);
    let raw_llll = raw.stdout.lines().find(|l| l.starts_with("llll\t"));
    assert!(raw_llll.is_some());
    if let Some(line) = raw_llll {
        assert!(!line.contains('\u{1b}'));
        assert!(!line.contains('\n'));
    }

    let table = run_table(dir.path(), &["nx"], "120");
    let table_llll = table.stdout.lines().map(strip_sgr).find(|l| l.contains("llll"));
    assert!(table_llll.is_some());
    if let Some(line) = table_llll {
        assert!(!line.contains('\u{1b}'));
        assert!(!line.contains('\n'));
    }
}

#[test]
fn tags_longer_than_room() {
    let dir = fixture_dir();
    let run = run_table(dir.path(), &["nx"], "60");
    assert_eq!(run.code, 0);
    for line in run.stdout.lines() {
        let plain = strip_sgr(line);
        assert!(
            UnicodeWidthStr::width(plain.as_str()) <= 60,
            "line exceeded 60 cells: {plain}"
        );
    }
}

#[test]
fn tiny_window() {
    let dir = fixture_dir();
    let run = run_xc(dir.path(), &["nx", "-l"], &[("CLICOLOR_FORCE", "1"), ("COLUMNS", "20")]);
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
}

#[test]
fn in_progress_first_in_raw_and_json() {
    let dir = fixture_dir();
    let raw = run_xc(dir.path(), &["nx", "--raw"], &[]);
    assert_eq!(raw_ids(&raw.stdout).first(), Some(&"bbbb"));
    let json = run_xc(dir.path(), &["nx", "--json"], &[]);
    let parsed: Vec<serde_json::Value> = serde_json::from_str(&json.stdout).unwrap_or_default();
    assert_eq!(parsed.first().and_then(|t| t["id"].as_str()), Some("bbbb"));
}

#[test]
fn due_tags_from_the_cli() {
    let dir = fixture_dir();
    let run = run_xc(dir.path(), &["nx", "+TODAY", "+OVERDUE", "--raw"], &[]);
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    assert_eq!(raw_ids(&run.stdout), ["aaaa", "cccc", "jjjj"]);
    let tomorrow = run_xc(dir.path(), &["nx", "+TOMORROW", "--raw"], &[("XC_TODAY", "2026-12-01")]);
    assert_eq!(raw_ids(&tomorrow.stdout), ["cccc"]);
    let none = run_xc(dir.path(), &["nx", "+TOMORROW"], &[]);
    assert_eq!((none.code, none.stdout.as_str()), (0, "No tasks found.\n"));
}

#[test]
fn named_dates_filter() {
    let dir = fixture_dir();
    let run = run_xc(dir.path(), &["nx", "+EOM", "--raw"], &[]);
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    assert_eq!(raw_ids(&run.stdout), ["dddd", "jjjj"]);
}

#[test]
fn exclusion_and_missing_from_cli() {
    let dir = fixture_dir();
    let run = run_xc(dir.path(), &["nx", "@dots", "-+series", "no:due", "--raw"], &[]);
    assert_eq!(run.code, 0, "stderr: {}", run.stderr);
    assert_eq!(raw_ids(&run.stdout), ["mmmm"]);

    let excl_proj = run_xc(dir.path(), &["nx", "-@acme", "-@dots", "no:tags", "--raw"], &[]);
    assert_eq!(excl_proj.code, 0, "stderr: {}", excl_proj.stderr);
    assert_eq!(raw_ids(&excl_proj.stdout), ["iiii", "kkkk", "eeee", "llll"]);
}

#[test]
fn sort_word_and_flag_match() {
    let dir = fixture_dir();
    let by_word = run_xc(dir.path(), &["nx", "sort:due+", "--raw"], &[]);
    let by_flag = run_xc(dir.path(), &["nx", "--sort", "due+", "--raw"], &[]);
    assert_eq!(by_word.code, 0, "stderr: {}", by_word.stderr);
    assert_eq!(by_flag.code, 0, "stderr: {}", by_flag.stderr);
    assert_eq!(by_word.stdout, by_flag.stdout);
    assert_eq!(
        raw_ids(&by_word.stdout),
        [
            "aaaa", "cccc", "jjjj", "dddd", "iiii", "kkkk", "bbbb", "eeee", "ffff", "llll", "mmmm"
        ]
    );
}

#[test]
fn bare_xc_runs_next() {
    let dir = fixture_dir();
    for envs in [&[][..], &[("CLICOLOR_FORCE", "1"), ("COLUMNS", "120")][..]] {
        let bare = run_xc(dir.path(), &[], envs);
        let next = run_xc(dir.path(), &["next"], envs);
        assert_eq!(bare.code, 0, "stderr: {}", bare.stderr);
        assert_ne!(bare.stdout, "");
        assert_eq!(bare.stdout, next.stdout);
        assert_eq!(bare.stderr, next.stderr);
    }
}

#[test]
fn filters_and_flags_imply_next() {
    let dir = fixture_dir();
    let cases: [(&[&str], &[&str]); 14] = [
        (&["+series"], &["next", "+series"]),
        (&["-+series"], &["next", "-+series"]),
        (&["-@dots"], &["next", "-@dots"]),
        (&["@dots", "account"], &["next", "@dots", "account"]),
        (&["no:due"], &["next", "no:due"]),
        (&["-l"], &["next", "-l"]),
        (&["--json"], &["next", "--json"]),
        (&["--sort", "due", "+series"], &["next", "--sort", "due", "+series"]),
        (&["--sort=due"], &["next", "--sort=due"]),
        (&["-f", ".", "+series"], &["-f", ".", "next", "+series"]),
        (&["+series", "-f", "."], &["next", "+series", "-f", "."]),
        (&["-lf", ".", "+series"], &["next", "-lf", ".", "+series"]),
        (&["-lf."], &["next", "-lf."]),
        (&["+series", "--", "account"], &["next", "+series", "--", "account"]),
    ];
    for (implied, named) in cases {
        let (implied_run, named_run) = (run_xc(dir.path(), implied, &[]), run_xc(dir.path(), named, &[]));
        assert_eq!(implied_run.code, 0, "{implied:?}: {}", implied_run.stderr);
        assert_ne!(
            implied_run.stdout, "No tasks found.\n",
            "{implied:?} must match something"
        );
        assert_eq!(implied_run.stdout, named_run.stdout, "{implied:?}");
    }
    let bad_date = run_xc(dir.path(), &["due:nope"], &[]);
    assert_eq!(bad_date.code, 1);
    assert!(bad_date.stderr.starts_with("error: invalid date 'nope'"));
}

#[test]
fn mistyped_commands_stay_errors() {
    let dir = fixture_dir();
    let cases: [&[&str]; 23] = [
        &["nxt"],
        &["dnoe", "bbbb"],
        &["bbbb"],
        &[":bbbb"],
        &["%16"],
        &["fix login"],
        &[""],
        &["-f", ".", "nxt"],
        &["--json", "nxt"],
        &["--json", "list"],
        &["-l", "next"],
        &["--bogus"],
        &["--sort"],
        &["-f"],
        &["+series", "--help"],
        // A command after a filter, or joined to its ID, must not pass for a search that finds nothing.
        &["+series", "done", "bbbb"],
        &["@dots", "--raw", "add", "Fix login"],
        &["+series", "nx"],
        &["done:bbbb"],
        &["+series", "--jsno"],
        &["-lx"],
        &["-lf"],
        &["-"],
    ];
    for args in cases {
        let run = run_xc(dir.path(), args, &[]);
        assert_eq!(run.code, 2, "{args:?}: {}", run.stdout);
        assert_eq!(run.stdout, "", "{args:?}");
        assert!(run.stderr.starts_with("error: "), "{args:?}: {}", run.stderr);
    }
    let typo = run_xc(dir.path(), &["nxt"], &[]);
    assert!(typo.stderr.contains("unrecognized subcommand 'nxt'"));
    assert!(
        typo.stderr.contains("'next'"),
        "the parser's tip stays: {}",
        typo.stderr
    );
}

#[test]
fn implied_next_respects_the_file_target() {
    let dir = fixture_dir();
    for (args, envs) in [
        (&["-f", "+series"][..], &[][..]),
        (&["+series"][..], &[("XC_FILE", "gone")][..]),
    ] {
        let run = run_xc(dir.path(), args, envs);
        assert_eq!(run.code, 1, "{args:?}");
        assert!(
            run.stderr.starts_with("error: no such directory"),
            "{args:?}: {}",
            run.stderr
        );
    }
}

#[test]
fn sort_conflict_errors() {
    let dir = fixture_dir();
    let both = run_xc(dir.path(), &["nx", "--sort", "due+", "sort:due+"], &[]);
    assert_eq!(both.code, 1);
    assert_eq!(both.stderr, "error: sort set twice: --sort and sort:due+\n");

    let two_words = run_xc(dir.path(), &["nx", "sort:a", "sort:b"], &[]);
    assert_eq!(two_words.code, 1);
    assert_eq!(two_words.stderr, "error: sort set twice: sort:a and sort:b\n");
}
