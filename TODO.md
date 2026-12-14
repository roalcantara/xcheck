<!-- todo-project: xc -->

# Tasks

- [x] 4eof **-** Port hk hooks and tool configs
  - **Priority**: medium
  - **Tags**: setup

- [x] zuT2 **-** Pin CLI output with snapshot tests
  - **Priority**: medium
  - **Tags**: setup

- [x] 4mRA **-** Write DESIGN.md output contract
  - **Priority**: medium
  - **Tags**: setup

- [x] NmVi **-** Adopt toma lint table and refactor CLI output
  - **Priority**: medium
  - **Tags**: setup

- [x] V0PI **-** Write AGENTS, CLAUDE, CONTEXT and PRODUCT docs
  - **Priority**: medium
  - **Tags**: setup

- [x] F545 **-** Move CI onto mise and hk
  - **Priority**: medium
  - **Tags**: setup

- [x] AmZm **-** Respect NO_COLOR and non-TTY output (no ANSI when piped)
  - **Priority**: high
  - **Tags**: bug, output, stable, v0.1.1
  - **Position**: "crates/xc/src/output.rs"

- [x] DcPc **-** Reject unknown priorities instead of silently clearing them (add -p urgent, update -p none)
  - **Priority**: medium
  - **Tags**: bug, cli, stable, v0.1.1
  - **Position**: "crates/xc/src/commands.rs"

- [x] 1557 **-** Show comments, due date and blocked reason in xc show
  - **Priority**: medium
  - **Tags**: bug, output, stable, v0.1.1
  - **Position**: "crates/xc/src/commands/show.rs"

- [x] 8RVU **-** Make error message capitalisation consistent (No TODO file found vs task not found)
  - **Priority**: low
  - **Tags**: bug, output, stable, v0.1.1

- [x] DjKn **-** Align coloured status and priority columns in xc list
  - **Priority**: low
  - **Tags**: bug, output, stable, v0.1.1
  - **Position**: "crates/xc/src/commands/list.rs"

- [x] 2hI8 **-** Create the public GitHub repo, add origin, push, open the PR
  - **Priority**: high
  - **Tags**: v0.1.0, repo

- [x] 7Wi3 **-** Configure repo security settings, merge methods and the main ruleset
  - **Priority**: high
  - **Tags**: v0.1.0, repo, security

- [x] gMYx **-** Add semantic-release with the v0.0.x rehearsal rules and the v0.0.0 seed tag
  - **Priority**: high
  - **Tags**: v0.1.0, release

- [x] BWYZ **-** Fold release.yml and audit.yml into ci.yml (audit, plan, build, release jobs)
  - **Priority**: high
  - **Tags**: v0.1.0, ci, release

- [x] vIoq **-** Single-source the version and redact it in snapshots
  - **Priority**: high
  - **Tags**: v0.1.0, release

- [x] HUoE **-** Add SECURITY.md and Dependabot
  - **Priority**: medium
  - **Tags**: v0.1.0, security

- [x] a9kP **-** Resolve the RUSTSEC-2024-0449 ignore in deny.toml
  - **Priority**: medium
  - **Tags**: v0.1.0, security

- [x] eJCQ **-** Set rust-version to the tested toolchain (or test the MSRV)
  - **Priority**: low
  - **Tags**: v0.1.0, build

- [x] PjLo **-** Write the releases ADR and the README Install section
  - **Priority**: medium
  - **Tags**: v0.1.0, docs

- [x] dSjs **-** Verify a v0.0.x release: tag, CHANGELOG.md, version bump and the three assets agree
  - **Priority**: high
  - **Tags**: v0.1.0, release

- [x] Mqa7 **-** Rehearse installs from a v0.0.x tag: cargo install --git --tag and brew bundle with a temporary pin
  - **Priority**: high
  - **Tags**: v0.1.0, release

- [x] apDG **-** Cut v0.1.0: switch to the v0.1.0 release rules with a feat commit
  - **Priority**: high
  - **Tags**: v0.1.0, release

- [ ] SXJ8 **-** Pin the dots Brewfile to v0.1.0, run brew bundle, adopt xc's completion, drop todo-cli (owner)
  - **Priority**: high
  - **Tags**: dots, v0.1.0

- [x] OvZw **-** Audit every command against README and DESIGN.md
  - **Priority**: high
  - **Tags**: stable, audit

- [x] 5BI3 **-** README advertises --meta key=val, which does not exist
  - **Priority**: medium
  - **Tags**: stable, docs, v0.1.1

- [x] Yiq8 **-** xc usage prints a stub instead of the real usage spec
  - **Priority**: medium
  - **Tags**: stable, cli, v0.1.1

- [ ] 8NUT **-** Design the CLI evolution
  - **Priority**: medium
  - **Tags**: design
  - **Comments**: 1b4t, 5u9P

- [ ] Q8Vq **-** Design the xc-core library API
  - **Priority**: medium
  - **Tags**: design

- [ ] GDS5 **-** Design a TUI
  - **Priority**: low
  - **Tags**: design

- [ ] tgxh **-** Freeze and document the --json schema, exit codes and file formats
  - **Priority**: high
  - **Tags**: v1.0, contract

- [ ] xctA **-** Remove the pre-1.0 breaking-to-minor release rule
  - **Priority**: high
  - **Tags**: v1.0, release

- [ ] AkHy **-** Publish xc-core and xc to crates.io
  - **Priority**: medium
  - **Tags**: v1.0, distribution

- [ ] EnjS **-** Ship prebuilt binaries through a Homebrew tap
  - **Priority**: low
  - **Tags**: v1.0, distribution

- [ ] MRTo **-** Replace serde_yaml_ng (unmaintained unsafe-libyaml, RUSTSEC-2024-0449) with a safe YAML backend, keeping round-trips lossless
  - **Priority**: high
  - **Tags**: v1.0, security, deps
  - **Position**: "crates/xc-core/src/format/yaml.rs"

- [x] vBbs **-** Generate shell completion from the CLI declaration (replaces todo-cli's zsh script)
  - **Priority**: high
  - **Tags**: v0.1.1, stable, cli

- [x] pbSp **-** TODO.yaml writer drops null and empty keys (no position: null flood)
  - **Priority**: high
  - **Tags**: v0.1.1, stable, format

- [x] 7X7b **-** Switching format (cwi) or init --force deletes the file xc stops writing; load follows the config
  - **Priority**: high
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] 9gc8 **-** Reject multi-line text (descriptions, comments, reasons) instead of corrupting TODO.md
  - **Priority**: high
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] ijwH **-** Keep comment-task links in TODO.md
  - **Priority**: high
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] K3CU **-** Refuse to save a TODO.md with content xc does not recognise
  - **Priority**: high
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] yBp7 **-** Reject meta keys containing a colon
  - **Priority**: medium
  - **Tags**: v0.1.1, stable, cli, data-loss

- [x] 1k6Q **-** Keep project names with spaces in TODO.md
  - **Priority**: medium
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] 13FF **-** Refuse to load a file with duplicate task IDs
  - **Priority**: medium
  - **Tags**: v0.1.1, stable, format, data-loss

- [x] atU7 **-** list -s in-progress (and its aliases) returns nothing
  - **Priority**: high
  - **Tags**: v0.1.1, stable, cli

- [x] 6OvK **-** Read and write the same config file (.xc/config vs .todo/config)
  - **Priority**: medium
  - **Tags**: v0.1.1, stable, format

- [x] kBY0 **-** init rejects conflicting format flags (--yaml --md)
  - **Priority**: low
  - **Tags**: v0.1.1, stable, cli

- [x] PxoT **-** Accept in_progress consistently in status --set and list -s
  - **Priority**: low
  - **Tags**: v0.1.1, stable, cli

- [x] foNb **-** Fix docs drift: --json claim, exit 2 on argument errors, help text, Rust floor
  - **Priority**: medium
  - **Tags**: v0.1.1, stable, docs

- [x] ctfm **-** Set an honest rust-version and test it in CI
  - **Priority**: medium
  - **Tags**: v0.1.1, build, ci

- [x] 9w3r **-** Run the audit job on pull requests
  - **Priority**: medium
  - **Tags**: v0.1.1, ci

- [x] kx1F **-** Redact the version in snapshots by pattern, not substring
  - **Priority**: low
  - **Tags**: v0.1.1, test

- [ ] YWKq **-** Stamp created on add (todo-cli parity)
  - **Priority**: medium
  - **Tags**: v0.2, cli

- [ ] zmch **-** Accept -t/--tags and --tag on add, update and list
  - **Priority**: medium
  - **Tags**: v0.2, cli

- [ ] lTfk **-** update --due/--position with an empty value clears it; reject empty descriptions
  - **Priority**: low
  - **Tags**: v0.2, cli

- [ ] z5Js **-** Tags containing commas survive the Markdown round-trip
  - **Priority**: low
  - **Tags**: format

- [ ] eYxQ **-** Keep YAML comments and formatting on round-trip
  - **Priority**: low
  - **Tags**: format

- [ ] OJnq **-** tags counts a duplicate tag once; meta unset reports an absent key
  - **Priority**: low
  - **Tags**: v0.2, cli

- [ ] esxq **-** Reject meta keys TODO.md reads back as a task line or field ([ ] x, **Tags**)
  - **Priority**: low
  - **Tags**: stable, core, bug, v0.1.1

- [ ] 2pKq **-** delete removes comments listed on the task, not only those linked by task_id (v0.1.0 TODO.md)
  - **Priority**: low
  - **Tags**: stable, core, bug, v0.1.1

- [ ] izpo **-** Validate --due like the due: word so TODO.yaml always fits the schema
  - **Priority**: medium
  - **Tags**: bug, cli, v0.1.1

- [ ] Dw8F **-** Add a colour setting: a user-selectable output palette
  - **Priority**: low
  - **Tags**: cli, design

- [ ] ekon **-** Add +ACTIVE and +BLOCKED virtual tags to next
  - **Priority**: low
  - **Tags**: cli

- [ ] nNfY **-** init writes the yaml-language-server schema comment into TODO.yaml
  - **Priority**: low
  - **Tags**: cli

- [ ] MGqJ **-** Move .xc/config to ~/.local/state/ so the repository holds no tool state
  - **Priority**: medium
  - **Tags**: cli

- [x] vv6J **-** Execute next as default instead of list
  - **Priority**: high
  - **Tags**: cli, v0.1.0

- [ ] zlqe **-** Allow setting/filtering priority using virtual tags: +H +M +L
  - **Priority**: high
  - **Tags**: v0.2, cli

- [ ] uh7F **-** Prettify success message
  - **Priority**: low
  - **Tags**: v0.2, cli, design

- [ ] wp0Y **-** Review and normalize notations in all outputs. I.E.: ':wp0Y' instead of '#wp0Y'
  - **Priority**: high
  - **Tags**: v0.1.1, cli, bug

- [ ] Dime **-** Evaluate rendering descriptions as markdown
  - **Priority**: low
  - **Tags**: cli, design

- [ ] p2FU **-** Evaluate shades per tags
  - **Priority**: low
  - **Tags**: cli, design

- [ ] ELEt **-** Evaluate using globably tools from the env when available (Brewfile) instead of duplicating tools installation on mise.toml
  - **Priority**: low
  - **Tags**: deps, mise

- [ ] KkIi **-** Add a Markdown link check to hk
  - **Priority**: medium
  - **Tags**: process

- [ ] FV6x **-** Check doctrine map and catalogue agree in hk
  - **Priority**: medium
  - **Tags**: process

- [ ] fbi5 **-** Clean up the Foundation review's deferred minors
  - **Priority**: medium
  - **Tags**: process

- [x] RWKk **-** Port jiff to 1.0 (Dependabot #2; majors are no longer proposed)
  - **Priority**: low
  - **Tags**: deps

- [ ] wYlS **-** Reject unknown flags in next instead of searching for them (xc next --jsno finds nothing, exit 0)
  - **Priority**: medium
  - **Tags**: bug, cli, v0.1.1

- [ ] 2e0f **-** Show next's help for xc +tag --help and xc -l --help instead of an error
  - **Priority**: low
  - **Tags**: cli

- [ ] zYuR **-** Ship a Linux ARM64 release archive
  - **Priority**: low
  - **Tags**: ci, distribution

# Actors

# Comments

- 1b4t **-** Seed from 2026-11-28 brainstorm: schema from the operator's TODO.yaml with TaskWarrior names (annotations entry/description, start, end, modified, entry vs created); in-progress vs active; status-change history; ID-first commands (xc <ID> annotate); freeze Markdown; one-off migration script, not a migrate command; not full TaskWarrior parity
- 5u9P **-** Pending from the file-flag/annotate review (2026-11-28): -f new/TODO.md init writes TODO.yaml (named file only picks the directory, init defaults to yaml); -a "" writes an empty annotation; XC_FILE errors still name --file; add -a refused in Markdown-only names a never-saved ID; xc nx | head prints error: Broken pipe
