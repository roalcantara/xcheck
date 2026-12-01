# Trim the project tooling: design

Date: 2026-12-01 · Size: a small change · Status: awaiting approval

## Intent

The owner is uneasy with how much tooling the repository carries: 31 tools in `mise.toml`, four package ecosystems
(Rust, npm, Python, Bun), and the upkeep that comes with them (lockfiles, `.mise/locks` sidecars, weekly Dependabot pull
requests such as #2, which fails on `jiff` 0.2 → 1.0). CI is not slow (2 min 23 s for the last push to `main`); the
goal is fewer moving parts, not speed.

## Goals

- Remove every tool the default install does not need, and every ecosystem that only serves an optional feature.
- Stop installing tools in CI jobs that do not run them.
- Cut Dependabot noise that needs a human for a major-version port.

## Non-goals

- Replacing semantic-release (cocogitto is ruled out by the owner; the release path in ADR 0001 stays as is).
- Changing the Brewfile or the global mise config: shared tools stay centralised there; this repository keeps pinning its
  own versions, scoped to the project (the spike `docs/superpowers/spikes/2026-12-01-platform-mise-global-tool-dedup-spike.md`
  is closed by this decision).

## Anti-goals

- Any gate or audit check silently dropped. A removed tool either has no check behind it or its check moves with it.
- A formatter swap that rewrites files' key order (see `taplo` below).

## Approaches

1. **Replace whole ecosystems** (semantic-release + both commit linters → one binary). Biggest cut, but the candidate
   was cocogitto, which the owner rejected. Not taken.
2. **Trim tool by tool, release path unchanged.** Taken: removes Python, Bun and the cargo-built installs from the
   default setup without touching how releases are made.
3. **Review document only.** Not taken: the owner asked for the trim itself.

## The design

### Remove from the default install (31 → 22 tools)

| Tool(s)                                                                         | Verdict                                                 | Evidence                                                                                                                                                 |
| ------------------------------------------------------------------------------- | ------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `bun`, `github:zzet/gortex`, `pipx:code-review-graph`, `pipx:graphifyy`, `fnox` | Move to an opt-in config environment, `mise.graph.toml` | Only `tools/graph/` uses them; CI already disables all five with `MISE_DISABLE_TOOLS`                                                                    |
| `python`, `uv`                                                                  | Move to `mise.graph.toml`                               | They exist only to install the `pipx:` tools; once `commit-check` goes, only the graph tools need them                                                   |
| `pipx:commit-check`                                                             | Remove                                                  | No hk step or CI job runs it; the commit gate is `quick-commitlint`. The commit-check skill falls back to `uvx commit-check` and still reads `cchk.toml` |
| `cargo-binstall`                                                                | Remove                                                  | Only speeds up `cargo:` installs, and none remain (next row)                                                                                             |

### Change backend, keep the tool

| Tool             | From → to                                          | Evidence                                                                  |
| ---------------- | -------------------------------------------------- | ------------------------------------------------------------------------- |
| `cargo-nextest`  | `cargo:` → `aqua:nextest-rs/nextest/cargo-nextest` | Registry default                                                          |
| `cargo-deny`     | `cargo:` → `aqua:EmbarkStudios/cargo-deny`         | Registry default                                                          |
| `cargo-llvm-cov` | `cargo:` → `github:taiki-e/cargo-llvm-cov`         | Release assets for `aarch64-apple-darwin` and `x86_64-unknown-linux-gnu`  |
| `cargo-machete`  | `cargo:` → `github:bnjbvr/cargo-machete`           | Release assets for `aarch64-apple-darwin` and `x86_64-unknown-linux-musl` |

Same versions as today; nothing is compiled during `mise install` any more.

### Keep (each runs in hk, CI or a task)

`jactionlint` (workflow syntax), `zizmor` (workflow security), `gitleaks` (history scan), `aqua:jackchuka/mdschema`,
`dprint` (+ `shfmt` through its exec plugin), `hk`, `pkl` (evaluates `hk.pkl`), `ls-lint`, `usage` (generates
`docs/usage.md`), `npm:jscpd`, `npm:@google/design.md`, `pinact`, `shellcheck`, `taplo`, `tombi`, `typos`,
`npm:quick-commitlint`, `node` (semantic-release and the npm tools).

`taplo` stays: `tombi format` on this repository rewrote 6 files and reordered keys (`[workspace.lints]`, workspace
`members`), against the order those files keep on purpose.

### CI

- Drop the `MISE_DISABLE_TOOLS` line: the graph tools are no longer in the default config.
- `Build` job: `cargo build` needs only the Rust toolchain; install no mise tools (as `MSRV` and `Install from source`
  already do).
- `Plan the release` and `Release` jobs: install only `node` (`MISE_ENABLE_TOOLS=node`), since they run only
  semantic-release.

### Dependabot

- `cargo` and `npm`: ignore `version-update:semver-major`. Major bumps such as `jiff` 1.0 are ports, taken on purpose as
  `TODO.md` tasks, not as weekly pull requests. Security updates are unaffected.
- Close #2 with a note pointing to the `jiff` 1.0 task (owner merges or closes; agents do not).

### Docs that move with it

`tools/graph/README.md` (opt-in: `printf 'env = ["graph"]\n' > .miserc.local.toml`), `.gitignore`
(`/.miserc.local.toml`, `/mise.*.local.toml`), `CONTRIBUTING.md` setup notes, the AGENTS.md skills note for
commit-check if it names the CLI pin, and `docs/doctrine/catalogue.md` rows for the removed tools.

## Left to the builder

- Whether `[doctor.checks.graph_*]` and the `tools/graph/tasks.toml` include can live in `mise.graph.toml`; if mise
  refuses either, keep them in `mise.toml` and make the checks pass when the profile is off.
- How `mise lock` keeps the graph tools' entries: run it with the profile on (`MISE_ENV=graph mise lock`) if a plain
  run prunes them, and say so in the `mise.toml` comment.
- The hk graph-refresh step must stay a no-op when the graph tools are absent.
- One commit per row group above, each passing `mise run gate`.
