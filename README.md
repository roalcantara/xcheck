# xcheck

> **Zero ceremony. Dual-format. Git-native task management for developers and AI coding agents.**

`xc` is a dual-format project task engine maintaining bidirectional, lossless synchronicity between human-readable Markdown
(`TODO.md`) and structured YAML (`TODO.yaml`).

## Install

From a Brewfile (Homebrew Bundle), or with cargo directly:

```ruby
cargo "xc", source: "https://github.com/roalcantara/xcheck?tag=vX.Y.Z"
```

```bash
cargo install --locked --git https://github.com/roalcantara/xcheck --tag vX.Y.Z xc
```

Releases, their binaries and their notes (the changelog) are on the
[releases page](https://github.com/roalcantara/xcheck/releases). From a checkout: `cargo install --locked --path crates/xc`.
A build from source reports version `0.0.0`; the release binaries report their own.

## Quick start

```bash
xc init --md --project my-project
xc add "Ship the first release" -t setup -p high
xc list
```

## Quick reference

IDs in the examples are placeholders: use the ones your `add` prints. The lines run in order against an empty
directory.

```bash
xc init --yaml --project my-project              # start a task list (--md, --both)
xc add "Ship the first release" +setup @web.app  # a plain task with a tag and a project
xc add Fix login +bug @web.auth +EOW %16         # tag, project, due (end of week), urgency
xc add Write docs :Ab12 -p high -a "From review" # dependency, priority flag, annotation
xc update Cd34 +ux -+bug -@ due:                 # retag, clear project, clear due
xc update Ef56 -:Ab12 -s blocked -a "Waiting"    # remove dependency, status, annotation
xc nx @web -+someday no:due sort:due+            # project, exclusion, missing field, sort
xc start Ab12                                    # mark in progress
xc done Ef56 -a "Shipped"                        # mark done, with a note
xc show Cd34 --json                              # one task as JSON
xc list --json                                   # every task as JSON
xc meta Ab12 set effort 3                        # typed key-value
xc cwi both                                      # switch format mode (yaml, md, both)
```

| Short form  | Long form                             | Remove or clear                          |
| ----------- | ------------------------------------- | ---------------------------------------- |
| `+tag`      | —                                     | `-+tag` removes one tag; `-+` clears all |
| `@proj.sub` | `project:proj.sub`                    | `-@` or `project:` clears it             |
| `+NAME`     | `due:<name>` / `due:YYYY-MM-DD`       | `due:` clears it                         |
| —           | `wait:<name>` / `wait:YYYY-MM-DD`     | `wait:` clears it                        |
| `%N`        | `urgency:N`                           | `urgency:` clears it                     |
| `:ID`       | `depends:ID` (or comma list)          | `-:ID` removes one; `-:` clears all      |
| —           | `priority:H\|M\|L\|high\|medium\|low` | `priority:` clears it                    |

Named dates, sorting and the error messages are specified in [DESIGN.md](DESIGN.md#next-also-nx); the YAML shape is
described by [docs/schema/todo.schema.json](docs/schema/todo.schema.json).

## Formats

`xc` supports three format modes, all saved with atomic writes:

- **Markdown only (`TODO.md`)**: human-readable checklist that diffs cleanly in pull requests.
- **YAML only (`TODO.yaml`)**: structured store supporting typed `meta`, annotations, and extra fields (`project`,
  `depends`, `wait`, plus any unknown keys, which round-trip unchanged). Described by
  [docs/schema/todo.schema.json](docs/schema/todo.schema.json).
- **Dual-write (`both`)**: keeps `TODO.yaml` and `TODO.md` in sync. `TODO.yaml` is the authoritative file and `TODO.md`
  is regenerated from it.

Switch format mode at any time with `xc cwi <yaml|md|both>`. Switching deletes the file no longer written so one
source of truth remains, and switching to `md` refuses if the document holds fields Markdown cannot represent. See
[DESIGN.md](DESIGN.md#files) for the full file contract.

## For agents

- **`--json` output**: `list`, `show` and `next` emit pure JSON on stdout with an empty stderr.
- **Stable IDs**: tasks get random 4-character base62 IDs (`zOaU`) so tasks added on parallel Git branches rarely
  collide.
- **Lossless extra fields**: unknown YAML keys survive every round-trip.
- **Repository instructions**: coding agents working on `xc` start at [AGENTS.md](AGENTS.md), with
  [CONTEXT.md](CONTEXT.md) for vocabulary and [DESIGN.md](DESIGN.md) for the CLI output contract.

## Acknowledgements

### Inspiration

- [todo.txt](https://todotxt.org/) and [todo.txt-cli](https://github.com/todotxt/todo.txt-cli) — words in the task line
- [Taskwarrior](https://taskwarrior.org/) — field names, long forms, named dates, `sort:` suffixes, annotations and the
  `LATER` value
- [GitHub search syntax](https://docs.github.com/en/search-github/getting-started-with-searching-on-github/understanding-the-search-syntax) — `-qualifier` exclusion, `no:` and `sort:`
- [GitLab quick actions](https://docs.gitlab.com/user/project/quick_actions/) — bare removal clears all
- [dstask](https://github.com/naggie/dstask) — `@project +tag` order

### Built on

- [usage](https://usage.jdx.dev/) and [usage-rs](https://crates.io/crates/usage-rs) — CLI specification and shell
  completion
- [jiff](https://github.com/BurntSushi/jiff) — dates and calendars
- [serde](https://serde.rs/) and [serde_yaml_ng](https://crates.io/crates/serde_yaml_ng) — task model serialisation and
  YAML format
- [insta](https://insta.rs/) — CLI snapshot testing
- [mise](https://mise.jdx.dev/) — tool versions and project tasks
- [hk](https://hk.jdx.dev/) — git hooks and quality gates

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, architecture and how to make a change.

## License

[MIT](LICENSE).
