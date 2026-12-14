# xcheck

Zero ceremony. Dual-format. Tasks in Git, for developers and coding agents.

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/roalcantara/xcheck/ci.yml)](https://github.com/roalcantara/xcheck/actions)

## About

`xc` keeps a project's tasks in its repository as plain files: `TODO.md` for people reading a pull request,
`TODO.yaml` for tools, or both kept in lossless sync. There is no server or account; Git is the history and the review.
Unlike a Markdown checklist it has structure an agent can query, and unlike a database-backed tracker every task stays
a readable line in a diff.

## Features

- **Three format modes**, all saved atomically: Markdown only, YAML only, or dual-write, where `TODO.yaml` is
  authoritative and `TODO.md` is regenerated from it. Switch any time with `xc cwi <yaml|md|both>`.
- **Lossless YAML**: unknown keys survive every round-trip; typed `meta`, annotations, projects, dependencies and wait
  dates live in `TODO.yaml`, described by [docs/schema/todo.schema.json](docs/schema/todo.schema.json).
- **One word grammar** for `add`, `update` and `next`: `+tag`, `@project`, `+EOW`, `%16`, `:ID`, `no:due`,
  `sort:due+`.
- **`next`**: the open tasks, in progress first, then by urgency, in a true-colour table; `--raw` for plain text.
- **For agents**: `--json` on `list`, `show` and `next` (pure JSON, empty stderr), and random four-character IDs
  (`zOaU`) that rarely collide across branches.

## Installation

From a Brewfile (Homebrew Bundle), or with cargo directly:

```ruby
cargo "xc", source: "https://github.com/roalcantara/xcheck?tag=vX.Y.Z"
```

```bash
cargo install --locked --git https://github.com/roalcantara/xcheck --tag vX.Y.Z xc
```

Release binaries and their notes (the changelog) are on the
[releases page](https://github.com/roalcantara/xcheck/releases). A build from source reports version `0.0.0`; the
release binaries report their own.

Each archive has a SHA-256 file and a signed proof that this repository's CI built it. CI builds and tries every
archive on each pull request, so no archive is published untried:

<!-- dprint-ignore -->

```bash
gh attestation verify xc-vX.Y.Z-<target>.tar.gz --repo roalcantara/xcheck
```

`<target>` is one of `aarch64-apple-darwin`, `x86_64-apple-darwin` or `x86_64-unknown-linux-musl`.

### Requirements

- Rust 1.91 or newer to build from source.
- For the coloured output: a 24-bit colour terminal with a dark theme ([DESIGN.md](DESIGN.md#overview)).

## Usage

```bash
xc init --md --project my-project
xc add "Ship the first release" -t setup -p high
xc list
```

### More Examples

IDs below are placeholders: use the ones your `add` prints. The lines run in order against an empty directory.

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

## Documentation

- [docs/cli.md](docs/cli.md): what each command does, prints and exits with, named dates and sorting included.
- [docs/usage.md](docs/usage.md): every flag and command, generated from [`xc.usage.kdl`](xc.usage.kdl).
- [DESIGN.md](DESIGN.md): how the output looks. [PRODUCT.md](PRODUCT.md): why xc exists and what it will not become.
- [CONTEXT.md](CONTEXT.md): vocabulary. [docs/adr/](docs/adr/): decisions and the alternatives they rejected.
- Coding agents working on xc start at [AGENTS.md](AGENTS.md).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and architecture.

### Development Setup

```bash
git clone https://github.com/roalcantara/xcheck && cd xcheck
mise run setup
```

### Running Tests

```bash
mise run gate        # tests, clippy, build, hk checks, cargo-deny, docs
mise run gate --fast # tests and clippy only
```

## Roadmap

Planned work is tracked with xc itself in [TODO.md](TODO.md) (`xc list`).

## Acknowledgments

Inspiration:

- [todo.txt](https://todotxt.org/) and [todo.txt-cli](https://github.com/todotxt/todo.txt-cli): words in the task line
- [Taskwarrior](https://taskwarrior.org/): field names, long forms, named dates, `sort:` suffixes, annotations and the
  `LATER` value
- [GitHub search syntax](https://docs.github.com/en/search-github/getting-started-with-searching-on-github/understanding-the-search-syntax):
  `-qualifier` exclusion, `no:` and `sort:`
- [GitLab quick actions](https://docs.gitlab.com/user/project/quick_actions/): bare removal clears all
- [dstask](https://github.com/naggie/dstask): `@project +tag` order

Built on:

- [usage](https://usage.jdx.dev/) and [usage-rs](https://crates.io/crates/usage-rs): CLI specification, shell
  completion and the generated reference
- [jiff](https://github.com/BurntSushi/jiff): dates and calendars
- [serde](https://serde.rs/) and [serde_yaml_ng](https://crates.io/crates/serde_yaml_ng): the task model and YAML
- [insta](https://insta.rs/): CLI snapshot testing
- [mise](https://mise.jdx.dev/) and [hk](https://hk.jdx.dev/): tool versions, project tasks, git hooks and quality
  gates

## License

xcheck is licensed under the MIT license. See the [`LICENSE`](LICENSE) file for more information.
