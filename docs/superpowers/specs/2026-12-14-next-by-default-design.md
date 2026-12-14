# Bare `xc` runs `next`, shipped as v0.1.0: design

Date: 2026-12-14 · Size: a small change · Status: approved 2026-12-14, mechanism amended with the plan · Task: `#vv6J`

## Intent

Typing `xc` should tell you what to do next. Today it runs `list`, which prints every task in file order, finished ones
included; in this repository the open work is below a long run of done tasks.

The change is also the first release made from this repository. The only tag is `v0.0.1`, there are no GitHub Releases,
and the `build` and `release` jobs have been skipped on every push to `main`, because no `feat`, `fix` or `perf` commit
has landed since the tag. A small `feat` on its own proves the whole path.

## Goals

- `xc` with no subcommand behaves exactly as `xc next` with no arguments, on a terminal and when piped.
- `next`'s filters and flags work without naming it: `xc @web`, `xc +cli`, `xc -l`, `xc --json`.
- A mistyped command is still an error, never an empty search.
- Merging the pull request releases v0.1.0 with no manual step.
- The backlog's version tags match how versions are really made.

## Non-goals

- Searching by plain text without a command (`xc login`): that space stays free for `#8NUT`, whose notes propose
  commands that start with an ID (`xc vv6J annotate`).
- Any change to what `xc list` or `xc next` print.
- A setting for the default command.
- Changing the release pipeline, unless the release shows it is broken.

## Anti-goals

- Other product changes in the same pull request: a pipeline failure must not hold them up or blur the cause.

## Approaches

For the versions:

1. **One pull request per version, numbering only the next three.** Chosen by the owner. The numbers hold only if the
   pull requests merge in order.
2. **No numbers before v1.0** (`now`, `next`, `later`). Never stale, but cannot say what v0.2 contains.
3. **A bigger v0.1.0** with `#wp0Y` and `#zlqe`. More useful, but later, and a pipeline failure holds up more work.

For the change:

1. **`next` is the default, with its filters and flags; plain words stay errors.** Chosen by the owner.
2. **Only bare `xc` runs `next`; filters stay errors.** The smallest change, but `xc +cli` keeps failing.
3. **As 2, with a clearer message.** Needs much the same code to recognise a filter, only to ask for `next` to be typed.

How to build the first one changed after two throwaway builds:

- **usage-rs's `default_subcommand`**, first proposed, was ruled out. Alone, it turns `xc dnoe vv6J` into
  `No tasks found.`, so a person or an agent could believe the task was done. With a guard, `xc -+cli` still fails, the
  parser's "similar subcommand" tips disappear, and `xc <Tab>` offers every tag and date next to the commands.
- **Inserting `next` into the arguments before parsing**, only when they start with one of its filters or flags. Taken:
  anything else reaches the parser untouched, so typos, tips, exit codes and completion stay as they are.

## The change

- Bare `xc`: `default_command()` in `crates/xc/src/commands.rs` returns `Next` with no words, no sort and every flag
  off. It goes through the existing `next` branch, so terminal detection, `NO_COLOR` and `CLICOLOR_FORCE` apply
  unchanged.
- Filters and flags: a new module, `crates/xc/src/implicit.rs`, inserts `next` when the first argument after
  `-f`/`--file` and `next`'s own flags is a filter (`@web`, `-@web`, `+cli`, `-+cli`, `due:eom`, `no:due`, any
  `key:value`), or when there are only such flags. Later words may be plain text (`xc @web login`).
- Found in review: a command name right after the filters (`xc +cli done vv6J`), or as a `key:value` key
  (`xc done:vv6J`), is a mistake, not a search, so it stays an error. Decisions:
  [ADR 0007](../../adr/0007-next-by-default.md).
- Everything else is left to the parser. `xc nxt` keeps today's error, with its tips, and exit 2. An earlier draft added
  a line to that error and exited 1: the line meant intercepting the parser's errors, which broke shell completion, and
  `docs/cli.md` promises exit 2 for argument errors.
- `:ID` and `%N` words are not filters in `next`, so they stay errors without it; `#8NUT` may use them.
- `xc --help` describes `next` as the default command. `xc.usage.kdl` and `docs/usage.md` are regenerated.
- Shell completion does not change: filters complete after `xc next`, not after bare `xc`.
- `docs/cli.md`: "also bare `xc`" moves from `list` to `next`, with the filter rule.
- Commits: `feat(cli): Run next when no command is given` and `feat(cli): Accept next's filters without naming it`.
  They are not marked as breaking: nothing has been released, so no
  release user depends on the old default. Either way the version would be v0.1.0.

Piped, bare `xc` now prints `next`'s tab-separated lines (open tasks only) instead of `list`'s table. Scripts that want
every task call `xc list`.

## The backlog

Version tags change through `xc update`, in the same pull request. Finished tasks keep their tags as history.

| Tag      | Open tasks                                                                                            |
| -------- | ----------------------------------------------------------------------------------------------------- |
| `v0.1.0` | `#vv6J` (done in this pull request); `#SXJ8`, reworded to pin v0.1.0, for the owner after the release |
| `v0.1.1` | Fixes only: `#wp0Y`, `#izpo`, `#esxq`, `#2pKq`                                                        |
| `v0.2`   | Command line: `#zlqe`, `#zmch`, `#YWKq`, `#lTfk`, `#OJnq`, `#uh7F`                                    |
| `v1.0`   | Unchanged: `#tgxh`, `#xctA`, `#AkHy`, `#EnjS`, `#MRTo`                                                |
| none     | Everything else; `#8NUT`, `#Q8Vq`, `#GDS5`, `#z5Js`, `#eYxQ` and `#Dime` lose `v0.2`                  |

v0.1.1 stays a patch only if every commit in it is a `fix` or `perf`, or a type that releases nothing. Designs carry no
version because `docs` commits release nothing.

## Proving the release

Before the merge, on the branch:

- `mise run gate` and the pull request's CI are green.
- Both macOS targets build and package locally with `XC_VERSION=0.1.0`, using the `build` job's commands. The Linux
  target is first built by the `build` job itself; the Linux gate already does a release build for the same platform.

The owner merges with a merge commit or a rebase (squashing is off). Then, read-only checks:

1. `plan` reports `0.1.0`; `build` (three targets) and `release` succeed.
2. Tag `v0.1.0` and a published, non-draft GitHub Release exist; its notes list the feature under Features.
3. The release has six files: three archives and their `.sha256`.
4. The downloaded macOS arm64 archive passes its checksum, `xc --version` reports `0.1.0`, and bare `xc` runs `next`.

### If it fails

| Where it stops                              | State                                  | Recovery                                                                                                          |
| ------------------------------------------- | -------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| Before the tag (`plan`, `build`, tag push)  | Nothing published                      | Rerun the failed jobs; for a real defect, merge a fix: the `feat` is still unreleased, so any push retries v0.1.0 |
| After the tag, before the release publishes | Tag exists, release missing or a draft | The owner deletes the draft and the tag, then reruns the failed jobs; a rerun alone sees v0.1.0 as released       |

Agents diagnose and propose; only the owner deletes a tag or merges.

## Left to the builder

- The tests' exact shape and where it sits among the existing integration tests.
- The wording of the `docs/cli.md` headings.
- If the first release shows a gap in ADR 0001, such as the recovery above, adding it there in a follow-up.
