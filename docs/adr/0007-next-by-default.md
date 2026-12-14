# 0007. `next` is the default command

- Status: accepted
- Date: 2026-12-14

## Context

Bare `xc` ran `list`, which prints every task in file order, finished ones included. Typing `xc` should tell you what to
do next. Once `next` is the default, its filters and flags should work without naming it too, but a mistyped command
must not turn into a search: `xc dnoe GWY9` answering `No tasks found.` with exit 0 would let a person or an agent
believe the task was done.

## Decision

- Bare `xc` runs `next`.
- xc inserts `next` into the arguments before parsing when they start with one of its filters (`@web`, `+cli`,
  `due:eom`) or flags (`-l`, `--json`). `crates/xc/src/implicit.rs` reads the flags from the CLI declaration, so a flag
  added to `next` needs no change there.
- A plain word in first place is a command. So is a command name right after the filters (`xc +cli done GWY9`) or used
  as a filter's key (`xc done:GWY9`). Every such line reaches the parser untouched and keeps its error, its tips and
  exit 2.
- `:ID` and `%N` words do not imply `next`: it does not filter by them, and `#8NUT` may give `xc <ID> …` a meaning.
- There is no setting for the default command.

## Alternatives considered

- **usage-rs's `default_subcommand`.** Rejected: alone, it turns every typo into a search. With a check on top,
  `xc -+cli` still fails, the "similar subcommand" tips disappear, and `xc <Tab>` offers every tag and date next to the
  commands.
- **Only bare `xc` runs `next`.** Rejected: `xc +cli` would stay an error for no gain in safety.
- **Adding "to search tasks, use `xc next …`" to the parser's error.** Rejected: it means intercepting the parser's
  errors, which also carry shell completion's requests.

## Consequences

- Piped, bare `xc` prints `next`'s tab-separated lines, open tasks only. A script that wants every task calls `xc list`.
- Searching for a command's name after a filter needs the command: `xc next +cli done`.
- Adding a subcommand takes its name away from such searches, and from `meta` filters keyed by it, unless `next` is typed.
- Shell completion offers filters after `xc next`, not after bare `xc`.
