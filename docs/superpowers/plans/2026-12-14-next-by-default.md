# Bare `xc` runs `next`, shipped as v0.1.0 Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `xc` alone, and `xc` followed by `next`'s filters or flags, run `next`; merging this makes the first release,
v0.1.0.

**Architecture:** Bare `xc` changes in `default_command()`. For filters and flags, a new module inserts `next` into the
arguments before usage-rs parses them; every other command line reaches the parser untouched, so its errors, tips, exit
codes and completion do not change.

**Tech Stack:** Rust (MSRV 1.91), usage-rs 7.6, insta, cargo-nextest, hk, semantic-release through CI.

**Spec:** [docs/superpowers/specs/2026-12-14-next-by-default-design.md](../specs/2026-12-14-next-by-default-design.md)

## Global Constraints

- Work on the existing branch `feat/next-by-default`.
- `.github/workflows/ci.yml` has an uncommitted edit that belongs to the owner: never stage, revert or stash it.
- `xc-core` gains no dependency on `usage-rs` or `xc`.
- No crate- or module-wide `allow`; no `println!` or `eprintln!`; lint thresholds unchanged.
- Argument errors exit 2; command errors exit 1.
- `TODO.md` changes only through `xc`.
- Stage named paths, then `git commit`. Conventional Commits, sentence-case subject, at most 72 characters. Run
  `hk fix --all` before each commit. `feat` only for Tasks 1 and 2; no commit body line starts with "BREAKING CHANGE".
- Agents never merge, push to `main`, or create, move or delete tags.

## Review Focus

Each is pinned by a test in Task 2.

1. **A filter with `--help`** (`xc +series --help`): an error on stderr and exit 2, never silence. The parser renders
   help requests as empty text.
2. **A flag missing its value** (`xc --sort`, `xc -f`): exit 2; `next` is never taken as the value.
3. **A `-f` value that looks like a filter** (`xc -f +series`): it is the path, so `no such directory` and exit 1.
4. **A stale `XC_FILE`** (`XC_FILE=gone xc +series`): `no such directory` and exit 1, as `xc next` gives.
5. **An empty argument** (`xc ""`, from an unset shell variable): exit 2, not a list of every task.

## Files

| File                                                        | Change                                          |
| ----------------------------------------------------------- | ----------------------------------------------- |
| `crates/xc/src/commands.rs`                                 | `default_command()` returns `Next`              |
| `crates/xc/src/implicit.rs` (new)                           | Decides where `next` goes; parses the arguments |
| `crates/xc/src/main.rs`                                     | Parses through `implicit::parse()`              |
| `crates/xc/src/cli.rs`                                      | Help text of `next`                             |
| `crates/xc-core/src/words.rs`                               | `Word::is_filter`                               |
| `crates/xc/tests/next_test.rs`, `output_test.rs`, snapshots | Tests                                           |
| `docs/cli.md`, `xc.usage.kdl`, `docs/usage.md`              | Behaviour, generated reference                  |
| `TODO.md`                                                   | Version tags, through `xc`                      |

---

### Task 1: Bare `xc` runs `next`

**Files:**

- Modify: `crates/xc/src/commands.rs` (`default_command`), `crates/xc/src/cli.rs` (doc comment of the `Next` variant),
  `docs/cli.md`, `xc.usage.kdl`, `docs/usage.md`
- Test: `crates/xc/tests/next_test.rs`, `crates/xc/tests/output_test.rs`, `crates/xc/tests/snapshots/`

**Interfaces:**

- Produces: `default_command() -> Subcommand`, still called when `cli.command` is `None`.

- [x] **Step 1: Write the failing test** in `next_test.rs`

```rust
#[test]
fn bare_xc_runs_next() {
    let dir = fixture_dir();
    for envs in [&[][..], &[("CLICOLOR_FORCE", "1"), ("COLUMNS", "120")][..]] {
        let bare = run_xc(dir.path(), &[], envs);
        let next = run_xc(dir.path(), &["next"], envs);
        assert_eq!(bare.code, 0, "stderr: {}", bare.stderr);
        assert!(!bare.stdout.is_empty());
        assert_eq!(bare.stdout, next.stdout);
        assert_eq!(bare.stderr, next.stderr);
    }
}
```

- [x] **Step 2: Run it**: `cargo nextest run -p xc bare_xc_runs_next`. Expected: FAIL on the `stdout` comparison.
- [x] **Step 3: Implement.** `default_command()` returns `Subcommand::Next(NextArgs { .. })` with `words` empty, `sort`
      `None` and the three flags `false`; its doc comment reads ``/// Bare `xc` runs `next`.`` In `cli.rs`, the `Next`
      variant's doc comment becomes `/// List open tasks by urgency (the default command)`.
- [x] **Step 4: Update the snapshot and the generated reference.** In `output_test.rs` rename the snapshot
      `no_args_lists` to `no_args_runs_next`, delete `output_test__no_args_lists.snap`, then:

```bash
INSTA_UPDATE=always cargo nextest run -p xc no_args list # writes output_test__no_args_runs_next.snap
cargo run -q -p xc -- usage >xc.usage.kdl
hk fix --all # regenerates docs/usage.md
git status --short crates/xc/tests/snapshots
```

Expected: one snapshot deleted, one added, no other changed. The new one lists `bbbb` (high) before `aaaa` (medium),
tab-separated and without a header.

- [x] **Step 5: Update `docs/cli.md`.** The heading `list (also bare xc)` becomes `list`; `next (also nx)` becomes
      `next (also nx, and bare xc)`. Keep each heading's current backtick style.
- [x] **Step 6: Run** `cargo nextest run`. Expected: every test passes.
- [x] **Step 7: Commit** the named files: `feat(cli): Run next when no command is given`

### Task 2: Filters and flags work without `next`

**Files:**

- Create: `crates/xc/src/implicit.rs`
- Modify: `crates/xc-core/src/words.rs`, `crates/xc/src/main.rs`, `docs/cli.md`
- Test: unit tests in `words.rs`; `crates/xc/tests/next_test.rs`

**Interfaces:**

- Produces: `Word::is_filter(&self) -> bool` (`#[must_use]`, `const`) in `xc_core::words`;
  `implicit::parse() -> Result<XcCli, String>`, where `Err` is text ready for stderr and means exit 2.

- [x] **Step 1: Write the failing unit test** in `words.rs`

```rust
#[test]
fn is_filter_accepts_only_what_next_narrows_by() {
    for word in ["@web", "-@web", "+cli", "-+cli", "+EOM", "-+EOM", "no:due", "sort:due", "due:eom", "lead:x"] {
        assert!(lex(word).is_filter(), "{word}");
    }
    for word in ["nxt", "fix login", "", "@", "-@", "-+", ":GWY9", "-:GWY9", "-:", "%16", "%abc"] {
        assert!(!lex(word).is_filter(), "{word}");
    }
}
```

- [x] **Step 2: Run it**: `cargo nextest run -p xc-core is_filter`. Expected: FAIL, no method `is_filter`.
- [x] **Step 3: Implement `Word::is_filter`.** True for `Project`, `NotProject`, `Tag`, `Untag`, `Date`, `NotDate`,
      `Missing`, `Sort`, `Set` and `Meta`; false for the rest. Run Step 2 again. Expected: PASS.
- [x] **Step 4: Write the failing integration tests** in `next_test.rs`

```rust
#[test]
fn filters_and_flags_imply_next() {
    let dir = fixture_dir();
    let cases: [(&[&str], &[&str]); 11] = [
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
    ];
    for (implied, named) in cases {
        let (implied_run, named_run) = (run_xc(dir.path(), implied, &[]), run_xc(dir.path(), named, &[]));
        assert_eq!(implied_run.code, 0, "{implied:?}: {}", implied_run.stderr);
        assert_ne!(implied_run.stdout, "No tasks found.\n", "{implied:?} must match something");
        assert_eq!(implied_run.stdout, named_run.stdout, "{implied:?}");
    }
    let bad_date = run_xc(dir.path(), &["due:nope"], &[]);
    assert_eq!(bad_date.code, 1);
    assert!(bad_date.stderr.starts_with("error: invalid date 'nope'"));
}

#[test]
fn mistyped_commands_stay_errors() {
    let dir = fixture_dir();
    let cases: [&[&str]; 15] = [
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
    ];
    for args in cases {
        let run = run_xc(dir.path(), args, &[]);
        assert_eq!(run.code, 2, "{args:?}: {}", run.stdout);
        assert_eq!(run.stdout, "", "{args:?}");
        assert!(run.stderr.starts_with("error: "), "{args:?}: {}", run.stderr);
    }
    let typo = run_xc(dir.path(), &["nxt"], &[]);
    assert!(typo.stderr.contains("unrecognized subcommand 'nxt'"));
    assert!(typo.stderr.contains("'next'"), "the parser's tip stays: {}", typo.stderr);
}

#[test]
fn implied_next_respects_the_file_target() {
    let dir = fixture_dir();
    for (args, envs) in [(&["-f", "+series"][..], &[][..]), (&["+series"][..], &[("XC_FILE", "gone")][..])] {
        let run = run_xc(dir.path(), args, envs);
        assert_eq!(run.code, 1, "{args:?}");
        assert!(run.stderr.starts_with("error: no such directory"), "{args:?}: {}", run.stderr);
    }
}
```

- [x] **Step 5: Run them**: `cargo nextest run -p xc --test next_test`. Expected: `filters_and_flags_imply_next` and
      `implied_next_respects_the_file_target` FAIL with exit 2; `mistyped_commands_stay_errors` passes and must stay so.
- [x] **Step 6: Implement `implicit.rs`.** Two functions, plus a helper for a flag's width if useful:

  `fn next_position(args: &[&OsStr]) -> Option<usize>` takes the arguments without the program name, returns where to
  insert `next`, or `None` to leave them alone. Walk from the left:

  1. The root's value-taking flags (`-f`/`--file`): skip with their value. Attached forms (`-fx`, `--file=x`) are one
     argument.
  2. `next`'s own flags: remember the position of the first one; skip, with the value for `--sort`.
  3. Anything else ends the walk. If it starts with `-` but not with `-+` or `-@`, the answer is `None`. Otherwise, if
     `lex(word).is_filter()`, it is the first flag's position, or this word's if there was none; if not, `None`.
  4. At the end of the arguments: the first flag's position, if there was one and no flag lacks its value.

  Read both flag lists from `XcCli::command()` (`flags`, `subcommands`, and each flag's `longs`, `shorts`,
  `takes_value`), so a flag added to `next` later works without a change here. A non-UTF-8 argument gives `None`.

  `pub fn parse() -> Result<XcCli, String>`: with `None`, return `Ok(XcCli::parse())`, which also serves shell
  completion and `--help`. Otherwise insert `next` and call `XcCli::try_parse_from` (its input includes the program
  name). On error, render with `usage_rs::diagnostic::render(XcCli::spec(), …, Style::auto())`, whose arguments exclude
  the program name. Empty text means a help or version request: fall back to `Ok(XcCli::parse())` on the original
  arguments, which exits with today's error.

- [x] **Step 7: Use it in `main.rs`.** Replace `XcCli::parse()` with `implicit::parse()`; on `Err`, write the text to
      stderr through a writer and return `ExitCode::from(2)`.
- [x] **Step 8: Run** `cargo nextest run`. Expected: all pass, with no snapshot changed and `completion_offers_values`
      still green.
- [x] **Step 9: Update `docs/cli.md`**, in the `next` section after its first paragraph:

```markdown
The command name is optional before a filter or a flag: `xc @web`, `xc +cli`, `xc -l`, `xc --json`. The first word must
be a filter; a plain word is read as a command, so `xc nxt` is an error (exit 2), and searching for text needs
`xc next login`. `:ID` and `%N` words also need `next`.
```

- [x] **Step 10: Commit** the named files: `feat(cli): Accept next's filters without naming it`

### Task 3: Align the backlog with real versions

**Files:**

- Modify: `TODO.md`, through `xc` only

- [x] **Step 1: Retag**

```bash
xc() { cargo run -q -p xc -- "$@"; }
xc update vv6J -+v0.2 +v0.1.0 && xc done vv6J
xc update SXJ8 -+v0.1.1 +v0.1.0 \
  -d "Pin the dots Brewfile to v0.1.0, run brew bundle, adopt xc's completion, drop todo-cli (owner)"
for id in izpo esxq 2pKq; do xc update "$id" +v0.1.1; done
for id in 8NUT Q8Vq GDS5 z5Js eYxQ Dime; do xc update "$id" -+v0.2; done
```

- [x] **Step 2: Check**: `for v in v0.1.0 v0.1.1 v0.2; do echo "$v"; xc next "+$v" --raw | cut -f1; done`. Expected:
      `v0.1.0`: SXJ8. `v0.1.1`: wp0Y, izpo, esxq, 2pKq. `v0.2`: zlqe, zmch, YWKq, lTfk, OJnq, uh7F. `git diff TODO.md`
      touches only those tasks, and `#8NUT` keeps its two comments.
- [x] **Step 3: Commit** `TODO.md`: `chore(tasks): Match version tags to real releases`

### Task 4: Prove the branch, open the pull request

- [x] **Step 1:** `hk fix --all`, then `mise run gate`. Expected: green, and no change left except the owner's
      `.github/workflows/ci.yml`.
- [x] **Step 2: Rehearse the macOS builds**, with the `build` job's commands and output outside the repository:

```bash
out=$(mktemp -d)
VERSION=0.1.0
for TARGET in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add "$TARGET"
  XC_VERSION=$VERSION cargo build --package xc --release --locked --target "$TARGET"
  pkg="xc-v$VERSION-$TARGET"
  mkdir -p "$out/$pkg"
  cp "target/$TARGET/release/xc" README.md LICENSE "$out/$pkg/"
  tar -czf "$out/$pkg.tar.gz" -C "$out" "$pkg"
  (cd "$out" && shasum -a 256 "$pkg.tar.gz" >"$pkg.tar.gz.sha256" && shasum -c "$pkg.tar.gz.sha256")
  file "$out/$pkg/xc"
done
"$out/xc-v$VERSION-aarch64-apple-darwin/xc" --version
```

Expected: both checksums `OK`, `file` names `arm64` and `x86_64`, and the last line is `xc 0.1.0`.

- [x] **Step 3: Confirm the version** from the commits: `git log --format=%s v0.0.1..HEAD | grep -E '^(feat|fix|perf)'`
      prints the two `feat(cli)` subjects and the review's `fix(cli)`. From `v0.0.1` that gives v0.1.0.
- [x] **Step 4: Push the branch and open the pull request**, once the owner agrees. The description states that merging
      it releases v0.1.0, that it must not be squashed, and the recovery table from the spec. Expected: every check
      passes.

### Task 5: Verify the release (after the owner merges)

Read-only. Nothing here may create, move or delete a tag.

- [ ] **Step 1:** `gh run watch` the `CI` run for the merge. Expected: `plan`, the three `build` jobs and `release`
      succeed.
- [ ] **Step 2:** `gh release view v0.1.0 --json isDraft,tagName,body,assets`. Expected: not a draft, both features in
      the notes, and six assets: a `.tar.gz` and a `.sha256` for each of the three targets.
- [ ] **Step 3: Try the download** in a new temporary directory: `gh release download v0.1.0 -p '*aarch64-apple-darwin*'`,
      `shasum -c *.sha256`, unpack it, then run `xc --version` and, from the repository root, the same binary with no
      arguments. Expected: `OK`, `xc 0.1.0`, and the open tasks.
- [ ] **Step 4:** If any step fails, stop, name the row of the spec's recovery table that applies, and hand the tag or
      rerun decision to the owner. If all pass, tell the owner that `#SXJ8` is unblocked.
