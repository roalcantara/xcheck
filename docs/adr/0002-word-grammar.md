# 0002. Words for add, update and next

- Status: accepted
- Date: 2026-11-28

## Context

Capturing and editing a task took too many flags. Setting a tag, a project, a due date, an urgency and a dependency
meant five flags in a fixed order, and editing one meant remembering which flag replaced and which appended. Typing a
task the way it is spoken — `xc add Fix login +bug @web.auth +EOW %16` — was not possible.

`xc next` (`nx`) already read some of those words as filters: `@project`, `+tag`, `+TODAY`, `key:value`. Users learnt
that vocabulary there and then met a different one in `add` and `update`.

8NUT will evolve the whole CLI later. The grammar decided here is meant to be what it builds on, so it belongs in
`xc-core`, shared by every command that reads a word, rather than in one command's parser.

Prior art weighed: Taskwarrior (whose field names the schema already uses, so its long forms are adopted as is),
GitHub search (`-` before a whole qualifier excludes it; `no:` for missing fields; sort as a word), GitLab quick
actions (a bare removal clears all), and todo.txt and dstask (sigil order).

## Decision

- One grammar in `xc-core` is shared by `next`, `add`, `update` and shell completion: a word means the same thing
  everywhere.
- Words are short sigils — `+tag`, `@project`, `+NAMED_DATE`, `%urgency`, `:ID` — plus Taskwarrior's long forms:
  `project:`, `due:`, `wait:`, `depends:`, `priority:`, `urgency:`.
- `-` before a whole sigil removes or excludes: `-+tag`, `-@project`, `-:ID`. A bare removal — `-+`, `-@`, `-:` —
  clears the field. `field:` with an empty value also clears.
- Each word is its own shell argument. An argument containing whitespace is literal text and is never read as sugar, so
  existing callers, agents included, keep today's behaviour.
- On `add`, unknown words are description text. On `update`, a near miss (a word that starts like sugar but misses its
  pattern), a `key:value` with an unknown key, `no:` and `sort:` are errors, so a typo never renames a task. The
  messages are `'<word>' is not a valid word; quote it with -d to set the description` and
  `'<word>' only works in next`.
- In `next`, a typo can only narrow the list, never widen it: a word that matches nothing gives `No tasks found.`.
- `nx` keeps its old lenient meaning for loose words: when the strict pattern does not match, `+x` and `@x` still match
  any text after the sign, so the grammar changes no filter that worked before.
- Weeks are ISO: they start on Monday. Named dates are uppercase after `+` and lowercase after `due:` / `wait:`.
- `LATER` and `SOMEDAY` both resolve to `9999-12-30`, Taskwarrior's value.
- `update` also takes `-s`/`--status` and `-a`/`--annotate`; a leftover word replaces the description, and no leftover
  word leaves it unchanged.
- Setting the same field twice — two words, or a flag and a word — is an error before any write.

Not part of the grammar: natural-language dates (`in 2 days`, `next friday`), relative durations (`due:3d`), times on
named dates, recurrence, Jira-style commit-message commands (`PROJ-1 #done`), and assigning actors.

Words never eat description text: `C++`, `+1`, `:)`, `ratio 3:1`, URLs and `e-mail` stay in the description.

## Alternatives considered

- **`&ID`, `=N`, `!N` for dependencies and urgency.** Rejected: `&` is the shell's background operator, `=` triggers
  zsh path expansion, and `!` is history expansion even inside double quotes.
- **`;16`, `[16`, `]16`, `{16`, `|16`, `?16`, `.16` for urgency.** Rejected: each is a shell or glob character, or
  reads as something else (`.` starts a decimal). The full list of rejected signs, tested in zsh: `&` `=` `!` `;` `|`
  `[` `?` `^` `*` `~` `#` `.`.
- **`#tag`.** Rejected: `#` starts a comment in bash, and in zsh with `interactive_comments`; IDs also print as `#aaaa`.
- **`%` for a milestone, as in GitLab.** Set aside: urgency is set more often than a milestone, so `%N` is urgency.
- **One quoted string holding all the words.** Rejected: it loses the shell completion that already worked, and makes
  every word depend on the user's quoting.
- **todo.txt's `+project @context`.** Rejected: it is the reverse of what `nx` had already shipped, and of dstask and
  Taskwarrior.
- **Taskwarrior's `-tag` removal.** Rejected: usage-rs reads `-letter` as a short flag (`-tag` became `--tag ag`).
  Removal is `-` followed by the whole sigil instead.
- **A separate parser for `add` and `update`.** Rejected: two grammars drift, a date would filter one way and set
  another, and completion would split.
- **Rewriting the words into existing flags before parsing.** Rejected: project, depends, wait, urgency and removals
  have no flag to map to.

## Consequences

- [docs/cli.md](../cli.md) is the reference: its `add`, `update` and `next` sections hold the tables and the exact
  wording, and they must change with any new word. This ADR records why, not what.
- The sigils and long forms are reserved for 8NUT to keep or replace deliberately; a later session should not invent a
  second spelling beside them.
- Dependency cycles are not checked, as Taskwarrior does not check them either.
