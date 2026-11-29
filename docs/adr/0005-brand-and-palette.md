# 0005. The Dual Flux mark; TokyoNight Storm for the output

- Status: accepted
- Date: 2026-11-29

## Context

Ten brand proposals were drawn when the project started (kept in the owner's private archive). The owner picked
Proposal 01's mark, "The Dual Flux", in Proposal 07's palette (Zinc and Rose Coral). Separately, `xc next` was
designed in TokyoNight Storm, the owner's terminal theme, while the other commands used the terminal's named ANSI
colours. The two palettes had never been reconciled.

## Decision

- **Mark:** a Markdown `[x]` bracket and a YAML `{ }` bracket joined by the task check, in Zinc and Rose Coral
  (`assets/brand/`). It is used for the icon and anything outside the terminal.
- **Output:** every command prints in one 24-bit TokyoNight Storm palette (`crates/xc/src/palette.rs`, documented in
  DESIGN.md), the palette `next` was designed and contrast-checked in. `list`, `show` and the messages moved from
  named ANSI colours to it.

## Alternatives considered

- **The brand palette in the terminal too** (rose in-progress chip and High priority, zinc neutrals). Compared side by
  side in Ghostty and set aside: the output is read on a TokyoNight terminal, where its own palette was tuned and
  checked (3:1 contrast, ΔE 16 between project colours).
- **Keeping named ANSI colours outside `next`.** Rejected: two palettes for one tool, and the terminal theme decides
  what "bright yellow" looks like.

## Consequences

- One palette module for all output; a new colour is checked against DESIGN.md's Contrast and Project Colour rules.
- The brand palette and the output palette can differ on purpose; DESIGN.md owns the output, `assets/brand/` the mark.
- A user-selectable palette (a colour setting) remains a follow-up task.
