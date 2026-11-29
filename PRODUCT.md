# Product

<!-- impeccable:product-schema 1 -->

## Platform

terminal (a command-line tool; impeccable's web, iOS and Android values do not apply)

## Users

- Developers who want their task list versioned, reviewed and branched with the code, without a server.
- Coding agents that read and update tasks through `--json` and stable IDs, guided by [AGENTS.md](AGENTS.md),
  [CONTEXT.md](CONTEXT.md), [DESIGN.md](DESIGN.md) and [docs/cli.md](docs/cli.md).

The first users are the owner's own repositories: this one, which manages its `TODO.md` with xc, and the owner's
dotfiles.

## Product Purpose

Task trackers outside the repository drift from the code, need an account and a server, and are awkward for coding
agents. A hand-edited `TODO.md` stays close to the code but has no structure an agent can query safely. xc keeps tasks
in Git as plain files: Markdown for people reading a pull request, YAML for tools, or both kept in sync, with one fast
CLI and `--json` output on top.

xc began as a drop-in replacement for todo-cli (`RayanBO/todo`), whose upstream is gone and which dropped unknown
fields on every save ([ADR 0004](docs/adr/0004-foundations.md)). Success: a project's tasks live, change and merge with
its code, and an agent can act on them without scraping.

## Positioning

Two formats over one task list, losslessly: `TODO.md` reads well in a diff, `TODO.yaml` keeps every field (including
ones xc does not know), and dual-write keeps both in step. Neither a database-backed tracker nor a Markdown-only
checklist does both.

## Operating Context

Run from a repository root, in a terminal or by an agent. Output is designed for Ghostty in 24-bit colour on a dark
theme ([DESIGN.md](DESIGN.md)); pipes and `--raw` get plain text, `--json` gets JSON. Releases come from Conventional
Commits ([ADR 0001](docs/adr/0001-releases.md)).

## Capabilities and Constraints

- Commands: `init`, `add`, `update`, `list`, `next`, `show`, `done`, `start`, `stop`, `status`, `meta`, `tags`,
  `delete`, `cwi`, `completion`, `usage` ([docs/cli.md](docs/cli.md)).
- One word grammar for `add`, `update` and `next` (`+tag`, `@project`, `+EOW`, `%16`, `:ID`;
  [ADR 0002](docs/adr/0002-word-grammar.md)).
- Compatibility: files written by older versions keep loading; the `--json` shape stays stable; CRLF files read
  correctly.
- Safety: every write is atomic; an error is raised before any write, and leaves every file byte-identical.
- `TODO.md` cannot hold projects, dependencies, wait dates, annotations or unknown fields; Markdown-only mode refuses
  those writes rather than dropping data.

## Brand Commitments

- Name: the repository is `xcheck`, the command `xc`.
- Tagline: _"Zero ceremony. Dual-format. Tasks in Git."_
- Mark: "The Dual Flux" in Zinc and Rose Coral ([`assets/brand/`](assets/brand/README.md),
  [ADR 0005](docs/adr/0005-brand-and-palette.md)).
- Voice: a precise, quiet UNIX tool ([DESIGN.md](DESIGN.md#overview)).

## Evidence on Hand

This repository's own [TODO.md](TODO.md), managed with xc; the test fixtures in
[`crates/xc-core/tests/fixtures/`](crates/xc-core/tests/fixtures/), taken from real task files. No benchmarks, users
or testimonials beyond those.

## Product Principles

1. **Files in Git are the database.** No server, no lock, no account; history and review come from Git.
2. **Lossless in YAML, safe on switch.** Every save keeps what it did not write; switching to a format that cannot hold
   something is refused, not lossy.
3. **Human and agent on equal footing.** Markdown reads well in a diff; YAML, `--json` and one word grammar are typed
   for tools and quick for people.
4. **IDs that survive branches.** Short random IDs, not counters, so parallel branches rarely collide.
5. **Fast, quiet, never blocking.** A single Rust binary, one line per result, nothing a script would have to skip,
   and no prompt without a flag that answers it.

## Anti-goals

- A hosted service, sync backend, or web UI.
- A project-management suite (boards, sprints, estimates, notifications), or full Taskwarrior parity.
- Rewriting a file the user did not ask to change, or losing a field it does not understand.
- Output that needs scraping: anything an agent needs is available as `--json`.

## Accessibility & Inclusion

Most colour repeats a word or letter beside it (status words, priority letters, dates). Where it does not, in `next`'s
in-progress chip and waiting tasks, `--raw` spells it out as `(doing)`, `(blocked)` and `(waiting)`. `NO_COLOR`,
`--raw` and `--json` give plain output. Colour-blind palettes, light themes and other terminals are not designed for
([DESIGN.md](DESIGN.md#overview)).
