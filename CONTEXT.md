# Context & Vocabulary

Canonical terms used across code, tests, config, and docs.

- **task**: One unit of work: ID, description, status, and optional priority, tags, due date, position, meta, and
  comment IDs.
- **ID**: Four random base62 characters (`0-9a-zA-Z`, e.g. `GWY9`), unique within the document; shown as `#GWY9` (`next`
  shows it without `#`). Random rather than sequential so tasks added on different branches rarely collide.
- **status**: `todo`, `in-progress`, `done`, or `blocked`. Accepted aliases: `inprogress`, `progress`, `en-cours`,
  `encours` (and `_` forms such as `in_progress`); `completed` (done); `bloqued` (blocked).
- **blocked reason**: Free text set by `status --set blocked --reason`; another status clears it only when `--reason`
  is passed, and `done`, `start`, `stop`, and `update -s` never clear it.
- **priority**: `low`, `medium`, or `high`; optional.
- **tags**: Comma-separated labels on a task; `--tag`/`--tags` replace them, while `+tag` and `-+tag` add or remove
  individual tags.
- **position**: Where the work lives in code: a path, `path:line`, or URL.
- **meta**: Typed key-value pairs on a task (`xc meta`); a value is JSON when it parses, a string otherwise.
- **comment**: A note with its own ID, attached to one task; deleting the task deletes its comments.
- **annotation**: A dated note in a task's `annotations` list (`entry`, `description`), Taskwarrior's shape; appended
  by `-a`/`--annotate`; YAML only.
- **actor**: A person or agent with an ID and a pseudonym, listed under `# Actors`.
- **project document**: Everything in one TODO file: project name, tasks, actors, comments.
- **store**: Loads and saves the project document in the working directory.
- **format mode**: Which files the store writes: YAML only (`TODO.yaml`), Markdown only (`TODO.md`), or dual-write
  (both). Inferred from the files present, or read from `.xc/config` (or `.todo/config` when that exists); switched with
  `xc cwi`. Switching format mode deletes the file no longer written so only one source of truth remains.
- **authoritative file**: The file read back in dual-write mode: `TODO.yaml`. `TODO.md` is regenerated from it.
- **atomic write**: Every save writes temporary siblings, then renames them into place, so a crash never leaves a
  half-written file.
- **extra fields**: Unknown keys read from `TODO.yaml`, kept and written back unchanged.
- **word**: One CLI argument in the shared grammar (`+tag`, `-+tag`, `@project`, `+EOM`, `%16`, `:ID`, `key:value`,
  `no:field`, `sort:spec`, or plain text) understood by `next`, `add`, and `update`.
- **named date**: A symbolic date name (`TODAY`, `EOD`, `TOMORROW`, `MON`…`SUN`, `EOW`, `SONW`, `EOM`, `SONM`, `EOQ`,
  `EOY`, `LATER`, `SOMEDAY`, `OVERDUE`, `WEEK`) written uppercase after `+` or lowercase after `due:` / `wait:`.
- **dependency**: A task ID listed in a task's `depends` extra field; the task waits on those IDs.
- **wait**: A date in a task's `wait` extra field; `next` hides tasks whose wait date is after today.
- **urgency**: A numeric score stored in `meta.urgency` (set by `%N` or `urgency:N`), used to rank open tasks in `next`.
