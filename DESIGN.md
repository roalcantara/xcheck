# Design

The CLI's output contract: what each command prints, in which colour, on which stream, and with which exit code. It
documents what xc does today. The snapshots in [`crates/xc/tests/snapshots/`](crates/xc/tests/snapshots/) are the
byte-exact reference and win wherever this file differs. Visual identity (icon, palette) is in
[`assets/brand/`](assets/brand/README.md).

## Voice

A precise, quiet UNIX tool. One line per result, no exclamation marks, no chatter. Success lines start with a green `✓`;
errors start with `error:` and say what to do when there is a fix (`Use --force to overwrite.`).

## Streams and exit codes

- Results go to stdout. Command errors go to stderr as one line, `error: <message>`, and exit `1`.
- Argument and CLI parse errors print usage to stderr and exit `2`.
- Success exits `0`. Nothing else is printed on success; `--json` output is pure JSON with an empty stderr.

## Colour

Colour is applied with `owo-colors`. It is enabled on a terminal stream, unless overridden by standard environment
variables: `false` when `NO_COLOR` is set and non-empty; else `true` when `CLICOLOR_FORCE` is set, non-empty and not
`0`; else `is_terminal`.

| Element                                                                        | Style                               |
| ------------------------------------------------------------------------------ | ----------------------------------- |
| `✓` success mark                                                               | bright green                        |
| `error` label                                                                  | bright red, bold                    |
| task ID after a status change, `update`, `delete`, `show`'s title, `list` rows | bold                                |
| metadata key in `meta set` / `meta unset`                                      | bold                                |
| table headers                                                                  | bold                                |
| table rule, `-` placeholders, tags                                             | dimmed                              |
| status `Todo`                                                                  | dimmed                              |
| status `InProgress`                                                            | bright yellow                       |
| status `Done`                                                                  | bright green                        |
| status `Blocked`                                                               | bright red                          |
| priority `High` / `Medium` / `Low`                                             | bright red / bright yellow / dimmed |
| `No tasks found.`                                                              | dimmed                              |

IDs in `add` messages, errors and `show`'s metadata lines are not bold.

## Global options

`-f, --file <path>`, or `XC_FILE` when the flag is absent, selects the TODO file every command works on. The flag
wins over the variable. The target is a **directory**: xc behaves exactly as if run there, reading its
`.xc/config` and honouring dual-write. A path to `TODO.yaml` or `TODO.md` resolves to its parent directory, whether
or not the file exists; any other file name is an error. A relative path is resolved against the current directory,
and `~` is left to the shell.

## Commands

Examples run against two tasks, `aaaa` (medium, `setup`) and `bbbb` (high, `setup, docs`). Colour codes are left out.

### `init`

```text
$ xc init --md --project demo
✓ Initialized project tasks in /path/to/repo
```

`--md` writes `TODO.md`, `--yaml` (the default) writes `TODO.yaml`, `--both` writes both. `init` writes into the `-f` target when given. If either file exists:
`error: TODO file already exists. Use --force to overwrite.` (exit 1). `--force` has no short form; `-f` selects the target. With `--force`, the file of the format no longer written is deleted. Passing more than one format flag errors: `error: choose one of --yaml, --md or --both`. Project names cannot contain `-->` (`error: project name cannot contain '-->'`).

### `add`

```text
$ xc add "Third task" -p low -t a,b
✓ Added task #Xy7Q "Third task"
$ xc add Fix login +bug @web.auth +EOW %16 :aaaa
✓ Added task #Xy7Q "Fix login"
$ xc add "Third task" -a "from review"
✓ Added task #Xy7Q "Third task", with annotation
$ xc add --task-id aaaa -c "A note"
✓ Added comment to task #aaaa
```

Positional arguments are read as words: sugar words set task fields and all remaining words join with single spaces as
the description. An argument containing whitespace (e.g. `"Document the @mention feature"`) is always literal
description text and never parsed as sugar; `--task` and `--task-id` comment text are also always literal.

| Short form  | Long form                             | Meaning                                         |
| ----------- | ------------------------------------- | ----------------------------------------------- |
| `+tag`      | —                                     | add tag                                         |
| `@proj.sub` | `project:proj.sub`                    | set `project` (YAML / dual-write only)          |
| `+NAME`     | `due:<name>` / `due:YYYY-MM-DD`       | set `due` (uppercase `+NAME`, lowercase `due:`) |
| —           | `wait:<name>` / `wait:YYYY-MM-DD`     | set `wait` (YAML / dual-write only)             |
| `%N`        | `urgency:N`                           | set numeric `meta.urgency`                      |
| `:ID`       | `depends:ID` (or comma list)          | add dependency (must exist; YAML / both only)   |
| —           | `priority:H\|M\|L\|high\|medium\|low` | set priority                                    |

The ID is four random base62 characters. Priority flag `-p` takes `low`, `medium`, `high`, or `none` (clears priority).
Setting the same field twice (two words or a flag and a word) errors before any write (`<field> set twice: <first> and
<second>`, e.g. `tags set twice: --tags and +b`, `due set twice: --due and +EOM`, `description set twice: --task and
words`). Removal/clearing words (`-+tag`, `-+`, `-@`, `-:ID`, `-:`, `due:`) and filter-only dates (`+WEEK`, `+OVERDUE`)
error before any write. In Markdown-only mode, words writing `project`, `depends`, or `wait` refuse with
`TODO.md cannot hold <field> (task #<id>): stay on yaml or both`. Errors:

```text
error: invalid priority 'urgent'. Valid values: low, medium, high, none
error: task description is required (e.g. `xc add "Task description"`)
error: comment text is required when specifying --task-id
error: task #zzzz not found
error: -+bug removes a tag; add creates a new task
error: +WEEK only filters; use a date such as +EOW
```

### `update`

```text
$ xc update aaaa -d Renamed -p high --tag docs
✓ Updated task #aaaa
$ xc update aaaa +ux -+bug @web.api +TOMORROW %5 -a "Moved after review" -s in-progress
✓ Updated task #aaaa, with annotation
```

`update` accepts the same words as `add` after the task ID, plus removal and clearing forms:

| Form           | Meaning                                                             |
| -------------- | ------------------------------------------------------------------- |
| `-+tag` / `-+` | remove one tag / clear all tags                                     |
| `-@`           | clear `project`                                                     |
| `-:ID` / `-:`  | remove one dependency / clear all (`depends: []`)                   |
| `field:`       | clear `project`, `due`, `wait`, `urgency`, `priority`, or `depends` |
| `depends:-ID`  | remove dependency (may be comma-combined with `ID`)                 |

Removing an absent tag or dependency is a no-op. Any leftover non-sugar words replace the description; if none are
given, the description is unchanged. Near-miss sugar words (`%abc`, `@`, `@a..b`, `:x`) and `key:value` words with an
unknown key (`effort:S`) error before any write instead of silently renaming the task (`'<word>' is not a valid word;
quote it with -d to set the description`); `no:field` and `sort:spec` give `'<word>' only works in next`. On `add` all
of these are description text.

`-t`/`--tags` replace the task's tags; `--tag` is a long-only alias, used only when `--tags` is absent. `-s`/`--status`
sets status using the existing aliases and keeps `blocked_reason` intact. `-a`/`--annotate` appends a dated annotation
and adds `, with annotation` to the success line. Setting a field with both a flag and a word errors (`<field> set
twice: <first> and <second>`, e.g. `description set twice: -d and words`, `due set twice: --due and +EOM`). A task
cannot depend on itself (`task #<id> cannot depend on itself`), unknown dependencies error (`task #<id> not found`), and
Markdown-only mode refuses writes to `project`, `depends`, `wait`, or `annotations` before any write.

### `list` (also bare `xc`)

```text
$ xc list
ID     STATUS       PRIORITY   TITLE                          TAGS
──────────────────────────────────────────────────────────────────────
#aaaa  Todo         Medium     First task                     setup
#bbbb  Todo         High       Second task                    setup, docs
```

Status and priority columns are padded before colouring so they align cleanly. Filters: `-s` status (aliases below; errors on unknown values),
`-t` tag, `-p` priority (`none` matches tasks without priority; errors on unknown values). Empty result: `No tasks found.`.

`--tasks` prints one plain line per task, for shell completion:

```text
[Todo] [Medium] aaaa — First task
```

`--json` prints a JSON array of task objects (shape under `show`).

### next (also nx)

Lists open tasks (status not `Done`, and `wait` absent or not after today), `InProgress` first, then by
`meta.urgency` descending (missing or non-numeric last), then priority `High`, `Medium`, `Low`, none, then ID
ascending. Filter words narrow the list:

- `@project` (project or dotted subproject; any of several); `-@project` excludes that project and its subprojects
  (tasks with no project are kept)
- `+tag` (all must match); `-+tag` excludes any task with that tag
- `+NAME`: uppercase named dates matched against a parseable `due` date (any of several; uppercase only, so they shadow
  a literal tag of the same name). `-+NAME` excludes tasks due in that window (tasks with no due date are kept). Weeks
  start on Monday (ISO):
  - `+TODAY`, `+EOD`: due today
  - `+TOMORROW`: due tomorrow
  - `+MON` … `+SUN`: due on the next occurrence of that weekday (today excluded)
  - `+EOW`: due today through Sunday of this week
  - `+SONW`: due Monday of next week
  - `+EOM`: due today through the last day of this month
  - `+SONM`: due the 1st of next month
  - `+EOQ`: due today through the last day of this quarter
  - `+EOY`: due today through 31 December this year
  - `+LATER`, `+SOMEDAY`: due `9999-12-30`
  - `+OVERDUE`: due before today
  - `+WEEK`: due today through today + 6
- Field filters (`field:value`, all must match):
  - `project:x`: same as `@x`, subprojects included
  - `due:DATE` / `due:<name>`: matches that day (ignoring any time) or the lowercase named date's window
  - `wait:DATE` / `wait:<name>`: matches `wait` on open tasks already shown (never brings future-waiting tasks back)
  - `depends:ID`: task depends on `ID` (`depends:-ID` errors with `depends:-ID only works on update`)
  - `priority:H|M|L|high|medium|low`: exact priority
  - `urgency:N`: exact numeric `meta.urgency`
  - Invalid values for a known field key error before output (`invalid date '<v>'. Use YYYY-MM-DD, YYYY-MM-DD HH:MM, or a named date such as eom`, `invalid priority '<v>'. Valid values: low, medium, high, H, M, L`, `urgency must be a number`).
- Missing-field filters (`no:<field>`, all must match): `no:due`, `no:project`, `no:tags` (empty), `no:wait`,
  `no:urgency`, `no:depends` (absent or empty), `no:priority`. Negating a field filter (`-due:eom`) is not supported
  because `-d…` is parsed as a flag; use `no:` for missing fields.
- Sorting (`sort:<spec>` word or `--sort <spec>` flag): comma-separated keys with optional `+` (ascending) or `-`
  (descending) suffix (e.g. `sort:due+,urgency-`). Supported keys: `due`, `urgency`, `priority`, `project`, `id`,
  `status` (`in-progress`, `todo`, `blocked`), `created` (lexicographic on the stored string). Default direction is
  ascending, except `urgency` and `priority` (descending: most urgent / highest first). Tasks missing a key sort last
  regardless of direction, and `id` ascending is always the final tie-breaker. With no sort given, the default order
  (`InProgress` first, then `meta.urgency` descending, priority `High`/`Medium`/`Low`/none, then ID ascending) applies.
  Passing both `--sort` and `sort:`, or two `sort:` words, errors (`sort set twice: <first> and <second>`); unknown or
  empty keys error (`unknown sort key '<k>' (use due, urgency, priority, project, id, status, created)`).
- `key:value` for any other key: scalar equality or list membership in `meta` (any per key). Note: `project:`, `due:`,
  `wait:`, `depends:`, `priority:`, `urgency:`, `no:`, and `sort:` are reserved rather than `meta` keys.
- Plain words: case-insensitive substring in description (all must match).

Empty result prints `No tasks found.` (or `[]` with `--json`) and exits `0`. `next` is read-only.

For `next` only, the 24-bit true-colour table overrides the shared colour table above:

```text
ID     P  DUE     PROJECT         DESCRIPTION
gLIS   H  6d      @web.auth       Add rate limiting to the login endpoint
nYv5   L  -       @docs.guide     Write migration guide for dual-write mode  +docs
```

Column widths (with 2-space alleys): ID 6, P 1, DUE 6 (rulers: P 8, DUE 11, PROJECT 19, DESCRIPTION 35; 45 cells for
description at 80 columns). With `-l`/`--long`, `URG` (5), `TAGS` (17), and `WHY` (23) columns are added; narrow windows
drop `WHY`, then `TAGS` (falling back to inline tags after the description), then `URG` until `DESCRIPTION` has at least
30 cells. When no shown task has a `project`, the `PROJECT` column is omitted.

| Element                   | Style                                                                                                          |
| ------------------------- | -------------------------------------------------------------------------------------------------------------- |
| header band               | background `#161b22`, muted `#737aa2` bold labels                                                              |
| ID                        | `#7aa2f7` bold, without `#`, inside a 6-cell lane                                                              |
| task in progress          | green `#9ece6a` chip with `#1d202f` bold ID, framed by `▕` (U+2595) and `▏` (U+258F) in `#9ece6a`              |
| priority                  | bold letter `H`/`M`/`L` in `#ff9e64` / `#e0af68` / `#cec0ac`; blank when absent                                |
| DUE overdue               | `{n}d` in `#f7768e` bold                                                                                       |
| DUE today / within a week | `today` or weekday (`Mon`–`Sun`) in `#c0caf5` bold                                                             |
| DUE later / far / none    | `{n}d` (7–59d) or date (`Feb 20` under 300d, `Jan'28` from 300d on) in `#a9b1d6`; `-` in `#737aa2` when absent |
| project                   | `@top` bold in a stable 8-colour hash, `.sub` at 70% mixed over `#1d212f`                                      |
| tags                      | `#03ffd2` (bold when following the description after two spaces)                                               |
| URG (`-l`)                | right-aligned one decimal in `#c0caf5` (`#737aa2` when negative or `-`)                                        |
| WHY (`-l`)                | lead purpose bold `#c0caf5`, remaining purposes `#737aa2`                                                      |
| description               | `#c0caf5`, muted `#737aa2` when waiting (`Blocked` or open `depends`); search matches underlined               |

`--raw` (and any non-terminal stdout, or `NO_COLOR` on a terminal) prints uncut, tab-separated plain text without
headers, colours, or Nerd Font glyphs: `id`, priority letter (`H`/`M`/`L`/empty), exact stored `due`, `@project`, and
description prefixed with `(doing)`, `(blocked)`, or `(waiting)` (followed by a space) plus trailing `+tags`. `-l --raw` adds urgency,
`+tags`, and space-separated purposes (lead first) as separate columns and does not repeat tags after the description.
`CLICOLOR_FORCE` on a pipe renders the coloured table at `COLUMNS` wide (default 80).

### `done`, `start`, `stop`, `status`

```text
$ xc done aaaa
✓ Task #aaaa marked as done
$ xc done aaaa -a shipped
✓ Task #aaaa marked as done, with annotation
$ xc start aaaa
✓ Task #aaaa marked as in-progress
$ xc stop aaaa
✓ Task #aaaa marked as todo
$ xc status aaaa --set blocked --reason Waiting
✓ Task #aaaa status set to Blocked
```

Accepted status values and aliases are defined in [CONTEXT.md](CONTEXT.md). `--set blocked` stores `--reason` (or clears it when absent). Another status clears the reason
only when `--reason` is passed; `done` and `start` never clear it. `stop` sets `todo` from any status; like `done` and
`start`, it never clears the reason. Error:
`invalid status 'nope'. Valid values: todo, in-progress, done, blocked`.

### `-a`, `--annotate`

`-a`, `--annotate "<text>"` on `add`, `update`, `done`, `start` and `stop` appends `{entry: <date>, description: <text>}` to the
task's `annotations` list and writes it in the same save as the status change or the new task. `entry` is today's local
date (`YYYY-MM-DD`, overridable with `XC_TODAY`); existing entries, their order and their unknown keys are left
untouched, and the new one goes last. Markdown-only mode refuses `-a` before any write
(`error: TODO.md cannot hold annotations (task #<id>): stay on yaml or both`); dual-write keeps the annotation in
`TODO.yaml` and regenerates `TODO.md` without it. The success line gains `, with annotation`. Errors are checked in this
order, and a refusal leaves every file byte-identical: `annotation must be a single line`, `--task-id` together with
`-a` (`add` only), unknown task, Markdown-only, `annotations` present but not a list.

### `show`

```text
$ xc show bbbb
Task #bbbb: Second task
  Status: Todo
  Priority: High
  Tags: setup, docs
```

Optional lines appear in order when present: `Due: …`, `Blocked reason: …`, `Position: …`, a `Metadata:` block
(four-space-indented `key: value` lines), and a `Comments:` block (four-space-indented `#<id> <text>` lines). `--json` prints one task:

```json
{
  "id": "bbbb",
  "status": "Todo",
  "description": "Second task",
  "due": null,
  "actors": [],
  "comments": [],
  "blocked_reason": null,
  "tags": ["setup", "docs"],
  "priority": "High",
  "created": null,
  "position": null
}
```

`meta` appears only when set; unknown fields read from `TODO.yaml` are kept and printed alongside.

### `meta`

```text
$ xc meta aaaa set owner ro
✓ Set metadata owner for task #aaaa
$ xc meta aaaa get owner
ro
$ xc meta aaaa unset owner
✓ Removed metadata owner from task #aaaa
```

`set` parses the value as JSON and falls back to a string; `get` prints strings bare and other values as JSON; `rm` is
an alias of `unset`. Errors:

```text
error: metadata key 'missing' not set on task #aaaa
error: value required for `meta set <key> <value>`
error: meta keys cannot contain ':'
error: unknown meta action 'frob'. Use set, get, or unset
```

### `tags`

```text
$ xc tags
  docs               1
  setup              2
```

Sorted by name; name padded to 15, count right-aligned to 4.

### `delete`

```text
$ xc delete bbbb
✓ Deleted task #bbbb
```

Also deletes the task's comments.

### `cwi`

```text
$ xc cwi
Current working format: MdOnly
$ xc cwi both
✓ Switched working format to Both
```

Values `yaml`, `md`, `both`; printed as `YamlOnly`, `MdOnly`, `Both`. Switching deletes the file the new format no longer writes (`md` deletes `TODO.yaml`, `yaml` deletes `TODO.md`, `both` deletes nothing). Switching to `md` refuses if the document contains data Markdown cannot hold (actor types, actor pictures, task actors, comment actors, unknown fields, multi-line text, meta keys with `:`, a project name with `-->`, comment links missing from the task): `error: TODO.md cannot hold <what> (<target>): stay on yaml or both`. Any switch refuses while `TODO.md` holds unrecognised lines. A refused switch writes nothing, config included. Error: `format must be 'yaml', 'md', or 'both'`.

### `completion`, `usage`

`completion <shell>` generates the shell completion script for the named shell (`bash`, `elvish`, `fish`, `nu`, `nushell`, `powershell`, `pwsh`, `zsh`). Supports `--install` to write the script where the shell looks for it, and `--force` to replace an existing file. Unsupported shells exit 2.

`usage` prints the full portable `.usage.kdl` CLI specification generated from the CLI declaration.

## Errors shared by all commands

- `no TODO file found in directory` when neither `TODO.md` nor `TODO.yaml` exists.
- `no such directory: <path>` when the `-f`/`XC_FILE` target does not exist.
- `--file must be a directory, TODO.yaml or TODO.md: <path>` when the target exists but is another file name.
- `duplicate task ID #<id> in <file>` when a file contains repeated task IDs.
- `TODO.md line <line> is not something xc writes: <text>` when `TODO.md` contains unrecognised content.
- `TODO.md cannot hold <what> (<target>): stay on yaml or both` when format conversion would lose fields.
- `task #<id> not found` for an unknown ID.
- `<field> must be a single line` when multi-line text is passed for a single-line field.
- `--annotate cannot be used with --task-id` when `add` gets both.
- `TODO.md cannot hold annotations (task #<id>): stay on yaml or both` when `-a` is used in Markdown-only mode.
- `annotations of task #<id> is not a list` when a task's `annotations` is not a YAML sequence.

## Files

| Mode       | Files                   | Authoritative |
| ---------- | ----------------------- | ------------- |
| YAML only  | `TODO.yaml`             | `TODO.yaml`   |
| Markdown   | `TODO.md`               | `TODO.md`     |
| Dual-write | `TODO.yaml` + `TODO.md` | `TODO.yaml`   |

Switching formats (`cwi` or `init --force`) deletes the file no longer written. When both files exist, loading follows the configured format (`TODO.md` for `MdOnly`, else `TODO.yaml`). In `TODO.md`, tasks with comments record them with a trailing two-space-indented `- **Comments**: <id>, ...` line. Lines that xc does not recognise prevent saving to protect unrecognised content from being silently overwritten. For format mode, authoritative file, and atomic write definitions, see [CONTEXT.md](CONTEXT.md).
