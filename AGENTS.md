# AGENTS.md

## Project overview

`xc` (repository `xcheck`): a Rust CLI that keeps a project's tasks in Git as `TODO.md`, `TODO.yaml`, or both kept in lossless sync, with
`--json` output for coding agents.

## Repository map

- `crates/xc-core/`: pure domain logic (task model, Markdown and YAML formats, store with atomic dual-write, ID
  generator). No CLI, terminal-colour, or binary dependency.
- `crates/xc/`: binary crate. `cli.rs` declares the command line (usage-rs), `commands/<name>.rs` runs one
  subcommand each, `output.rs` is the only place output streams live.
- `crates/xc/tests/snapshots/`: golden output of every command (insta).
- `assets/brand/`: the brand mark and palette.
- `docs/adr/`: architecture decision records.
- `docs/schema/`: JSON Schema of `TODO.yaml` (`todo.schema.json`), checked by `crates/xc-core/tests/schema_test.rs`.
- `docs/doctrine/`: the project doctrine: stage map, catalogue of skills, tools, techniques and conventions, and record
  templates. Project changes follow [docs/doctrine/README.md](docs/doctrine/README.md).
- `docs/superpowers/`: tracked specs, plans, research notes and spikes ([ADR 0006](docs/adr/0006-tracked-specs-and-plans.md)).
- `tools/graph/`: code graphs for agents (code-review-graph MCP server, Gortex, Graphify); `mise run graph`, see its
  README. Graph outputs are local state and never committed.
- `PRODUCT.md`: why `xc` exists, users, principles, and anti-goals.
- `DESIGN.md`: how output looks (voice, colours, columns, glyphs), in the DESIGN.md format. Read before changing output.
- `docs/cli.md`: what each command does, prints and exits with. `docs/usage.md`: flags and commands, generated from
  `xc.usage.kdl` (`hk fix --all` regenerates it).
- `CONTEXT.md`: domain vocabulary.
- `CONTRIBUTING.md`: human onboarding, workflow pointers, and architecture overview.
- `TODO.md`: pending work, managed with `xc` itself (see Tasks).

## Core engineering rules

- `xc-core` must never depend on `usage-rs`, `usage`, `owo-colors`, or `xc`, directly or transitively. The
  `core-purity` hk step enforces it; do not bypass it.
- Keep quality gates and lint thresholds unchanged (`unsafe_code = "forbid"`, clippy `pedantic`, `print_stdout` and
  `print_stderr`, `-D warnings`, jscpd threshold 0). No crate- or module-wide `allow`; use scoped
  `#[expect(…, reason = "…")]` only.
- Commands write through the `out` writer they are given, never `println!`; errors are returned, and `main` prints them
  once as `error: <message>` with exit code 1.
- Writes are atomic (temporary sibling, then rename) and lossless: unknown YAML fields (`extra`) survive every
  round-trip.
- A change to the YAML shape updates `docs/schema/todo.schema.json` in the same commit; `schema_test` checks xc's
  output against it.
- A change to output must update its snapshot (`INSTA_UPDATE=always cargo nextest run -p xc`, then review each
  `.snap` diff) and DESIGN.md (the look) or docs/cli.md (the behaviour) in the same commit. A refactor must leave every snapshot unchanged.

## Naming conventions

- Crate directories kebab-case; Rust files and modules snake_case; one concept per file.
- Prefer `module.rs` with `module/` children; no `mod.rs`.
- Use the domain vocabulary in [CONTEXT.md](CONTEXT.md).

## Setup

```bash
mise run setup
```

## Validation

```bash
mise run gate
```

It runs, in order, stopping at the first failure: `cargo nextest run`, `cargo test --doc`, `cargo clippy -D warnings`,
`cargo build --release`, `hk check --all`, `cargo deny check`, and `cargo doc -D warnings`. `mise run gate --fast` runs
only the first three. `mise run audit` runs all of the gate's checks plus the slow and release ones (coverage,
full-history gitleaks, zizmor).

## Testing expectations

- Write the failing test first. Unit tests sit beside the code in `#[cfg(test)]` modules; integration tests live in
  `crates/*/tests/`.
- CLI output is verified with insta snapshots in `crates/xc/tests/output_test.rs`; fixtures use fixed task IDs.

## Commits

Conventional Commits with a sentence-case subject, at most 72 characters.

The type decides the release ([docs/adr/0001-releases.md](docs/adr/0001-releases.md)): `feat`, `fix` and `perf` ship on
the next merge to `main`; `ref`, `docs`, `chore`, `test`, `ci`, `build` and `style` do not. The changelog parser reads any
body line that starts with "BREAKING CHANGE" (any case) as a breaking-change note: never start a body line with
those words unless the commit really is one. Before 1.0, a breaking
change bumps the minor version.

Stage named paths with `git add <paths>`, then run `git commit`; never `git commit <paths>` and never `git commit -a`.
Format with `hk fix --all` before running the gate; `hk check --all` and `mise run gate` only check.

## Tasks

`TODO.md` is written only by `xc`; never edit it by hand (no formatter touches it either). From the repository root:

```bash
cargo run -q -p xc -- list                       # open work
cargo run -q -p xc -- add "Subject" -t tag -p medium
cargo run -q -p xc -- start <id>
cargo run -q -p xc -- done <id>                  # stage TODO.md with the commit that finishes it
```

Do not run `xc cwi` or `xc init` here: they would change the repository to another format or write `.xc/config`.

## Specs, plans and releases

- Design specs, implementation plans, research notes and spikes go in `docs/superpowers/` and are tracked
  ([ADR 0006](docs/adr/0006-tracked-specs-and-plans.md)). They never contain personal data, credentials, the contents of
  private repositories or private examples, only the lessons drawn from them.
- When a spec is implemented, its non-goals, environment, rejected options and late decisions move in the same pull
  request into the document that owns them: [PRODUCT.md](PRODUCT.md), [DESIGN.md](DESIGN.md),
  [docs/cli.md](docs/cli.md) or an ADR in [docs/adr/](docs/adr/).
- CI runs the same mise tasks as a terminal (`mise run gate`, `mise run audit`); a check exists in one place only.
- Agents never merge pull requests, push to `main`, or create or move tags: the owner merges, and releases are made by
  CI ([ADR 0001](docs/adr/0001-releases.md)).

## Agent skills

Decisions on skills, tools, techniques and conventions are recorded in the
[catalogue](docs/doctrine/catalogue.md); this table lists what is installed today.

Install or restore the lock-managed skills in `skills-lock.json` into `.agents/skills/`:

```bash
skills experimental_install --yes --project
```

| Skill                        | Source                                         | Use it when                                                                   |
| ---------------------------- | ---------------------------------------------- | ----------------------------------------------------------------------------- |
| `crafting-effective-readmes` | `softaworks/agent-toolkit`                     | Writing, updating, or reviewing `README.md` (`.mdschema.yml` enforces layout) |
| `documentation-and-adrs`     | `addyosmani/agent-skills`                      | Writing ADRs (`docs/adr/`), reviewing prose, or checking doc drift            |
| `find-skills`                | `vercel-labs/skills`                           | Discovering and vetting public agent skills with `skills find`                |
| `hk-configure`               | `jdx/hk`                                       | Adding or changing checks, builtins, or hooks in `hk.pkl`                     |
| `hk-debug`                   | `jdx/hk`                                       | Diagnosing failing or unexpectedly skipped `hk` checks and git hooks          |
| `mise-expert`                | `samhvw8/dot-claude`                           | Managing tool pins, tasks, or doctor checks in `mise.toml`                    |
| `rust-best-practices`        | `apollographql/skills`                         | Writing or reviewing idiomatic Rust, clippy `pedantic`, and `insta` snapshots |
| `rust-testing`               | `affaan-m/ECC`                                 | Rust TDD, property-based testing, and `cargo-llvm-cov` coverage               |
| `usage`                      | `jdx/usage`                                    | Working with `usage-rs`, `xc.usage.kdl`, completions, or `mise` `usage`       |
| `debug-issue`                | [tools/graph/README.md](tools/graph/README.md) | Systematic debugging using the code-review-graph MCP server                   |
| `explore-codebase`           | [tools/graph/README.md](tools/graph/README.md) | Navigating codebase structure and call graphs via CRG                         |
| `refactor-safely`            | [tools/graph/README.md](tools/graph/README.md) | Planning refactors with CRG dependency and blast-radius analysis              |
| `review-changes`             | [tools/graph/README.md](tools/graph/README.md) | Structured change review using CRG impact analysis                            |
