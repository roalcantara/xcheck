//! Golden output of every `xc` subcommand: stdout, stderr and exit code, byte for byte.
//!
//! These snapshots pin today's behaviour so refactors can prove they changed nothing. Output is piped, so it carries no
//! colour; `colour_forced` pins the ANSI codes.

use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

/// Two open tasks with fixed IDs, in xc's own Markdown format.
const FIXTURE: &str = "<!-- todo-project: fixture -->

# Tasks

- [ ] aaaa **-** First task
  - **Priority**: medium
  - **Tags**: setup

- [ ] bbbb **-** Second task
  - **Priority**: high
  - **Tags**: setup, docs

# Actors

# Comments
";

/// One finished `xc` invocation.
struct Run {
    code: i32,
    stdout: String,
    stderr: String,
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn xc_with_env(dir: &Path, args: &[&str], envs: &[(&str, &str)]) -> Run {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xc"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE")
        .env_remove("XC_FILE")
        .env_remove("XC_TODAY");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let output = cmd.output().expect("xc binary runs");
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn xc(dir: &Path, args: &[&str]) -> Run {
    xc_with_env(dir, args, &[])
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn empty_dir() -> TempDir {
    tempfile::tempdir().expect("temp dir")
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn fixture_dir() -> TempDir {
    let dir = empty_dir();
    fs::write(dir.path().join("TODO.md"), FIXTURE).expect("write fixture");
    dir
}

/// One task in `TODO.yaml`, and nothing else so the store infers YAML-only. `extra` is inserted verbatim as task
/// fields (indented two spaces), or `""` for none.
#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn yaml_dir(extra: &str) -> TempDir {
    let dir = empty_dir();
    let content = format!(
        "tasks:\n- id: aaaa\n  status: Todo\n  description: First task\n{extra}\nactors: []\ncomments: []\nproject: fixture\n"
    );
    fs::write(dir.path().join("TODO.yaml"), content).expect("write yaml fixture");
    dir
}

/// Replaces the temp dir (both spellings macOS uses) and every newly generated task ID with stable placeholders.
fn redact(text: &str, dir: &Path) -> String {
    let mut text = text.to_owned();
    if let Ok(canonical) = dir.canonicalize() {
        text = text.replace(&canonical.display().to_string(), "[DIR]");
    }
    text = text.replace(&dir.display().to_string(), "[DIR]");
    // A release bump must not fail the snapshots: redact exact "xc <version>" lines and
    // 'version "<version>"' tokens without altering other numeric occurrences.
    let version = env!("CARGO_PKG_VERSION");
    let version_token = format!("version \"{version}\"");
    text = text.replace(&version_token, "version \"[VERSION]\"");
    let xc_line = format!("xc {version}");
    let mut lines = Vec::new();
    for line in text.split('\n') {
        if line == xc_line {
            lines.push("xc [VERSION]".to_string());
        } else {
            lines.push(line.to_string());
        }
    }
    text = lines.join("\n");
    let ids: Vec<String> = text
        .match_indices("Added task #")
        .filter_map(|(at, marker)| text.get(at + marker.len()..at + marker.len() + 4))
        .map(str::to_owned)
        .collect();
    for id in ids {
        text = text.replace(&id, "[ID]");
    }
    let comment_ids: Vec<String> = text
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("    #")?;
            let id = rest.split_whitespace().next()?;
            if id.len() == 4 { Some(id.to_string()) } else { None }
        })
        .collect();
    for id in comment_ids {
        text = text.replace(&format!("    #{id} "), "    #[ID] ");
    }
    text
}

fn append_run(out: &mut String, args: &[&str], run: &Run) {
    let _ = write!(
        out,
        "$ xc {}\ncode: {}\n--- stdout\n{}--- stderr\n{}\n",
        args.join(" "),
        run.code,
        run.stdout,
        run.stderr
    );
}

fn transcript_with_env(dir: &Path, commands: &[&[&str]], envs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for args in commands {
        let run = xc_with_env(dir, args, envs);
        append_run(&mut out, args, &run);
    }
    redact(&out, dir)
}

/// Runs each command in order in `dir` and renders them as one transcript.
fn transcript(dir: &Path, commands: &[&[&str]]) -> String {
    transcript_with_env(dir, commands, &[])
}

fn snap_empty(name: &str, commands: &[&[&str]]) {
    let dir = empty_dir();
    insta::assert_snapshot!(name, transcript(dir.path(), commands));
}

fn snap_fixture(name: &str, commands: &[&[&str]]) {
    let dir = fixture_dir();
    insta::assert_snapshot!(name, transcript(dir.path(), commands));
}

#[test]
fn init_modes() {
    snap_empty("init_md", &[&["init", "--md", "--project", "demo"]]);
    snap_empty("init_yaml", &[&["init", "--yaml", "--project", "demo"]]);
    snap_empty("init_both", &[&["init", "--both", "--project", "demo"]]);
}

#[test]
fn init_existing_without_force() {
    snap_fixture(
        "init_existing_without_force",
        &[&["init", "--md"], &["init", "--md", "--force"]],
    );
}

#[test]
fn add_variants() {
    snap_fixture("add_positional", &[&["add", "Third task"]]);
    snap_fixture("add_legacy_task_flag", &[&["add", "--task", "Third task"]]);
    snap_fixture(
        "add_with_meta_and_tags",
        &[
            &[
                "add",
                "Third task",
                "-p",
                "low",
                "-t",
                "a,b",
                "-d",
                "2026-12-01",
                "--position",
                "src/x.rs:1",
            ],
            &["list"],
        ],
    );
    snap_fixture(
        "add_comment_to_task_id",
        &[&["add", "--task-id", "aaaa", "-c", "A note"], &["show", "aaaa"]],
    );
}

#[test]
fn add_words() {
    let dir = yaml_dir("");
    let envs = [("XC_TODAY", "2026-11-28")];
    let add_args = [
        "add",
        "Fix",
        "login",
        "redirect",
        "+bug",
        "@acme.web",
        "+EOW",
        "%16",
        ":aaaa",
    ];
    let add_run = xc_with_env(dir.path(), &add_args, &envs);
    assert_eq!(add_run.code, 0, "stderr: {}", add_run.stderr);
    let new_id = add_run
        .stdout
        .split("Added task #")
        .nth(1)
        .and_then(|s| s.get(..4))
        .expect("new task id");
    let show_args = ["show", new_id];
    let show_run = xc_with_env(dir.path(), &show_args, &envs);
    assert_eq!(show_run.code, 0, "stderr: {}", show_run.stderr);
    let mut out = String::new();
    append_run(&mut out, &add_args, &add_run);
    append_run(&mut out, &show_args, &show_run);
    insta::assert_snapshot!("add_words", redact(&out, dir.path()));
}

#[test]
fn update_task() {
    snap_fixture(
        "update",
        &[
            &[
                "update",
                "aaaa",
                "-d",
                "Renamed",
                "-p",
                "high",
                "--tag",
                "docs",
                "--due",
                "2026-12-01",
            ],
            &["show", "aaaa"],
        ],
    );
}

#[test]
fn update_words() {
    let dir = yaml_dir("  tags:\n  - bug\n  project: acme.web\n");
    let cmds: &[&[&str]] = &[
        &[
            "update",
            "aaaa",
            "+ux",
            "-+bug",
            "@acme.ops",
            "+TOMORROW",
            "%5",
            "-a",
            "Moved after review",
            "-s",
            "in-progress",
        ],
        &["show", "aaaa"],
    ];
    insta::assert_snapshot!(
        "update_words",
        transcript_with_env(dir.path(), cmds, &[("XC_TODAY", "2026-11-28")])
    );
}

#[test]
fn next_sorted() {
    let dir = empty_dir();
    let yaml = "\
project: sort-demo
tasks:
  - id: aaaa
    status: Todo
    priority: Medium
    due: \"2026-12-05\"
    description: Later task
    meta:
      urgency: 20
  - id: bbbb
    status: Todo
    priority: High
    due: \"2026-11-30\"
    description: Earlier low urgency
    meta:
      urgency: 5
  - id: cccc
    status: Todo
    priority: Low
    due: \"2026-11-30\"
    description: Earlier high urgency
    meta:
      urgency: 15
  - id: dddd
    status: Todo
    description: No due date
    meta:
      urgency: 50
";
    fs::write(dir.path().join("TODO.yaml"), yaml).expect("write yaml fixture");
    insta::assert_snapshot!(
        "next_sorted",
        transcript_with_env(
            dir.path(),
            &[&["nx", "sort:due+,urgency-"]],
            &[("XC_TODAY", "2026-11-28")]
        )
    );
}

#[test]
fn list_variants() {
    snap_fixture("list_default", &[&["list"]]);
    snap_fixture("list_tasks_flag", &[&["list", "--tasks"]]);
    snap_fixture(
        "list_filters",
        &[
            &["list", "-s", "todo"],
            &["list", "-t", "docs"],
            &["list", "-p", "high"],
        ],
    );
    snap_fixture("list_json", &[&["list", "--json"]]);
    snap_fixture("no_args_runs_next", &[&[]]);
}

#[test]
fn status_changes() {
    snap_fixture("done", &[&["done", "aaaa"], &["list"]]);
    snap_fixture("start", &[&["start", "aaaa"], &["list"]]);
    snap_fixture(
        "status_set_with_reason",
        &[
            &["status", "aaaa", "--set", "blocked", "--reason", "Waiting"],
            &["show", "aaaa"],
        ],
    );
    snap_fixture(
        "status_alias",
        &[&["status", "aaaa", "--set", "en-cours"], &["show", "aaaa"]],
    );
    snap_fixture("stop", &[&["start", "aaaa"], &["stop", "aaaa"], &["list"]]);
    snap_fixture(
        "stop_keeps_reason",
        &[
            &["status", "aaaa", "--set", "blocked", "--reason", "Waiting"],
            &["stop", "aaaa"],
            &["show", "aaaa"],
        ],
    );
    snap_fixture("stop_todo_is_noop_success", &[&["stop", "bbbb"]]);
    snap_fixture("stop_unknown", &[&["stop", "zzzz"]]);
}

#[test]
fn annotate() {
    annotate_writes_and_keeps();
    annotate_refusals();
    annotate_dual_write();
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn annotate_writes_and_keeps() {
    let y = yaml_dir("");
    insta::assert_snapshot!(
        "annotate_yaml",
        transcript_with_env(
            y.path(),
            &[
                &["start", "aaaa", "-a", "picked up"],
                &["stop", "aaaa", "-a", "paused"],
                &["done", "aaaa", "-a", "shipped"],
                &["done", "aaaa"],
            ],
            &[("XC_TODAY", "2026-11-28")]
        )
    );
    let text = fs::read_to_string(y.path().join("TODO.yaml")).expect("read TODO.yaml");
    let block = "  annotations:\n  - entry: 2026-11-28\n    description: picked up\n  - entry: 2026-11-28\n    description: paused\n  - entry: 2026-11-28\n    description: shipped\n";
    assert_eq!(
        text.matches(block).count(),
        1,
        "one verbatim annotations block:\n{text}"
    );

    let kept = yaml_dir("  annotations:\n  - entry: 2026-11-25\n    description: old\n    foo: bar");
    let run = xc_with_env(
        kept.path(),
        &["done", "aaaa", "-a", "new"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 0, "{}", run.stderr);
    let text = fs::read_to_string(kept.path().join("TODO.yaml")).expect("read TODO.yaml");
    let expected = "  annotations:\n  - entry: 2026-11-25\n    description: old\n    foo: bar\n  - entry: 2026-11-28\n    description: new\n";
    assert_eq!(
        text.matches(expected).count(),
        1,
        "old entry kept, new one last:\n{text}"
    );
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn annotate_refusals() {
    let non_list = yaml_dir("  annotations: nope");
    let path = non_list.path().join("TODO.yaml");
    let before = fs::read(&path).expect("read before");
    let run = xc_with_env(
        non_list.path(),
        &["done", "aaaa", "-a", "x"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 1);
    assert_eq!(run.stderr, "error: annotations of task #aaaa is not a list\n");
    assert_eq!(
        fs::read(&path).expect("read after"),
        before,
        "a refused run leaves the file byte-identical"
    );

    let markdown = fixture_dir();
    let path = markdown.path().join("TODO.md");
    let before = fs::read(&path).expect("read before");
    let run = xc_with_env(
        markdown.path(),
        &["done", "aaaa", "-a", "x"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 1);
    assert_eq!(
        run.stderr,
        "error: TODO.md cannot hold annotations (task #aaaa): stay on yaml or both\n"
    );
    assert_eq!(fs::read(&path).expect("read after"), before);
    assert_eq!(
        xc(markdown.path(), &["done", "aaaa"]).code,
        0,
        "done without -a still succeeds in Markdown-only mode"
    );

    let multiline = yaml_dir("");
    let path = multiline.path().join("TODO.yaml");
    let before = fs::read(&path).expect("read before");
    let run = xc_with_env(
        multiline.path(),
        &["done", "aaaa", "-a", "a\nb"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 1);
    assert_eq!(run.stderr, "error: annotation must be a single line\n");
    assert_eq!(fs::read(&path).expect("read after"), before);

    let unknown = fixture_dir();
    let run = xc_with_env(
        unknown.path(),
        &["done", "zzzz", "-a", "x"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 1);
    assert_eq!(run.stderr, "error: task #zzzz not found\n");

    let comment = fixture_dir();
    let path = comment.path().join("TODO.md");
    let before = fs::read(&path).expect("read before");
    let run = xc_with_env(
        comment.path(),
        &["add", "--task-id", "aaaa", "-c", "hi", "-a", "x"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(run.code, 1);
    assert_eq!(run.stderr, "error: --annotate cannot be used with --task-id\n");
    assert_eq!(fs::read(&path).expect("read after"), before);
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn annotate_dual_write() {
    let b = empty_dir();
    assert_eq!(xc(b.path(), &["init", "--both"]).code, 0);
    let added = xc_with_env(
        b.path(),
        &["add", "First", "-a", "created"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(added.code, 0, "{}", added.stderr);
    assert!(
        added.stdout.starts_with("✓ Added task #") && added.stdout.ends_with("\"First\", with annotation\n"),
        "{}",
        added.stdout
    );
    let id: String = added.stdout["✓ Added task #".len()..].chars().take(4).collect();

    let done = xc_with_env(
        b.path(),
        &["done", id.as_str(), "-a", "x"],
        &[("XC_TODAY", "2026-11-28")],
    );
    assert_eq!(done.code, 0, "{}", done.stderr);
    let text = fs::read_to_string(b.path().join("TODO.yaml")).expect("read TODO.yaml");
    assert!(text.contains("description: created"), "{text}");
    assert!(text.contains("description: x"), "{text}");
    assert_eq!(xc(b.path(), &["list"]).code, 0);
}

#[test]
fn show_variants() {
    snap_fixture("show", &[&["show", "bbbb"]]);
    snap_fixture("show_json", &[&["show", "bbbb", "--json"]]);
}

#[test]
fn show_everything() {
    snap_fixture(
        "show_everything",
        &[
            &["update", "aaaa", "--due", "2026-12-01", "--position", "top"],
            &["status", "aaaa", "--set", "blocked", "--reason", "Waiting on review"],
            &["meta", "aaaa", "set", "owner", "alice"],
            &["add", "--task-id", "aaaa", "-c", "First comment"],
            &["show", "aaaa"],
        ],
    );
}

#[test]
fn meta_tags_delete() {
    snap_fixture(
        "meta_set_get_unset",
        &[
            &["meta", "aaaa", "set", "owner", "ro"],
            &["meta", "aaaa", "get", "owner"],
            &["meta", "aaaa", "unset", "owner"],
        ],
    );
    snap_fixture("tags", &[&["tags"]]);
    snap_fixture("delete", &[&["delete", "bbbb"], &["list"]]);
}

#[test]
fn cwi_formats() {
    snap_fixture("cwi", &[&["cwi"], &["cwi", "both"], &["cwi", "yaml"], &["cwi", "md"]]);
}

#[test]
fn list_filter_in_progress() {
    snap_fixture(
        "list_filter_in_progress",
        &[
            &["start", "aaaa"],
            &["list", "-s", "in-progress"],
            &["list", "-s", "in_progress"],
            &["list", "-s", "en-cours"],
        ],
    );
}

#[test]
fn file_flag() {
    let d = fixture_dir();
    fs::create_dir(d.path().join("other")).expect("create other");
    fs::write(
        d.path().join("other/TODO.md"),
        FIXTURE.replace("First task", "Other task"),
    )
    .expect("write other fixture");

    insta::assert_snapshot!(
        "file_flag",
        transcript(
            d.path(),
            &[
                &["-f", "other/TODO.md", "list"],
                &["list", "-f", "other"],
                &["--file", "other/TODO.md", "done", "aaaa"],
                &["-f", "nope", "list"],
            ]
        )
    );

    let other = fs::read_to_string(d.path().join("other/TODO.md")).expect("read other");
    assert!(
        other.contains("- [x] aaaa"),
        "-f run must mark other's task done: {other}"
    );
    let own = fs::read_to_string(d.path().join("TODO.md")).expect("read own");
    assert!(
        own.contains("- [ ] aaaa"),
        "-f runs must not touch the current directory: {own}"
    );

    let env_run = xc_with_env(d.path(), &["list"], &[("XC_FILE", "other")]);
    assert_eq!(env_run.code, 0, "{}", env_run.stderr);
    assert!(env_run.stdout.contains("Other task"), "XC_FILE must be honoured");

    let flag_wins = xc_with_env(d.path(), &["-f", ".", "list"], &[("XC_FILE", "other")]);
    assert_eq!(flag_wins.code, 0, "{}", flag_wins.stderr);
    assert!(flag_wins.stdout.contains("First task"));
    assert!(!flag_wins.stdout.contains("Other task"), "-f must win over XC_FILE");

    let e = empty_dir();
    fs::create_dir(e.path().join("new")).expect("create new");
    let init = xc(e.path(), &["-f", "new/TODO.yaml", "init"]);
    assert_eq!(init.code, 0, "{}", init.stderr);
    assert!(e.path().join("new/TODO.yaml").exists());
    assert!(!e.path().join("TODO.yaml").exists());

    assert_ne!(xc(e.path(), &["init", "-f"]).code, 0, "-f now wants a value");
}

#[test]
fn strict_values() {
    snap_fixture(
        "strict_values",
        &[
            &["add", "X", "-p", "urgent"],
            &["update", "aaaa", "-p", "none"],
            &["show", "aaaa"],
            &["list", "-s", "nope"],
            &["list", "-p", "none"],
            &["list", "-p", "urgent"],
            &["status", "aaaa", "--set", "in_progress"],
        ],
    );
}

#[test]
fn colour_forced() {
    let dir = fixture_dir();
    insta::assert_snapshot!(
        "colour_forced",
        transcript_with_env(dir.path(), &[&["list"]], &[("CLICOLOR_FORCE", "1")])
    );
}

#[test]
fn list_aligned() {
    let dir = fixture_dir();
    insta::assert_snapshot!("list_aligned", transcript(dir.path(), &[&["list"]]));
}

#[test]
fn redaction_leaves_other_numbers() {
    let dir = empty_dir();
    let v = env!("CARGO_PKG_VERSION");
    let input = format!("xc {v}\nversion \"{v}\"\nfoo 1{v}");
    let expected = format!("xc [VERSION]\nversion \"[VERSION]\"\nfoo 1{v}");
    assert_eq!(redact(&input, dir.path()), expected);
}

#[test]
fn completion_is_xcs() {
    let dir = empty_dir();
    let run = xc(dir.path(), &["completion", "zsh"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.starts_with("#compdef xc"));
    assert!(!run.stdout.contains("todo"));
}

#[test]
fn completion_rejects_unknown_shell() {
    let dir = empty_dir();
    let run = xc(dir.path(), &["completion", "tcsh"]);
    assert_eq!(run.code, 2);
}

#[test]
fn completion_offers_values() {
    let dir = fixture_dir();
    // usage-rs completion callback argv: xc __complete_word__ --shell bash --line <line>
    // add -- offers --priority and --tags
    let run = xc(
        dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc add --"],
    );
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("--priority"));
    assert!(run.stdout.contains("--tags"));

    // done offers aaaa and bbbb
    let run = xc(
        dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc done "],
    );
    assert_eq!(run.code, 0);
    let items: Vec<&str> = run.stdout.lines().collect();
    assert!(items.contains(&"aaaa"));
    assert!(items.contains(&"bbbb"));

    // list -t offers docs and setup
    let run = xc(
        dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc list -t "],
    );
    assert_eq!(run.code, 0);
    let items: Vec<&str> = run.stdout.lines().collect();
    assert_eq!(items, ["docs", "setup"]);

    // add X -p offers exactly low medium high none
    let run = xc(
        dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc add X -p "],
    );
    assert_eq!(run.code, 0);
    let mut items: Vec<&str> = run.stdout.lines().collect();
    items.sort_unstable();
    assert_eq!(items, ["high", "low", "medium", "none"]);

    // status aaaa --set offers exactly todo in-progress done blocked
    let run = xc(
        dir.path(),
        &[
            "__complete_word__",
            "--shell",
            "bash",
            "--line",
            "xc status aaaa --set ",
        ],
    );
    assert_eq!(run.code, 0);
    let mut items: Vec<&str> = run.stdout.lines().collect();
    items.sort_unstable();
    assert_eq!(items, ["blocked", "done", "in-progress", "todo"]);

    // nx @ and + offer project prefixes and tags from TODO.yaml
    let next_dir = empty_dir();
    let next_fixture = include_str!("../../xc-core/tests/fixtures/next.yaml");
    fs::write(next_dir.path().join("TODO.yaml"), next_fixture).expect("write next fixture");

    let run = xc(
        next_dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc nx @"],
    );
    assert_eq!(run.code, 0);
    let items: Vec<&str> = run.stdout.lines().collect();
    for expected in ["@acme", "@acme.web", "@dots", "@dots.blog", "@dots.agentic"] {
        assert!(items.contains(&expected), "missing {expected} in {items:?}");
    }

    let run = xc(
        next_dir.path(),
        &["__complete_word__", "--shell", "bash", "--line", "xc nx +"],
    );
    assert_eq!(run.code, 0);
    let items: Vec<&str> = run.stdout.lines().collect();
    assert!(items.contains(&"+series"), "missing +series in {items:?}");
    for expected in ["+OVERDUE", "+TODAY", "+TOMORROW", "+WEEK"] {
        assert!(items.contains(&expected), "missing {expected} in {items:?}");
    }

    // add and update offer only dates that can be set: +WEEK and +OVERDUE only filter
    for line in ["xc add Task +", "xc update aaaa +"] {
        let run = xc(
            next_dir.path(),
            &["__complete_word__", "--shell", "bash", "--line", line],
        );
        assert_eq!(run.code, 0);
        let items: Vec<&str> = run.stdout.lines().collect();
        assert!(
            items.contains(&"+EOM") && items.contains(&"+series"),
            "{line}: {items:?}"
        );
        assert!(
            !items.contains(&"+WEEK") && !items.contains(&"+OVERDUE"),
            "{line}: {items:?}"
        );
    }

    completion_follows_the_file_target(dir.path());
}

/// Completion loads the store from the `-f` target, or from `XC_FILE`. Fish renders the description beside each
/// value, which is what tells the two directories apart.
#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn completion_follows_the_file_target(dir: &Path) {
    fs::create_dir(dir.join("other")).expect("create other");
    fs::write(dir.join("other/TODO.md"), FIXTURE.replace("First task", "Other task")).expect("write other fixture");

    let run = xc(
        dir,
        &["__complete_word__", "--shell", "fish", "--line", "xc -f other done "],
    );
    assert_eq!(run.code, 0);
    assert!(
        run.stdout.contains("Other task"),
        "-f target must feed completion: {}",
        run.stdout
    );

    let run = xc_with_env(
        dir,
        &["__complete_word__", "--shell", "fish", "--line", "xc done "],
        &[("XC_FILE", "other")],
    );
    assert_eq!(run.code, 0);
    assert!(
        run.stdout.contains("Other task"),
        "XC_FILE must feed completion: {}",
        run.stdout
    );

    let run = xc(
        dir,
        &["__complete_word__", "--shell", "fish", "--line", "xc -f nope done "],
    );
    assert_eq!(run.code, 0);
    assert!(
        !run.stdout.contains("aaaa") && !run.stdout.contains("Other task"),
        "a missing -f target offers no task candidates: {:?}",
        run.stdout
    );
}

#[test]
fn stale_xc_file_spares_completion_and_usage() {
    let dir = empty_dir();
    let stale = [("XC_FILE", "gone")];
    assert_eq!(xc_with_env(dir.path(), &["usage"], &stale).code, 0);
    assert_eq!(xc_with_env(dir.path(), &["completion", "zsh"], &stale).code, 0);
    assert_eq!(xc_with_env(dir.path(), &["list"], &stale).code, 1);
}

#[test]
fn usage_spec_is_complete_and_committed() {
    let dir = empty_dir();
    let run = xc(dir.path(), &["usage"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("cmd add"));
    assert!(run.stdout.contains("flag \"-p --priority\""));
    let spec_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../xc.usage.kdl");
    let committed = fs::read_to_string(&spec_path).expect("read xc.usage.kdl");
    assert_eq!(run.stdout, committed);
}

#[test]
fn cwi_md_then_add_keeps_every_task() {
    let dir = empty_dir();
    assert_eq!(xc(dir.path(), &["init", "--both", "--project", "test"]).code, 0);
    assert_eq!(xc(dir.path(), &["add", "First"]).code, 0);
    assert_eq!(xc(dir.path(), &["cwi", "md"]).code, 0);
    assert!(!dir.path().join("TODO.yaml").exists());
    assert_eq!(xc(dir.path(), &["add", "Second"]).code, 0);
    assert_eq!(xc(dir.path(), &["add", "Third"]).code, 0);
    let run = xc(dir.path(), &["list", "--tasks"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("First"));
    assert!(run.stdout.contains("Second"));
    assert!(run.stdout.contains("Third"));
}

#[test]
fn init_force_replaces_the_other_format() {
    let dir = empty_dir();
    assert_eq!(xc(dir.path(), &["init", "--yaml", "--project", "test"]).code, 0);
    assert_eq!(xc(dir.path(), &["add", "OldTask"]).code, 0);
    assert!(dir.path().join("TODO.yaml").exists());
    assert_eq!(
        xc(dir.path(), &["init", "--md", "--force", "--project", "test"]).code,
        0
    );
    assert!(!dir.path().join("TODO.yaml").exists());
    let run = xc(dir.path(), &["list"]);
    assert_eq!(run.code, 0);
    assert!(!run.stdout.contains("OldTask"));
}

#[test]
fn duplicate_ids_refuse_to_load_cli() {
    let dir = empty_dir();
    let content = "# Tasks\n\n- [ ] aaaa **-** One\n- [ ] aaaa **-** Two\n";
    fs::write(dir.path().join("TODO.md"), content).expect("write");
    let run = xc(dir.path(), &["list"]);
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("duplicate task ID #aaaa in TODO.md"));
    assert_eq!(fs::read_to_string(dir.path().join("TODO.md")).unwrap(), content);
}

#[test]
fn optional_branches() {
    snap_fixture(
        "list_empty",
        &[&["list", "-s", "done"], &["list", "-s", "done", "--json"]],
    );
    snap_fixture(
        "list_blocked_and_bare_rows",
        &[
            &["update", "bbbb", "-p", "none", "-t", ""],
            &["status", "aaaa", "--set", "blocked"],
            &["list"],
            &["list", "--tasks"],
            &["list", "--tasks", "--json"],
            &["show", "bbbb"],
        ],
    );
    snap_fixture(
        "show_position_and_meta",
        &[
            &["update", "aaaa", "--position", "src/x.rs:1"],
            &["meta", "aaaa", "set", "count", "3"],
            &["meta", "aaaa", "set", "flag", "true"],
            &["meta", "aaaa", "get", "count"],
            &["show", "aaaa"],
            &["show", "aaaa", "--json"],
            &["meta", "aaaa", "rm", "flag"],
        ],
    );
    snap_empty("tags_empty", &[&["init", "--md"], &["tags"]]);
    snap_fixture(
        "unknown_id_other_commands",
        &[
            &["update", "zzzz", "-d", "x"],
            &["start", "zzzz"],
            &["status", "zzzz", "--set", "done"],
            &["meta", "zzzz", "get", "k"],
        ],
    );
}

#[test]
fn errors() {
    snap_fixture(
        "unknown_id",
        &[&["done", "zzzz"], &["show", "zzzz"], &["delete", "zzzz"]],
    );
    snap_empty("no_todo_file", &[&["list"]]);
    snap_fixture("bad_status", &[&["status", "aaaa", "--set", "nope"]]);
    snap_fixture("bad_priority", &[&["add", "Third task", "-p", "urgent"]]);
    snap_fixture(
        "meta_errors",
        &[
            &["meta", "aaaa", "get", "missing"],
            &["meta", "aaaa", "frob", "key"],
            &["meta", "aaaa", "set", "key"],
        ],
    );
    snap_fixture("cwi_bad_format", &[&["cwi", "toml"]]);
    snap_fixture(
        "add_without_text",
        &[
            &["add"],
            &["add", "--task-id", "aaaa"],
            &["add", "--task-id", "zzzz", "-c", "x"],
        ],
    );
}

#[test]
fn version_matches_manifest() {
    let dir = empty_dir();
    let run = xc(dir.path(), &["--version"]);
    assert_eq!(run.code, 0, "--version exit code; stderr: {}", run.stderr);
    assert!(
        run.stdout.contains(env!("CARGO_PKG_VERSION")),
        "--version prints the Cargo.toml version, got {:?}",
        run.stdout
    );
}

#[test]
fn json_outputs_are_pure() {
    let dir = fixture_dir();
    for args in [&["list", "--json"][..], &["show", "aaaa", "--json"][..]] {
        let run = xc(dir.path(), args);
        assert_eq!(run.code, 0, "{args:?} exit code");
        assert!(
            serde_json::from_str::<serde_json::Value>(&run.stdout).is_ok(),
            "{args:?} stdout is JSON"
        );
        assert!(run.stderr.is_empty(), "{args:?} stderr is empty");
    }
}

#[test]
fn json_still_has_nulls() {
    let dir = fixture_dir();
    let run = xc(dir.path(), &["show", "aaaa", "--json"]);
    assert_eq!(run.code, 0);
    assert!(run.stdout.contains("\"due\": null"));
}

#[test]
fn input_validation() {
    let dir = fixture_dir();
    let initial_bytes = fs::read(dir.path().join("TODO.md")).expect("read fixture");
    let commands: &[&[&str]] = &[
        &["add", "Line one\n- [ ] evil **-** Injected"],
        &["add", "--task-id", "aaaa", "-c", "a\nb"],
        &["status", "aaaa", "--set", "blocked", "--reason", "a\nb"],
        &["update", "aaaa", "--position", "a\nb"],
        &["update", "aaaa", "--due", "a\nb"],
        &["update", "aaaa", "-t", "a\nb"],
        &["meta", "aaaa", "set", "k\nx", "v"],
        &["meta", "aaaa", "set", "k", "a\nb"],
        &["meta", "aaaa", "set", "a:b", "v"],
    ];
    let mut out = String::new();
    for cmd in commands {
        let run = xc(dir.path(), cmd);
        assert_eq!(run.code, 1, "{cmd:?} must exit 1");
        assert_eq!(
            fs::read(dir.path().join("TODO.md")).expect("read"),
            initial_bytes,
            "{cmd:?} must leave TODO.md unchanged"
        );
        append_run(&mut out, cmd, &run);
    }

    let empty = empty_dir();
    let empty_commands: &[&[&str]] = &[
        &["init", "--md", "--project", "a\nb"],
        &["init", "--md", "--project", "a --> b"],
        &["init", "--yaml", "--md"],
    ];
    for cmd in empty_commands {
        let run = xc(empty.path(), cmd);
        assert_eq!(run.code, 1, "{cmd:?} must exit 1");
        assert!(!empty.path().join("TODO.md").exists());
        assert!(!empty.path().join("TODO.yaml").exists());
        append_run(&mut out, cmd, &run);
    }
    insta::assert_snapshot!("input_validation", redact(&out, dir.path()));
}

/// Keys with ':' are refused only when set; existing ones (TODO.yaml allows them) stay readable and removable.
#[test]
fn meta_colon_keys_stay_readable() {
    let dir = empty_dir();
    let yaml = "tasks:\n- id: aaaa\n  status: todo\n  description: T\n  meta:\n    ci:run: 42\n";
    fs::write(dir.path().join("TODO.yaml"), yaml).expect("write fixture");
    let get = xc(dir.path(), &["meta", "aaaa", "get", "ci:run"]);
    assert_eq!((get.code, get.stdout.as_str()), (0, "42\n"), "{}", get.stderr);
    let unset = xc(dir.path(), &["meta", "aaaa", "unset", "ci:run"]);
    assert_eq!(unset.code, 0, "{}", unset.stderr);
    let set = xc(dir.path(), &["meta", "aaaa", "set", "a:b", "1"]);
    assert_eq!(set.stderr, "error: meta keys cannot contain ':'\n");
}
