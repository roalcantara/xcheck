# Contributing to xc

## Your first change

1. Clone the repository.
2. Run the toolchain and hook setup in [AGENTS.md — Setup](AGENTS.md#setup).
3. Create a branch with a prefix accepted by `cchk` (for example `feat/<topic>`, `fix/<topic>`, `chore/<topic>`).
4. Make your change following [AGENTS.md](AGENTS.md) and the vocabulary in [CONTEXT.md](CONTEXT.md).
5. Format, validate, and commit following [AGENTS.md — Validation](AGENTS.md#validation) and
   [AGENTS.md — Commits](AGENTS.md#commits).

## Development workflow

Project changes (gates, tooling, skills, agent docs) follow the [project doctrine](docs/doctrine/README.md).

| Command                                 | Reference                                                         |
| --------------------------------------- | ----------------------------------------------------------------- |
| `mise run setup`                        | [AGENTS.md — Setup](AGENTS.md#setup)                              |
| `mise run gate` / `hk check --all`      | [AGENTS.md — Validation](AGENTS.md#validation)                    |
| `mise run graph setup`                  | [tools/graph/README.md](tools/graph/README.md)                    |
| `mise doctor project`                   | [tools/graph/README.md](tools/graph/README.md#health-diagnostics) |
| `mise run release -- --dry-run --no-ci` | [ADR 0001](docs/adr/0001-releases.md)                             |

## Architecture

`xc` is split into two crates: `xc-core` holds the pure task domain (model, IDs, formats, and store) and `xc`
holds the CLI binary (argument parsing, commands, completion, and terminal output).

See [AGENTS.md — Repository map](AGENTS.md#repository-map) for the full folder layout,
[AGENTS.md — Core engineering rules](AGENTS.md#core-engineering-rules) for crate-purity boundaries,
[CONTEXT.md](CONTEXT.md) for vocabulary, and [DESIGN.md](DESIGN.md) for how output looks and [docs/cli.md](docs/cli.md) for what each command does.

## Standards, testing and releases

[AGENTS.md](AGENTS.md) owns contributor and agent rules:

- [Core engineering rules](AGENTS.md#core-engineering-rules) and [Naming conventions](AGENTS.md#naming-conventions)
- [Setup](AGENTS.md#setup) and [Validation](AGENTS.md#validation)
- [Testing expectations](AGENTS.md#testing-expectations)
- [Commits](AGENTS.md#commits)
- [Tasks](AGENTS.md#tasks) for working with [TODO.md](TODO.md)
- [Agent skills](AGENTS.md#agent-skills)

Releases are automated by semantic-release from Conventional Commits; see [ADR 0001](docs/adr/0001-releases.md).
Merge pull requests with a merge commit or a rebase: squash merging is off, because semantic-release would read only
the squash commit's title and lose the commits inside it.
