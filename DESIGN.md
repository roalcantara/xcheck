---
name: xc
description: A precise, quiet task CLI for a dark true-colour terminal, in TokyoNight Storm.
colors:
  ground: "#1d212f"
  band: "#161b22"
  text: "#c0caf5"
  text-later: "#a9b1d6"
  muted: "#737aa2"
  primary: "#7aa2f7"
  green: "#9ece6a"
  chip-text: "#1d202f"
  red: "#f7768e"
  priority-high: "#ff9e64"
  priority-medium: "#e0af68"
  priority-low: "#cec0ac"
  tags: "#03ffd2"
  project-1: "#12aedb"
  project-2: "#d78b3d"
  project-3: "#36ba6d"
  project-4: "#d6da4d"
  project-5: "#aa86f5"
  project-6: "#d958c0"
  project-7: "#4be9fc"
  project-8: "#fdb6f0"
typography:
  terminal:
    fontFamily: "Cascadia Code NF, monospace"
    fontSize: "20px"
    fontWeight: 400
rounded:
  none: "0px"
spacing:
  alley: "2ch"
  id-lane: "6ch"
components:
  success-mark:
    textColor: "{colors.green}"
  error-label:
    textColor: "{colors.red}"
  header-band:
    backgroundColor: "{colors.band}"
    textColor: "{colors.muted}"
  task-id:
    textColor: "{colors.primary}"
  in-progress-chip:
    backgroundColor: "{colors.green}"
    textColor: "{colors.chip-text}"
    width: "{spacing.id-lane}"
  status-todo:
    textColor: "{colors.text}"
  status-in-progress:
    textColor: "{colors.green}"
  status-done:
    textColor: "{colors.muted}"
  status-blocked:
    textColor: "{colors.red}"
  priority-high:
    textColor: "{colors.priority-high}"
  priority-medium:
    textColor: "{colors.priority-medium}"
  priority-low:
    textColor: "{colors.priority-low}"
  due-overdue:
    textColor: "{colors.red}"
  due-soon:
    textColor: "{colors.text}"
  due-later:
    textColor: "{colors.text-later}"
  description:
    textColor: "{colors.text}"
  description-waiting:
    textColor: "{colors.muted}"
  tag:
    textColor: "{colors.tags}"
  placeholder:
    textColor: "{colors.muted}"
  screen:
    backgroundColor: "{colors.ground}"
    textColor: "{colors.text}"
  project-1:
    textColor: "{colors.project-1}"
  project-2:
    textColor: "{colors.project-2}"
  project-3:
    textColor: "{colors.project-3}"
  project-4:
    textColor: "{colors.project-4}"
  project-5:
    textColor: "{colors.project-5}"
  project-6:
    textColor: "{colors.project-6}"
  project-7:
    textColor: "{colors.project-7}"
  project-8:
    textColor: "{colors.project-8}"
---

# Design System: xc

How xc's output looks: voice, colour, emphasis, columns and glyphs. What each command does, prints and exits with is
in [docs/cli.md](docs/cli.md); the snapshots in [`crates/xc/tests/snapshots/`](crates/xc/tests/snapshots/) are the
byte-exact reference and win wherever either file differs. The brand mark and its palette are in
[`assets/brand/`](assets/brand/README.md).

## Overview

A precise, quiet UNIX tool. One line per result, no exclamation marks, no chatter. Success lines start with a green
`✓`; errors start with `error:` and say what to do when there is a fix (`Use --force to overwrite.`).

Designed for one environment: Ghostty, 24-bit true colour, a dark theme. The reference setup is TokyoNight Storm over
`#1d212f` at 90% opacity, with Cascadia Code NF (a Nerd Font) at 15pt. Ghostty paints explicit cell backgrounds (the
chip, the header band) opaque over the translucent window; that is accepted.

Not designed for, so nothing is tuned for them: light themes, tmux, other terminals, dumb terminals, 16- or 256-colour
fallbacks, row limits or `--all`, rounded shapes. Without colour (`NO_COLOR`, a pipe, `--raw`) the output is plain
text that keeps every field.

## Colors

One palette, TokyoNight Storm, for every command.

- **Text** `#c0caf5`: descriptions, todo status, dates within a week. Later dates are `#a9b1d6`.
- **Muted** `#737aa2` (3.8:1): placeholders (`-`), rules, done status, waiting tasks, header labels, `No tasks found.`.
- **Green** `#9ece6a`: the success mark, in-progress status and the in-progress chip.
- **Red** `#f7768e`: the error label, blocked status, overdue dates.
- **Priority**, one warm family: High `#ff9e64`, Medium `#e0af68`, Low `#cec0ac`.
- **Blue** `#7aa2f7` (primary): task IDs in `next`. **Aqua** `#03ffd2`: tags.
- **Projects**: eight colours (`project-1` … `project-8`) for `@top`; `.sub` is the same colour mixed 70% over
  `#1d212f`.

**The Contrast Rule.** Every text colour passes 3:1 on `#1d212f`.

**The Project Colour Rule.** Each pair of project colours is at least ΔE 16 apart on `#1d212f`. A project's colour
comes from a stable hash (FNV-1a) of its top-level name, so it is the same in every repository; two projects may share
one.

**The One Meaning Rule.** Each colour has one meaning within its column.

## Typography

The terminal's monospace font; xc chooses weight and decoration only.

- **Bold**: task IDs, table headers, metadata keys in `meta`, `@top` projects, priority letters, near due dates, tags
  that follow a description.
- **Underline**: search matches in `next`, mapped back to whole characters (`résumé` underlines whole letters).
- No italics, no dim attribute: muted text is the `#737aa2` colour.

## Layout

Columns sit on rulers; nothing crosses a ruler. Alleys between columns are 2 cells.

- **`list`**: `ID` 6, `STATUS` 12, `PRIORITY` 10, `TITLE` 30, then `TAGS`; a 70-cell `─` rule under the header. Status
  and priority are padded before colouring so the columns align.
- **`next`**: ID lane 6 cells (a space, the 4-character ID, a space), then rulers P 8, DUE 11, PROJECT 19, DESCRIPTION
  35; the description gets 45 cells at 80 columns and is cut with `…` only at the edge. Projects get 14 cells, cut with
  `…`. Tags follow the description after two spaces; the description is cut first so tags stay whole. With no project
  on any shown task, the PROJECT column is left out.
- **`next -l`**: adds URG (5 cells, right-aligned, one decimal), TAGS (17) and WHY (23). Narrow windows drop WHY, then
  TAGS (tags then follow the description), then URG, until the description has at least 30 cells.
- **`tags`**: name padded to 15, count right-aligned to 4.
- **`show`**: a title line, then two-space-indented `Key: value` lines; `Metadata:` and `Comments:` blocks indent four.

**The One Line Rule.** One task is always one line. Control characters (C0, C1, ESC) are escaped and newlines shown as
spaces before printing, so nothing in a task can move the cursor or change the terminal. Wide characters (CJK, emoji)
count by display width and never break alignment, and a window too narrow for the table still prints, never panics.

## Shapes

Square cells only: no rounded corners, boxes or stripes.

- `▕` (U+2595) and `▏` (U+258F), in green, frame the in-progress chip with a ⅛-cell margin each side; the chip fills the
  ID lane, never more.
- `─` (U+2500) is the table rule in `list`.
- `✓` marks success. `…` marks a cut. `-` marks an absent value.
- Priority is a plain letter, `H` `M` `L`, full cell height in any font; blank when absent.

## Components

- **Success line**: green `✓`, a space, then the sentence; the task ID after a status change, `update` or `delete` is
  bold. IDs in `add` messages are not bold.
- **Error line**: `error` in bold red, then `: <message>`, on stderr.
- **Header band** (`next`): background `#161b22`, labels bold in muted.
- **Task ID** (`next`): blue, bold, without `#`, inside its 6-cell lane. Elsewhere IDs print as `#aaaa`.
- **In-progress chip** (`next`): the ID in bold `#1d202f` on green, framed by the chip glyphs.
- **Status cell** (`list`): todo in text, in progress green, done muted, blocked red.
- **Priority** (`list` word, `next` letter): High, Medium and Low in their warm colours; absent is a muted `-` in
  `list` and blank in `next`.
- **Due** (`next`): overdue `{n}d` bold red; `today` or a weekday (`Mon`–`Sun`) bold in text within a week; `{n}d` for
  7–59 days, `Feb 20` under 300 days and `Jan'28` from 300 days, in `#a9b1d6`; `-` muted when absent.
- **Project** (`next`): `@top` bold in its project colour, `.sub` in the 70% mix.
- **Description** (`next`): text; muted when the task waits (blocked, or an open dependency).
- **Tags**: aqua, comma-separated in `list`, `+tag` words in `next`.
- **URG and WHY** (`next -l`): URG in text, muted when negative or absent; WHY's lead purpose bold in text, the others
  muted.

## Do's and Don'ts

### Do:

- Colour a fact where it sits: **overdue is a colour, not a group**; overdue tasks sort by urgency like the rest.
- Keep bad data visible: **bad data never hides the list**. A non-numeric urgency sorts as none, an unparsable date
  shows as absent, an unknown dependency is ignored.
- Keep every field in plain output: `--raw` and pipes print uncut, tab-separated text with no header and no glyphs.
- Check new colours against the Contrast and Project Colour rules before adding them.

### Don't:

- Don't print a `#` before IDs in `next`, add stripes, glyph columns, or a filled cell behind the priority letter
  (it competes with the in-progress chip).
- Don't use Nerd Font glyphs where a plain character works (the priority discs were dropped for letters).
- Don't print chatter: no banners, no progress, nothing a script would have to skip.
- Don't add a second palette or terminal-specific fallbacks; the environment above is the only one designed for.
