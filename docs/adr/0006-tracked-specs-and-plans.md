# 0006. Specs and plans are tracked with their rationale

- Status: accepted
- Date: 2026-11-30

## Context

Design specs and implementation plans lived in `docs/superpowers/`, which was git-ignored: only the decisions they
produced reached the public docs (PRODUCT.md, DESIGN.md, `docs/cli.md`, ADRs). That kept private examples out of the
repository, but it also lost the reasoning behind each change: the options weighed, the questions asked, the order of
work. The project doctrine ([docs/doctrine/README.md](../doctrine/README.md)) is revised from what each run teaches,
and that needs the record of each run to survive.

## Decision

- Every spec, plan, research note and spike under `docs/superpowers/` (`specs/`, `plans/`, `research/`, `spikes/`) is
  tracked in Git.
- An implemented spec stays in place as history. Its non-goals, rejected options and late decisions still move, in
  the same pull request, into the document that owns them (PRODUCT.md, DESIGN.md, `docs/cli.md` or an ADR).
- Tracked specs and plans never contain personal data, credentials, the contents of private repositories, or private
  examples. Work drawn from such material is recorded as the lesson only.
- Files written before this decision are redacted against that rule before their first commit.

## Alternatives considered

- **Track only the doctrine and its records** (map, catalogue, retrospectives), keeping each change's specs and plans
  local. Rejected: the reasoning of each run, which the retrospectives draw on, would stay on one machine.
- **Track decisions and retrospectives only, with working drafts local.** Rejected for the same reason, and because
  the line between a draft and a decision is drawn after the fact.
- **Keep everything local** (the previous rule). Rejected: it loses history and cannot be shared with other agents.

## Consequences

- `.gitignore` no longer excludes `docs/superpowers/`.
- Every spec and plan is reviewed for private material before it is committed; a pull request that adds one is read
  for that as well as for content.
- Specs and plans become part of the documentation that hk checks (formatting, spelling, secrets).
