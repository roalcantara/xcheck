# Trim the project tooling Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Cut the default `mise install` from 31 tools to 22, stop CI jobs installing tools they do not run, and stop
Dependabot proposing major-version ports, without changing any gate check or the release path.

**Architecture:** Configuration only: `mise.toml`, a new opt-in config environment `mise.graph.toml`, `mise.lock`,
`.github/workflows/ci.yml`, `.github/dependabot.yml`, and the docs that describe them. No Rust code changes; every
snapshot stays unchanged.

**Tech Stack:** mise 2026.12.0 (`min_version = "2026.9.13"`), hk 2.13.0, GitHub Actions, Dependabot.

**Spec:** [docs/superpowers/specs/2026-12-01-trim-tooling-design.md](../specs/2026-12-01-trim-tooling-design.md)

## Global Constraints

- Tool versions do not change: only backends move (`cargo-nextest` 0.9.152, `cargo-deny` 0.21.0, `cargo-llvm-cov`
  0.9.1, `cargo-machete` 0.10.1).
- `mise.lock` keeps entries for `linux-x64` and `macos-arm64` for every tool in `mise.toml` and `mise.graph.toml`; CI
  installs with `MISE_LOCKED: "true"`.
- No gate or audit check is dropped; `hk.pkl` changes only if a step's command must change.
- semantic-release and `.github/release/` are untouched.
- Branch first (`chore/trim-tooling`); stage named paths with `git add <paths>`; Conventional Commits, sentence-case
  subject ≤ 72 characters; `hk fix --all` before `mise run gate`.
- Agents never merge, push to `main`, or touch tags.

## Review Focus

1. **A plain `mise lock` prunes the graph tools' entries** (they are not in the default config): later
   `MISE_ENV=graph mise install --locked` must still pass. Task 3, step 4 pins it.
2. **`mise doctor` on a clone without the profile** must not report failures for the graph tools. Task 3, step 5.
3. **A commit on a machine without the graph tools** must still succeed (the hk `graph-refresh` step,
   `allow_failure = true`). Task 3, step 6.
4. **`github:` backends on CI's runners**: `ubuntu-latest` (x64 glibc) and `macos-latest` (arm64) must each resolve an
   asset; `cargo-machete` publishes only a musl Linux build. Task 1, step 3.
5. **The release jobs with only `node`**: `mise run release -- --dry-run` must work under `MISE_ENABLE_TOOLS=node`.
   These jobs run only on `main`, so they are checked locally. Task 4, step 2.

---

### Task 0: Branch, record the design, close the spike

**Files:**

- Modify: `docs/superpowers/spikes/2026-12-01-platform-mise-global-tool-dedup-spike.md` (front matter `status`, the
  Decision recommendation, Status history)
- Add: `docs/superpowers/specs/2026-12-01-trim-tooling-design.md`, this plan

- [ ] **Step 1:** `git switch -c chore/trim-tooling`
- [ ] **Step 2:** In the spike, set `status: "🟢 Complete: rejected"`; add a Status history row: "Owner keeps tools
      scoped to the project (Homebrew tools are shared by other projects; version skew breaks commands and config).
      Superseded by docs/superpowers/specs/2026-12-01-trim-tooling-design.md"; tick "Owner picks an option".
- [ ] **Step 3:** `hk fix --all && hk check --all` → passes.
- [ ] **Step 4:** Commit the three files: `docs(specs): Plan the tooling trim and close the mise dedup spike`

### Task 1: Prebuilt backends for the cargo tools; drop cargo-binstall

**Files:**

- Modify: `mise.toml` `[tools]` (the four `cargo:` keys and `cargo-binstall`), `mise.lock`

- [ ] **Step 1:** Replace the keys, same versions:
      `"aqua:nextest-rs/nextest/cargo-nextest" = "0.9.152"`, `"aqua:EmbarkStudios/cargo-deny" = "0.21.0"`,
      `"github:taiki-e/cargo-llvm-cov" = "0.9.1"`, `"github:bnjbvr/cargo-machete" = "0.10.1"`; delete
      `cargo-binstall`.
- [ ] **Step 2:** `mise lock` → succeeds; `grep -c 'cargo:' mise.lock` → 0.
- [ ] **Step 3:** For each of the four tools, `grep -A12` its `[[tools."…"]]` block in `mise.lock` → has
      `platforms.linux-x64` and `platforms.macos-arm64` entries with a `checksum`. If `cargo-machete`'s linux-x64 entry
      is missing, add the tool option `matching = "musl"` (or the backend's equivalent per `mise help` / docs) and
      re-lock.
- [ ] **Step 4:** Fresh, locked install proves the downloads:
      `MISE_DATA_DIR="$(mktemp -d)" MISE_LOCKED=1 mise install` → all tools install; then
      `mise x -- cargo nextest --version`, `cargo deny --version`, `cargo llvm-cov --version`,
      `cargo machete --version` print the pinned versions.
- [ ] **Step 5:** `mise uninstall --all cargo:cargo-nextest cargo:cargo-deny cargo:cargo-llvm-cov cargo:cargo-machete
      cargo-binstall` (local cleanup only), then `mise run gate` and `mise run audit` → pass.
- [ ] **Step 6:** Commit `mise.toml mise.lock`: `build(tools): Install the cargo tools from prebuilt releases`

### Task 2: Remove commit-check

**Files:**

- Modify: `mise.toml` (delete `"pipx:commit-check"`), `mise.lock`; delete `.mise/locks/pipx-commit-check/`;
  `docs/doctrine/catalogue.md:34` (note: "CLI not pinned; the skill runs `uvx commit-check`")

- [ ] **Step 1:** Make the edits; `mise lock` → succeeds; `grep -c commit-check mise.lock` → 0.
- [ ] **Step 2:** `printf 'feat: Check the trim\n' | uvx commit-check --message --compact` → exit 0 (the skill's
      fallback works with `cchk.toml`).
- [ ] **Step 3:** `hk fix --all && mise run gate` → passes.
- [ ] **Step 4:** Commit with `git add mise.toml mise.lock .mise/locks docs/doctrine/catalogue.md`:
      `build(tools): Drop the unused commit-check pin`

### Task 3: Graph tools move to the opt-in `graph` config environment

**Files:**

- Create: `mise.graph.toml`: `[tools]` with `bun = "1.4.4"`, `"github:zzet/gortex" = "0.64.11"`,
  `"pipx:code-review-graph" = "2.4.0"`, `"pipx:graphifyy" = "0.9.112"`, `fnox = "1.48.0"`, `uv = "0.13.9"`,
  `python = "3.13.18"` (move each key's comment with it); the `[doctor.checks.graph_*]` blocks if mise accepts them
  there
- Modify: `mise.toml` (remove those keys, and the doctor checks if moved), `mise.lock`, `.gitignore` (add
  `/.miserc.local.toml` and `/mise.*.local.toml`), `.github/workflows/ci.yml` (delete the `MISE_DISABLE_TOOLS` line
  and its comment), `tools/graph/README.md` (opt-in section), `CONTRIBUTING.md` (setup note)

- [ ] **Step 1:** Make the moves. Opt-in documented in `tools/graph/README.md` as
      `printf 'env = ["graph"]\n' > .miserc.local.toml`, opt-out per command `MISE_ENV= <command>`.
- [ ] **Step 2:** Default view: `MISE_ENV= mise ls --current | grep -cE '^(bun|fnox|python|uv|github:zzet|pipx:)'` → 0.
      Profile view: `MISE_ENV=graph mise ls --current | grep -cE '^(bun|fnox|python|uv|github:zzet/gortex|pipx:code-review-graph|pipx:graphifyy) '` → 7.
- [ ] **Step 3:** `MISE_ENV=graph mise lock`, then plain `mise lock`; after both, `grep -cE 'tools\."?(bun|fnox|python|uv|github:zzet/gortex|pipx:)' mise.lock` → 7 and no `mise.graph.lock` exists. If the plain run prunes them, set `lockfile_auto_prune = false` in `mise.toml` `[settings]` with a one-line comment, and re-run.
- [ ] **Step 4:** Locked installs both ways in clean data dirs: `MISE_DATA_DIR="$(mktemp -d)" MISE_LOCKED=1 mise install`
      and `MISE_DATA_DIR="$(mktemp -d)" MISE_ENV=graph MISE_LOCKED=1 mise install` → both pass.
- [ ] **Step 5:** `MISE_ENV= mise doctor` → no failing `graph_*` check. If the checks cannot live in `mise.graph.toml`,
      keep them in `mise.toml` and prefix each `run` with `[ "${MISE_ENV#*graph}" = "${MISE_ENV:-}" ] && exit 0;` so they
      pass when the profile is off (state why in a comment).
- [ ] **Step 6:** With the profile off and no graph tools on `PATH`, `git commit --allow-empty -m "test: Probe the hook"`
      → succeeds; then `git reset --soft HEAD~1`.
- [ ] **Step 7:** `mise run gate` (profile off) → passes; `MISE_ENV=graph mise run graph -- --help` (or the task's
      usage) → bun runs.
- [ ] **Step 8:** Commit the files above: `build(tools): Make the code-graph tools an opt-in config environment`

### Task 4: CI jobs install only what they run

**Files:**

- Modify: `.github/workflows/ci.yml` jobs `plan`, `build`, `release`

- [ ] **Step 1:** `plan` and `release`: add `env: { MISE_ENABLE_TOOLS: node }` at job level, with the comment
      "semantic-release is the only tool these jobs run". `build`: replace `- uses: ./.github/actions/setup` with the
      `Install the Rust toolchain` step the `install` job uses (`rustup toolchain install`).
- [ ] **Step 2:** Locally: `MISE_ENABLE_TOOLS=node mise run release -- --dry-run --no-ci` → runs semantic-release and
      prints its plan (no tag is created by a dry run).
- [ ] **Step 3:** `hk check --all` (jactionlint, zizmor, pinact) → passes.
- [ ] **Step 4:** Commit `.github/workflows/ci.yml`: `ci: Install only the tools each release job runs`

### Task 5: Dependabot skips major-version bumps

**Files:**

- Modify: `.github/dependabot.yml` (`cargo` and `npm` entries); `TODO.md` via `xc`

- [ ] **Step 1:** Under the `cargo` and `npm` entries add
      `ignore: [{ dependency-name: "*", update-types: ["version-update:semver-major"] }]` with the comment
      "Major versions are ports, taken as TODO.md tasks; security updates still open pull requests."
- [ ] **Step 2:** `cargo run -q -p xc -- add "Port jiff to 1.0 and jsonschema to its next major (Dependabot #2)" -t deps -p low`
- [ ] **Step 3:** `hk check --all` → passes.
- [ ] **Step 4:** Commit `.github/dependabot.yml TODO.md`: `ci(deps): Leave major-version bumps to planned tasks`

### Task 6: Final check and pull request

- [ ] **Step 1:** `git grep -nE 'cargo-binstall|pipx:commit-check|MISE_DISABLE_TOOLS'` → no hits outside
      `docs/superpowers/`.
- [ ] **Step 2:** `mise run gate` and `mise run audit` → pass.
- [ ] **Step 3:** Open the pull request with `/wip:pr`; its body names the owner's follow-ups: close #2 pointing to the
      new TODO task, and run `mise prune` locally after merge.
