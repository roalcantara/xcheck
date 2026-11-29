# 0004. Plain files in Git, a Rust CLI on usage-rs

- Status: accepted
- Date: 2026-11-29

## Context

The owner's repositories (dots, with `TODO.yaml`, and toma, with `TODO.md`) kept their tasks with `RayanBO/todo`
(todo-cli), whose upstream and documentation are gone. It also dropped unknown fields when it rewrote a file, so the
dots blog pipeline had to serialise its structured metadata into task comments. A replacement had to read and write
both files, keep every field it did not understand, and stay scriptable by people and coding agents.

## Decision

- Tasks live in the repository as plain files: `TODO.md`, `TODO.yaml`, or both kept in sync. Git is the history, the
  review and the merge; there is no database, server or lock.
- xc started as a drop-in replacement for todo-cli's invocations (`add --task`, `add --comment`, `status`, `cwi`), and
  those keep working.
- Unknown YAML fields are kept on every save (ADR 0003 decides which future fields live there).
- xc is a Rust CLI declared with usage-rs (by jdx, the author of mise): one declaration gives parsing, shell completion
  for every shell, and the portable `xc.usage.kdl` spec from which `docs/usage.md` is generated.
- Every interactive choice has a flag (`--yaml`, `--md`, `--both`, `--force`), so no command waits on a prompt that a
  script or an agent cannot answer.

## Alternatives considered

- **Taskwarrior 3.** Rejected: it keeps tasks in its own SQLite database, which loses plain-text diffs in Git, the
  scripts built on the files, and Markdown checkboxes.
- **An existing Markdown task CLI (mdt, tasks).** Rejected: none reads `TODO.yaml`, structured comments, task IDs or
  arbitrary metadata.
- **A Rust CLI on clap 4.** Viable, but replaced by usage-rs: clap builds the tree at runtime and needs completion
  scripts maintained by hand, while usage-rs generates them, and the spec, from the declaration.

## Consequences

- Concurrent edits are Git merges. Random four-character IDs (base62) keep tasks added on different branches from
  colliding.
- What Markdown cannot hold (project, dependencies, wait, annotations, unknown fields) needs `TODO.yaml`; `TODO.md`-only
  mode refuses those writes before saving.
- The CLI's flags and completion follow usage-rs: a word that starts with `-` and a letter is a short flag, which shapes
  the word grammar (ADR 0002).
