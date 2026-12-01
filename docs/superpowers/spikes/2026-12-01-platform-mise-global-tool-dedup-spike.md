---
title: "Stop mise reinstalling tools Homebrew already provides, without breaking CI"
category: "Platform & Infrastructure"
status: "🟢 Complete: rejected"
priority: "Medium"
timebox: "1 day"
created: 2026-12-01
updated: 2026-12-01
owner: "repository owner"
tags: ["technical-spike", "platform", "research", "mise", "homebrew", "ci"]
---

# Stop mise reinstalling tools Homebrew already provides, without breaking CI

## Summary

**Spike objective:** Find the mise mechanism that lets a developer machine use tools a global package manager
(Homebrew) already installs, instead of installing a second, differently versioned copy, while CI and the release job
keep installing the exact versions pinned in `mise.toml` and `mise.lock`.

**Why this matters:** Today a tool such as `hk` exists twice on the owner's Mac (Homebrew 2.15.0 and mise 2.13.0). Two
managers own one tool, disk is spent twice, and which copy runs depends on `PATH` order.

**Timebox:** 1 day.

**Decision deadline:** Before the dotfiles Brewfile task (`SXJ8` in `TODO.md`) is done, since it changes which tools
Homebrew owns.

## Research question(s)

**Primary question:** How can mise skip tools that are already installed globally on one machine, while CI still installs
the pinned versions?

**Secondary questions:**

- Does mise's `system` version still work, and is it supported?
- Does skipping a tool locally break `MISE_LOCKED=true`, `mise.lock`, or `mise lock` (pruning entries CI needs)?
- Where should the override live: per machine (`mise.local.toml`), in a committed config environment (profile), or in
  the global mise config?
- What does the developer give up (version parity with CI)?

## Investigation plan

### Research tasks

- [x] Load the `mise-expert` skill (snapshot 2026.10.11) and check it against the installed binary (2026.12.0).
- [x] Read the mise docs: settings, configuration precedence, config environments, version requests.
- [x] Inventory the overlap between `mise.toml` and Homebrew on the owner's machine.
- [x] Prototype `tool = "system"`, `disable_tools` in `mise.local.toml`, and `disable_tools` in a config environment, on
      a scratch copy of `mise.toml` and `mise.lock`.
- [x] Record findings and a recommendation.

### Success criteria

**This spike is complete when:**

- [x] A mechanism is shown to stop the duplicate install locally.
- [x] The same mechanism is shown to leave CI's view and `mise.lock` unchanged.
- [x] A clear recommendation is recorded.
- [x] The owner picks an option (see Decision).

## Technical context

**Related components:** `mise.toml` `[tools]` (31 tools), `mise.lock` (`lockfile_platforms = ["linux-x64",
"macos-arm64"]`), `.github/workflows/ci.yml` (`MISE_LOCKED: "true"`, `MISE_DISABLE_TOOLS` for the graph tools),
`.github/actions/setup`, the `setup`, `gate`, `audit` and `release` mise tasks, `hk install --mise` git hooks,
`.gitignore`.

**Dependencies:** `SXJ8` (pin the dotfiles Brewfile, adopt xc's completion).

**Constraints:**

- CI must keep installing pinned, checksummed versions with `--locked`; a check exists in one place only (mise tasks).
- `mise.lock` must keep entries for every tool on both platforms, whatever a developer disables locally.
- Nothing machine-specific may be committed.
- Which tools a machine takes from Homebrew is this repository's concern, not the dotfiles' or the global mise config's
  (owner's decision, 2026-12-01).

## Research findings

### Investigation results

**1. The overlap (owner's Mac, 2026-12-01).** 16 of the 31 `mise.toml` tools are also Homebrew formulae
(`jactionlint` is a different tool from Homebrew's `actionlint`, so it is not a duplicate):

| Same version (7)                                                  | Different version (9): Homebrew / mise pin                                                                                                                                                         |
| ----------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| gitleaks 8.30.1, ls-lint, pinact, shellcheck, shfmt, taplo, tombi | dprint 0.66.0 / 0.65.0, hk 2.15.0 / 2.13.0, usage 7.5.0 / 7.4.1, uv 0.13.10 / 0.13.9, pkl 0.33.1 / 0.33.0, zizmor 1.33.1 / 1.32.0, node 26.14.0 / 26.13.1, bun 1.4.5 / 1.4.4, fnox 1.51.0 / 1.48.0 |

The global mise config pins no tools, so the duplication is Homebrew vs project mise only. Same-version installs across
mise projects are already shared: mise keeps one install directory per tool version.

**2. `tool = "system"` is deprecated.** The docs still describe it ("No mise installation… the copy already on `PATH`
runs"), but mise 2026.12.0 warns `deprecated [system_tool_version]: @system is deprecated, use MISE_DISABLE_TOOLS
instead`, and `mise which hk` then fails with "No executable found for configured tool". Not an option.

**3. `disable_tools` is the supported mechanism.** Setting: `disable_tools`, env `MISE_DISABLE_TOOLS`, "Tools mise
ignores even when a config file lists them". CI already uses it to skip the graph tools. Shims fall through to `PATH`
by default (`not_found_system_fallback = true`: "Let a shim run a same-named executable from elsewhere on `PATH` when
mise cannot resolve the tool").

**4. Config environments (profiles).** "A config environment loads extra config files, such as
`mise.production.toml`, on top of `mise.toml`", selected with `-E` or `MISE_ENV`. Precedence in one directory, highest
first: `mise.<env>.local.toml`, `mise.local.toml`, `mise.<env>.toml`, `mise.toml`. A selection persists in
`.miserc.toml` (committed default), `.miserc.local.toml` (personal, uncommitted) or `~/.config/mise/miserc.local.toml`
(one machine); `MISE_ENV` ranks above `.miserc.toml`. There is no built-in CI detection: nothing selects an environment
in CI unless told to.

**5. Platform environments are a trap here.** With `auto_env` (off today, **on by default from mise 2027.6.0**), mise
treats `{os_family}`, `{os}` and `{os}-{arch}` as active environments. A `mise.macos.toml` would therefore also load on
CI's `macos-latest` runner, which has no Homebrew `hk`. The profile must not be named after a platform (`macos`,
`unix`, `darwin`, `macos-arm64`).

### Prototype/testing notes

On a scratch copy of `mise.toml`, `mise.lock`, `rust-toolchain.toml` and `.mise/locks` (mise 2026.12.0, macos-arm64),
disabling `hk`, `shellcheck` and `node`:

| Step                                                   | `hk = "system"` in `mise.local.toml`     | `disable_tools` in `mise.local.toml`                   | `disable_tools` in committed `mise.brew.toml`                               |
| ------------------------------------------------------ | ---------------------------------------- | ------------------------------------------------------ | --------------------------------------------------------------------------- |
| Tools resolve (`mise ls --current`)                    | listed as `system`                       | not listed                                             | not listed with `MISE_ENV=brew` or `env = ["brew"]` in `.miserc.local.toml` |
| `mise x -- hk --version`                               | `mise which` errors; deprecation warning | `hk 2.15.0` (Homebrew)                                 | `hk 2.15.0` (Homebrew)                                                      |
| `MISE_LOCKED=1 mise install --dry-run`                 | n/a                                      | "all tools are installed"                              | "all tools are installed"                                                   |
| `mise lock`, then diff `mise.lock`                     | n/a                                      | unchanged; disabled tools keep their entries           | unchanged; no `mise.brew.lock` written                                      |
| What CI sees (no local file / no environment selected) | n/a                                      | pins: `hk 2.13.0`, `node 26.13.1`, `shellcheck 0.11.0` | pins: `hk 2.13.0`, `node 26.13.1`, `shellcheck 0.11.0`                      |
| Run once on the pins, profile selected                 | n/a                                      | move the file away                                     | `MISE_ENV= mise run gate` (empty `MISE_ENV` overrides `.miserc.local.toml`) |

### External resources

- [Settings: `disable_tools`, `enable_tools`, `locked`, `not_found_system_fallback`, `auto_env`](https://mise.jdx.dev/configuration/settings.html)
- [Config environments: `MISE_ENV`, `mise.<env>.toml`, `.miserc.toml`, platform environments](https://mise.jdx.dev/configuration/environments.html)
- [Configuration: `mise.local.toml`, precedence](https://mise.jdx.dev/configuration.html)
- [Version requests: `system`, `path:`, prefix reuse of installed versions, lockfile resolution](https://mise.jdx.dev/dev-tools/versions.html)
- [Discussion #1998: using system-installed versions](https://github.com/jdx/mise/discussions/1998)

## Decision

### Options

| Option                                                                                                                                  | Duplicates gone | CI unchanged | Local = CI versions                   | Cost                                                                                     |
| --------------------------------------------------------------------------------------------------------------------------------------- | --------------- | ------------ | ------------------------------------- | ---------------------------------------------------------------------------------------- |
| **P.** Committed profile `mise.brew.toml` (`[settings] disable_tools`), opted into per machine by `.miserc.local.toml` `env = ["brew"]` | yes             | yes          | no (opt out per run with `MISE_ENV=`) | One reviewed list in the repo; two `.gitignore` lines                                    |
| **A.** Per machine: `[settings] disable_tools` in the gitignored `mise.local.toml`                                                      | yes             | yes          | no                                    | Each clone keeps its own unreviewed list; competes with other personal overrides         |
| **B.** Global: `disable_tools` in a dotfiles-owned global mise config                                                                   | yes             | yes          | no                                    | Rejected by the owner: not the dotfiles' responsibility                                  |
| **C.** Reverse ownership: drop the overlapping formulae from the Brewfile, pin them globally with `mise use -g`                         | yes             | yes          | yes, when pins match                  | Outside this repository                                                                  |
| `tool = "system"`                                                                                                                       | yes             | yes          | no                                    | Deprecated; `mise which` breaks. Rejected                                                |
| `path:` versions / `mise link`                                                                                                          | yes             | yes          | no                                    | Machine-specific paths, needs trust. Rejected                                            |
| Platform profile `mise.macos.toml` (`auto_env`)                                                                                         | yes             | **no**       | no                                    | Loads on CI's macOS runner too, and `auto_env` turns on by default in 2027.6.0. Rejected |

### Recommendation

**Rejected by the owner (2026-12-01):** P and A both run a version other than the pin, so a breaking change in a
Homebrew tool breaks commands and config here. Tools stay scoped to the project; see
`docs/superpowers/specs/2026-12-01-trim-tooling-design.md`. The analysis below is kept for the record.

**P: a committed `brew` profile.** It uses the same supported mechanism as A (`disable_tools`), but the list of tools
Homebrew may own is versioned, reviewed and shared, so every contributor with Homebrew opts in with one line instead of
re-deriving the list. CI never selects the profile, so CI, the release job and `mise.lock` stay exactly as they are
(verified). Choose **A** only if the owner prefers to commit nothing.

### Rationale

- The repository owns the decision of which of its tools may come from Homebrew; a profile records it where the pins
  live, beside `mise.toml`.
- `mise.local.toml` stays free for real one-off personal overrides.
- The trade-off is explicit: with the profile selected, the Homebrew version runs (today hk 2.15.0 instead of 2.13.0).
  CI still runs the pins, so a local/CI difference shows up as a CI failure, never as a silent release change, and
  `MISE_ENV= mise run gate` reproduces CI's versions locally on demand.

### Implementation notes

- `mise.brew.toml` holds only `[settings] disable_tools = [...]` with a comment; no tools, no tasks.
- List only tools Homebrew actually installs; a disabled tool missing from `PATH` fails as "command not found".
  Candidates: the 16 overlapping tools above.
- `.gitignore`: add `/.miserc.local.toml` and `/mise.*.local.toml` (the docs recommend ignoring `mise.*.local.toml`;
  neither is ignored today).
- `hk install --mise` hooks run `mise x -- hk`; with the profile selected they run the Homebrew `hk`. Check the hooks
  still run.
- Keep `mise lock` as today: disabled tools keep their entries (verified).
- Document the opt-in (`printf 'env = ["brew"]\n' > .miserc.local.toml`) and the opt-out (`MISE_ENV=`) in
  `CONTRIBUTING.md`.
- After switching, `mise prune` removes the now unused mise installs.
- Optional: a `mise doctor` check that warns when a disabled tool's `PATH` version differs from its `mise.toml` pin.

### Follow-up actions

- [ ] Owner chooses P or A.
- [ ] P: add `mise.brew.toml`, the two `.gitignore` lines and the `CONTRIBUTING.md` note; run `mise run gate` with and
      without the profile.
- [ ] Optional: add the version-drift doctor check.
- [ ] Run `mise prune` on the owner's machine after switching.

## Status history

| Date       | Status                | Notes                                                                                                                                                                                                       |
| ---------- | --------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 2026-12-01 | 🔴 Not Started        | Spike created and scoped                                                                                                                                                                                    |
| 2026-12-01 | 🟡 In Progress        | Docs read, overlap inventoried, `system` and `disable_tools` prototyped                                                                                                                                     |
| 2026-12-01 | 🟡 In Progress        | Owner rejected B (global/dotfiles); config environments researched and prototyped                                                                                                                           |
| 2026-12-01 | 🟡 Awaiting decision  | Recommendation P (committed `brew` profile), A as fallback                                                                                                                                                  |
| 2026-12-01 | 🟢 Complete: rejected | Owner keeps tools scoped to the project: Homebrew tools are shared by other projects, and version skew breaks commands and config. Superseded by `docs/superpowers/specs/2026-12-01-trim-tooling-design.md` |

---

_Last updated: 2026-12-01 by Claude (agent)_
