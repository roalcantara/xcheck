use std::path::Path;
use std::process::Command;
use tempfile::tempdir;

/// Runs `xc` in `dir`, asserts it succeeded, and returns its stdout.
#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn run_ok(dir: &Path, args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_xc"))
        .args(args)
        .current_dir(dir)
        .env_remove("XC_FILE")
        .env_remove("XC_TODAY")
        .output()
        .expect("xc binary runs");
    assert!(
        output.status.success(),
        "xc {args:?} failed: {:?}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn read_yaml(dir: &Path) -> String {
    std::fs::read_to_string(dir.join("TODO.yaml")).expect("TODO.yaml is readable")
}

#[test]
fn test_cli_lifecycle() {
    let dir = tempdir().unwrap();
    let dir = dir.path();

    // 1. init
    run_ok(dir, &["init", "--both"]);
    assert!(dir.join("TODO.yaml").exists());
    assert!(dir.join("TODO.md").exists());

    // 2. add with comment and tags; extract the ID from "Added task #abcd"
    let stdout = run_ok(
        dir,
        &["add", "Test Task", "-c", "First note", "-t", "cli,test", "-p", "high"],
    );
    let id_line = stdout.lines().find(|l| l.contains("Added task")).unwrap();
    let id = id_line.split('#').nth(1).unwrap().split_whitespace().next().unwrap();

    // 3. list --json, and the initial comment is stored in TODO.yaml
    let list_json = run_ok(dir, &["list", "--json"]);
    assert!(list_json.contains(id));
    assert!(list_json.contains("Test Task"));
    assert!(read_yaml(dir).contains("First note"));

    // 4. done
    run_ok(dir, &["done", id]);

    // 5. meta set and get
    run_ok(dir, &["meta", id, "set", "devto.id", "999"]);
    assert_eq!(run_ok(dir, &["meta", id, "get", "devto.id"]).trim(), "999");

    // 6. legacy comment attachment: add --comment <text> --task-id <id>
    run_ok(dir, &["add", "--comment", "Second note via --task-id", "--task-id", id]);
    assert!(read_yaml(dir).contains("Second note via --task-id"));

    // 7. update, 8. French status alias
    run_ok(
        dir,
        &[
            "update",
            id,
            "--tag",
            "post,guide",
            "--position",
            "docs/blog/posts/01-guide",
        ],
    );
    run_ok(dir, &["status", id, "--set", "en-cours"]);

    // 9. delete with orphaned comment cleanup
    run_ok(dir, &["delete", id]);
    let yaml_final = read_yaml(dir);
    assert!(!yaml_final.contains(id));
    assert!(!yaml_final.contains("Second note via --task-id"));
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn run_xc(dir: &Path, args: &[&str], today: Option<&str>) -> (i32, String, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xc"));
    cmd.args(args)
        .current_dir(dir)
        .env_remove("XC_FILE")
        .env_remove("XC_TODAY")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR_FORCE");
    if let Some(day) = today {
        cmd.env("XC_TODAY", day);
    }
    let out = cmd.output().expect("xc binary runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[expect(clippy::expect_used, reason = "test setup helper: a failed setup is a failed test")]
fn yaml_repo() -> tempfile::TempDir {
    let dir = tempdir().expect("tempdir");
    run_ok(dir.path(), &["init", "--yaml"]);
    dir
}

#[expect(clippy::expect_used, reason = "test helper: reads TODO.yaml before and after error")]
fn assert_yaml_err(dir: &Path, args: &[&str], today: Option<&str>, expected_stderr: &str) {
    let before = std::fs::read(dir.join("TODO.yaml")).expect("read before");
    let (code, _stdout, stderr) = run_xc(dir, args, today);
    assert_eq!(code, 1, "{args:?}");
    assert_eq!(stderr, expected_stderr, "{args:?}");
    assert_eq!(std::fs::read(dir.join("TODO.yaml")).expect("read after"), before);
}

#[expect(clippy::expect_used, reason = "test helper: Added task line always contains #<id>")]
fn added_id(stdout: &str) -> String {
    let line = stdout
        .lines()
        .find(|l| l.contains("Added task"))
        .expect("Added task line");
    line.split('#')
        .nth(1)
        .expect("id after #")
        .split_whitespace()
        .next()
        .expect("id token")
        .to_string()
}

#[expect(clippy::expect_used, reason = "test helper: show --json always returns valid JSON")]
fn show_json(dir: &Path, id: &str) -> serde_json::Value {
    let out = run_ok(dir, &["show", id, "--json"]);
    serde_json::from_str(&out).expect("valid JSON from show --json")
}

#[test]
fn add_words_set_fields() {
    let dir = yaml_repo();
    let dir = dir.path();
    let existing = added_id(&run_ok(dir, &["add", "Existing task"]));

    let dep_word = format!(":{existing}");
    let (code, stdout, stderr) = run_xc(
        dir,
        &["add", "Fix", "login", "+bug", "@acme.web", "+TODAY", "%16", &dep_word],
        Some("2026-11-28"),
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    let id = added_id(&stdout);
    let task = show_json(dir, &id);
    assert_eq!(task["description"], "Fix login");
    assert_eq!(task["tags"], serde_json::json!(["bug"]));
    assert_eq!(task["project"], "acme.web");
    assert_eq!(task["due"], "2026-11-28");
    assert_eq!(task["meta"]["urgency"], serde_json::json!(16));
    assert_eq!(task["depends"], serde_json::json!([existing]));
}

#[test]
fn add_quoted_argument_is_literal() {
    let dir = yaml_repo();
    let dir = dir.path();
    let (code, stdout, stderr) = run_xc(dir, &["add", "Document the @mention feature", "+docs"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    let id = added_id(&stdout);
    let task = show_json(dir, &id);
    assert_eq!(task["description"], "Document the @mention feature");
    assert_eq!(task["tags"], serde_json::json!(["docs"]));
    assert!(task.get("project").is_none());
}

#[test]
fn add_keeps_lookalikes_as_text() {
    let dir = yaml_repo();
    let dir = dir.path();
    let (code, stdout, stderr) = run_xc(
        dir,
        &["add", "C++", "+1", ":)", "ratio", "3:1", "https://x.y/z", "e-mail"],
        None,
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    let id = added_id(&stdout);
    let task = show_json(dir, &id);
    assert_eq!(task["description"], "C++ +1 :) ratio 3:1 https://x.y/z e-mail");
}

#[test]
fn add_unknown_dependency() {
    let dir = yaml_repo();
    assert_yaml_err(
        dir.path(),
        &["add", "Thing", ":zzzz"],
        None,
        "error: task #zzzz not found\n",
    );
}

#[test]
fn add_md_only_refuses_extra() {
    let dir = tempdir().expect("tempdir");
    let dir = dir.path();
    run_ok(dir, &["init", "--md"]);
    let existing = added_id(&run_ok(dir, &["add", "Existing"]));
    let dep_word = format!(":{existing}");
    let before = std::fs::read(dir.join("TODO.md")).expect("read before");

    for (word, field) in [("@p", "project"), (dep_word.as_str(), "depends"), ("wait:mon", "wait")] {
        let (code, _stdout, stderr) = run_xc(dir, &["add", "Thing", word], Some("2026-11-28"));
        assert_eq!(code, 1, "expected refusal for {word}");
        assert!(
            stderr.starts_with(&format!("error: TODO.md cannot hold {field} (task #"))
                && stderr.ends_with("): stay on yaml or both\n"),
            "unexpected stderr for {word}: {stderr}"
        );
        assert_eq!(std::fs::read(dir.join("TODO.md")).expect("read after"), before);
    }

    let (code, _stdout, stderr) = run_xc(dir, &["add", "Thing", "+bug", "+EOM", "%3"], Some("2026-11-28"));
    assert_eq!(code, 0, "stderr: {stderr}");
}

#[test]
fn add_flag_and_word_conflict() {
    let dir = yaml_repo();
    let cases: &[(&[&str], &str)] = &[
        (
            &["add", "Thing", "-t", "a", "+b"],
            "error: tags set twice: --tags and +b\n",
        ),
        (
            &["add", "Thing", "--due", "2026-12-01", "+EOM"],
            "error: due set twice: --due and +EOM\n",
        ),
        (
            &["add", "Thing", "-p", "high", "priority:L"],
            "error: priority set twice: --priority and priority:L\n",
        ),
        (
            &["add", "--task", "Foo", "Bar"],
            "error: description set twice: --task and words\n",
        ),
    ];

    for (args, expected_err) in cases {
        assert_yaml_err(dir.path(), args, Some("2026-11-28"), expected_err);
    }
}

#[test]
fn add_needs_description() {
    let dir = yaml_repo();
    let (code, _stdout, stderr) = run_xc(dir.path(), &["add", "+bug"], None);
    assert_eq!(code, 1);
    assert!(
        stderr.starts_with("error: task description is required"),
        "stderr: {stderr}"
    );
}

#[test]
fn add_removal_errors() {
    let dir = yaml_repo();
    assert_yaml_err(
        dir.path(),
        &["add", "Thing", "-+bug"],
        None,
        "error: -+bug removes a tag; add creates a new task\n",
    );
}

#[test]
fn add_comment_mode_is_literal() {
    let dir = yaml_repo();
    let dir = dir.path();
    let id = added_id(&run_ok(dir, &["add", "Base task"]));
    let (code, _stdout, stderr) = run_xc(dir, &["add", "--task-id", &id, "+x @y"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    let task = show_json(dir, &id);
    assert_eq!(task["description"], "Base task");
    assert_eq!(task["tags"], serde_json::json!([]));
    assert!(task.get("project").is_none());
    let yaml = read_yaml(dir);
    assert!(yaml.contains("+x @y"), "yaml missing comment: {yaml}");
}

/// Sets up a YAML repo with two dependency tasks (`d1`, `d2`) and a base task (`id`)
/// having tags `[a, b]`, project `p1`, depends `[d1]`, and `meta.urgency: 3`.
fn update_fixture() -> (tempfile::TempDir, String, String, String) {
    let dir = yaml_repo();
    let d1 = added_id(&run_ok(dir.path(), &["add", "Dep one"]));
    let d2 = added_id(&run_ok(dir.path(), &["add", "Dep two"]));
    let dep1 = format!(":{d1}");
    let id = added_id(&run_ok(
        dir.path(),
        &["add", "Base", "title", "+a", "+b", "@p1", "%3", &dep1],
    ));
    (dir, id, d1, d2)
}

#[test]
fn update_words() {
    let (dir, id, d1, d2) = update_fixture();
    let rm_dep = format!("-:{d1}");
    let add_dep = format!(":{d2}");
    let (code, _stdout, stderr) = run_xc(
        dir.path(),
        &["update", &id, "+c", "-+b", "@p2", "+TOMORROW", "%5", &rm_dep, &add_dep],
        Some("2026-11-28"),
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    let task = show_json(dir.path(), &id);
    assert_eq!(task["description"], "Base title");
    assert_eq!(task["tags"], serde_json::json!(["a", "c"]));
    assert_eq!(task["project"], "p2");
    assert_eq!(task["due"], "2026-11-29");
    assert_eq!(task["meta"]["urgency"], serde_json::json!(5));
    assert_eq!(task["depends"], serde_json::json!([d2]));
}

#[test]
fn update_leftover_words_replace_description() {
    let (dir, id, _, _) = update_fixture();
    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "New", "title", "+x"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(show_json(dir.path(), &id)["description"], "New title");

    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "+y"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(show_json(dir.path(), &id)["description"], "New title");
}

#[test]
fn update_clearing() {
    let (dir, id, _, _) = update_fixture();
    run_ok(dir.path(), &["update", &id, "--due", "2026-12-01"]);
    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "-+", "-@", "-:", "due:", "urgency:"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    let task = show_json(dir.path(), &id);
    assert_eq!(task["tags"], serde_json::json!([]));
    assert!(task.get("project").is_none());
    assert_eq!(task["depends"], serde_json::json!([]));
    assert!(task["due"].is_null());
    assert!(task.get("meta").is_none_or(|m| m.get("urgency").is_none()));
}

#[test]
fn update_near_miss_errors() {
    let (dir, id, _, _) = update_fixture();
    for miss in ["%abc", "@", "@a..b", ":x", "effort:S"] {
        assert_yaml_err(
            dir.path(),
            &["update", &id, miss],
            None,
            &format!("error: '{miss}' is not a valid word; quote it with -d to set the description\n"),
        );
    }
    for next_only in ["no:due", "sort:due+"] {
        assert_yaml_err(
            dir.path(),
            &["update", &id, next_only],
            None,
            &format!("error: '{next_only}' only works in next\n"),
        );
    }
}

#[test]
fn update_status_and_annotation() {
    let (dir, id, _, _) = update_fixture();
    let (code, stdout, stderr) = run_xc(
        dir.path(),
        &["update", &id, "-s", "in-progress", "-a", "Moved after review"],
        Some("2026-11-28"),
    );
    assert_eq!(code, 0, "stderr: {stderr}");
    assert_eq!(stdout, format!("✓ Updated task #{id}, with annotation\n"));
    let task = show_json(dir.path(), &id);
    assert_eq!(task["status"], "InProgress");
    assert_eq!(
        task["annotations"],
        serde_json::json!([{"entry": "2026-11-28", "description": "Moved after review"}])
    );

    // Blocked reason is kept when changing status with -s
    run_ok(dir.path(), &["status", &id, "--set", "blocked", "--reason", "Waiting"]);
    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "-s", "todo"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
    let task = show_json(dir.path(), &id);
    assert_eq!(task["status"], "Todo");
    assert_eq!(task["blocked_reason"], "Waiting");

    // Invalid status error
    assert_yaml_err(
        dir.path(),
        &["update", &id, "-s", "nope"],
        None,
        "error: invalid status 'nope'. Valid values: todo, in-progress, done, blocked\n",
    );

    // -a in MD-only refuses
    let md_dir = tempdir().expect("tempdir");
    run_ok(md_dir.path(), &["init", "--md"]);
    let md_id = added_id(&run_ok(md_dir.path(), &["add", "MD task"]));
    let before = std::fs::read(md_dir.path().join("TODO.md")).expect("read before");
    let (code, _stdout, stderr) = run_xc(md_dir.path(), &["update", &md_id, "-a", "note"], Some("2026-11-28"));
    assert_eq!(code, 1);
    assert_eq!(
        stderr,
        format!("error: TODO.md cannot hold annotations (task #{md_id}): stay on yaml or both\n")
    );
    assert_eq!(
        std::fs::read(md_dir.path().join("TODO.md")).expect("read after"),
        before
    );
}

#[test]
fn update_self_dependency() {
    let (dir, id, _, _) = update_fixture();
    let self_dep = format!(":{id}");
    assert_yaml_err(
        dir.path(),
        &["update", &id, &self_dep],
        None,
        &format!("error: task #{id} cannot depend on itself\n"),
    );
}

#[test]
fn update_conflicts() {
    let (dir, id, _, _) = update_fixture();
    assert_yaml_err(
        dir.path(),
        &["update", &id, "-d", "X", "more", "words"],
        None,
        "error: description set twice: -d and words\n",
    );
    assert_yaml_err(
        dir.path(),
        &["update", &id, "--due", "2026-12-01", "+EOM"],
        Some("2026-11-28"),
        "error: due set twice: --due and +EOM\n",
    );
    assert_yaml_err(
        dir.path(),
        &["update", &id, "--tag", "docs", "+bug"],
        None,
        "error: tags set twice: --tag and +bug\n",
    );
}

#[test]
fn update_unknown_task_reported_before_bad_values() {
    let (dir, _, _, _) = update_fixture();
    for flag in [["-p", "urgent"], ["-s", "bogus"]] {
        assert_yaml_err(
            dir.path(),
            &["update", "zzzz", flag[0], flag[1]],
            None,
            "error: task #zzzz not found\n",
        );
    }
}

#[test]
fn update_md_only() {
    let dir = tempdir().expect("tempdir");
    run_ok(dir.path(), &["init", "--md"]);
    let id = added_id(&run_ok(dir.path(), &["add", "MD task"]));
    let before = std::fs::read(dir.path().join("TODO.md")).expect("read before");
    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "@p"], None);
    assert_eq!(code, 1);
    assert_eq!(
        stderr,
        format!("error: TODO.md cannot hold project (task #{id}): stay on yaml or both\n")
    );
    assert_eq!(std::fs::read(dir.path().join("TODO.md")).expect("read after"), before);

    let (code, _stdout, stderr) = run_xc(dir.path(), &["update", &id, "+x", "%2"], None);
    assert_eq!(code, 0, "stderr: {stderr}");
}
