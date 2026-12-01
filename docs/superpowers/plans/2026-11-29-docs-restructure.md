# Docs restructure before the first push

Local only (`docs/superpowers/` is git-ignored). Goal: xcheck's first push carries docs that each follow one adopted
standard, own one concern, and hold every decision that so far lived only in the predecessor's private specs.

## Decision needed first

**CLI palette.** Run `python3 -I <scratchpad>/palettes.py` in Ghostty.

- **A. TokyoNight.** `next` keeps its colours; `list`, `show` and messages move from named ANSI colours to the same
  24-bit values, so the CLI has one palette. The brand stays on the icon only.
- **B. Brand (Zinc and Rose Coral).** All output uses `assets/brand/palette.yaml`: rose in-progress chip and High,
  zinc neutrals, green done. A code change: every `next` and `list` colour snapshot changes. It is a `feat` and
  releases v0.1.0 on its own PR, after the first push.

Either way the docs change now, and they describe the colours the code prints.

## Ownership after the change

| File                                      | Standard                                                                                                                                               | Owns                                                                                                                                          |
| ----------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------- |
| `DESIGN.md`                               | Google DESIGN.md format (impeccable `document.md`): token front matter, then Overview, Colors, Typography, Layout, Shapes, Components, Do's and Don'ts | The look: voice, palette, emphasis, columns and rulers, glyphs, per-element styling                                                           |
| `docs/cli.md` (new, moved from DESIGN.md) | None; hand-written                                                                                                                                     | Behaviour: streams and exit codes, colour switches (`NO_COLOR`, `CLICOLOR_FORCE`), `-f`, every command's rules and error messages, file modes |
| `docs/usage.md` (new, generated)          | `usage generate markdown` from `xc.usage.kdl`                                                                                                          | Flags and commands. Regenerated with the kdl; drift checked like `xc.usage.kdl`                                                               |
| `PRODUCT.md`                              | impeccable `init.md` sections (Platform `terminal`; legacy `Anti-goals` kept)                                                                          | Why, users, positioning, constraints, principles, accessibility                                                                               |
| `README.md`                               | crafting-effective-readmes `templates/oss.md`, headings exactly                                                                                        | First contact; links to the rest                                                                                                              |
| `.mdschema.yml`                           | The OSS template's headings and nothing else                                                                                                           | Checks README                                                                                                                                 |
| `docs/adr/`                               | Existing format                                                                                                                                        | Decisions with rejected alternatives                                                                                                          |
| `AGENTS.md`                               | Existing                                                                                                                                               | Rules for agents and contributors                                                                                                             |

## Lost decisions and their new homes

Sources: the owner's earlier private specs and plans, read locally and not copied.
Examples in the new docs use neutral data (`@web.auth`, `@docs.guide`); no unrelated personal text.

| Decision                                                                                                                                                                                                                                                       | Home                                         |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| Environment: Ghostty, 24-bit, dark, Nerd Font. Not designed for: light themes, tmux, other terminals, dumb terminals, 16/256-colour fallbacks, rounded shapes, row limits or `--all`                                                                           | DESIGN Overview + Don'ts                     |
| Every text colour ≥ 3:1 on its ground; 8 project colours ≥ ΔE 16 apart, hashed stably by top-level name                                                                                                                                                        | DESIGN Colors (named rules)                  |
| Control characters escaped, newlines shown as spaces; wide characters never break alignment; a tiny window never panics                                                                                                                                        | DESIGN Layout / Components                   |
| "Overdue is a colour, not a group"; "bad data never hides the list"; rejected looks                                                                                                                                                                            | DESIGN Do's and Don'ts                       |
| "A typo can only narrow the list"; `#tag` rejected (zsh comment); shell-hostile characters `& = ! ; \| [ ? ^ * ~ # .`; `%` weighed against GitLab's milestone; non-goals: natural-language dates, durations, recurrence, Jira-style commands, actor assignment | ADR 0002 (amended; nothing is published yet) |
| Files in Git, not a database (Taskwarrior 3 / SQLite rejected); mdt and tasks rejected; usage-rs over clap; origin as a drop-in for RayanBO/todo, which dropped unknown fields                                                                                 | New ADR 0004 (foundations) + PRODUCT Purpose |
| Brand: Proposal 01 mark in Proposal 07's palette; the other eight are in the private archive; the palette choice above                                                                                                                                         | New ADR 0005 (brand)                         |
| Older files keep loading; `--json` shape stable; an error comes before any write and leaves files byte-identical; CRLF read                                                                                                                                    | PRODUCT Capabilities and Constraints         |
| No interactive-only blockers (no prompts an agent cannot answer)                                                                                                                                                                                               | PRODUCT Principles                           |
| Colour-blind support is not a goal; `--raw`, `NO_COLOR` and `--json` give plain output                                                                                                                                                                         | PRODUCT Accessibility & Inclusion            |
| Principle 2 reworded "Lossless in YAML, safe on switch"; Principle 3 names the word grammar; anti-goal "or full Taskwarrior parity"                                                                                                                            | PRODUCT                                      |
| One gate for CI and local; agents never merge, push to `main` or move tags; specs and plans stay local; **when a spec is implemented, its non-goals, environment and late decisions move into PRODUCT, DESIGN or an ADR in the same PR**                       | AGENTS.md                                    |

## Smaller fixes

- `hk.pkl:207`: the root-layout message names the allowed folders instead of "(README, Project Structure)".
- New xc tasks (`xc add`): colour setting in config; `+ACTIVE` and `+BLOCKED` virtual tags; `init` writes the
  yaml-language-server schema comment; move `.xc/config` to `~/.local/state/`; apply the brand palette (only if A
  wins and B is wanted later).

## Checks

- `npx @google/design.md@0.4.0 lint DESIGN.md` passes; pinned in `mise.toml` and added as an hk step.
- `.mdschema.yml` passes on README and lists exactly the OSS template's headings.
- Each row of the table above: its key phrase found in its home (`git grep`).
- Privacy sweep: no unrelated personal text or private project names outside the stated origin lines.
- `mise run gate` passes; snapshots unchanged (docs only).

## Commits (on top of the root commit, pushed together; none releases)

1. `docs(design): Reshape DESIGN.md in the DESIGN.md format` (with `docs/cli.md`, `docs/usage.md`, the lint step)
2. `docs(product): Reshape PRODUCT.md in impeccable's sections`
3. `docs(readme): Follow the OSS README template`
4. `docs(adr): Record the foundations and brand, amend the grammar`
5. `docs(agents): Add process rules and the spec hand-over rule`
6. `chore: Fix the root-layout message and track follow-ups` (`hk.pkl`, `.gitignore`, `TODO.md` via xc)
