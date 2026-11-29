# 0003. Future-schema fields live in extra fields until 8NUT

- Status: accepted (interim rule); the migration section is intended, not decided
- Date: 2026-11-28

## Context

[`docs/schema/todo.schema.json`](../schema/todo.schema.json) is the public description of the shape xc's YAML is
moving towards: a dotted `project`, a `depends` list, `meta.urgency`, `wait`, and `annotations` with `entry` and
`description`. It describes today's document and the target fields together, because a file may carry both.

8NUT will move the CLI onto that shape. Until then both shapes have to work: a file written today has to stay readable
afterwards, and a file that already uses the target fields has to stay readable today.

## Decision

The accepted interim rule:

- `project`, `depends`, `wait` and `annotations` are read and written as extra fields of the YAML task, not as typed
  fields of `Task`. Urgency is `meta.urgency`.
- Markdown-only mode refuses any write to them, before touching a file, with
  `TODO.md cannot hold <field> (task #<id>): stay on yaml or both`. Dual-write keeps them in `TODO.yaml` and
  regenerates `TODO.md` without them.
- Unknown fields keep round-tripping unchanged, as they always have: the schema is open at document, task, actor and
  comment level.
- A change to the YAML shape updates the schema in the same commit; `schema_test` checks xc's output against it.

## Migration (intended, not decided)

These are the directions 8NUT is expected to take. None of them is designed yet, and this ADR does not commit to them:

- A one-off migration script rather than a `migrate` command.
- Taskwarrior's names for the new fields: `entry`, `start`, `end`, `modified`.
- Markdown frozen at its current shape.
- A status-change history.
- ID-first commands.
- No full Taskwarrior parity.

8NUT's own design decides; this ADR is then updated or superseded.

## Consequences

Warnings for any work done before 8NUT:

- Do not add typed `Task` fields for `project`, `depends`, `wait` or `annotations` first, or YAML written now will not
  match 8NUT's shape.
- Do not extend Markdown to hold them.
- `depends: []` (what `-:` leaves) and an absent `depends` both mean "no dependencies"; readers must treat them the
  same.
- The word grammar's names are the schema's names, so renaming a field means renaming a word and updating docs/cli.md.
- A change to the YAML shape updates `docs/schema/todo.schema.json` in the same commit.

## Alternatives considered

- **Typed `Task` fields for these now.** Rejected: YAML written now would not match the shape 8NUT settles on, and the
  migration would have to rewrite files that xc itself produced.
- **Extending Markdown to hold them.** Rejected: Markdown is to be frozen, and every field added there is one more
  thing the eventual migration has to read and drop.
