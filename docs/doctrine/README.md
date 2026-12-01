# Project doctrine

Draft 0. How this repository changes itself, stage by stage. Every run's retrospective revises it: when a stage is
wrong or silent, fix this page in the same pull request.

## Scope and routing

The doctrine covers **project** changes: hk, mise, CI, the release process, `tools/`, agent skills, agent docs
(AGENTS.md, CLAUDE.md, CONTEXT.md as a file), and this doctrine.

**Product** changes are out of scope: `xc` behaviour, `xc-core`, output, the YAML schema and the product docs
(PRODUCT.md, DESIGN.md, `docs/cli.md`). They will get their own workflow; until then they follow the existing rules in
AGENTS.md.

A change that touches both goes to the product side. Its project side becomes a task:
`cargo run -q -p xc -- add "<subject>" -t process`.

## Buy over build

Adopt an existing skill, tool or technique before writing one.

1. A stage with no fitting skill gets an `evaluate` entry in the [catalogue](catalogue.md), with measurable adopt-if
   criteria.
2. Search for candidates: the `find-skills` skill, GitHub, the web. For an open question, run a spike.
3. Record the verdict in the catalogue: `adopted`, or `rejected` with the reason.
4. Write a skill only when the search finds nothing that fits. Its catalogue entry records what was searched and why
   nothing fit.

## Install

The map relies on the [superpowers](https://github.com/obra/superpowers) skills (`brainstorming`, `writing-plans`,
`executing-plans`, `subagent-driven-development`, `test-driven-development`, `using-git-worktrees`,
`verification-before-completion`, `requesting-code-review`, `receiving-code-review`,
`finishing-a-development-branch`). They are not pinned in `skills-lock.json` yet: install them from that repository
for your agent until the skills audit pins them. The other skills come from `skills-lock.json`:

```bash
skills experimental_install --yes --project
```

## Map

| id          | Stage                                 | Guided by                                                                                            | Inputs                                   | Outputs                                                                                                        | Done when                                  | Model         |
| ----------- | ------------------------------------- | ---------------------------------------------------------------------------------------------------- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------------- | ------------------------------------------ | ------------- |
| `propose`   | Proposal and design                   | `brainstorming`                                                                                      | the request, AGENTS.md, this doctrine    | `docs/superpowers/specs/<date>-<topic>-design.md`                                                              | the owner approved the design              | session model |
| `spike`     | Time-boxed question (optional)        | `create-technical-spike`                                                                             | a catalogue `evaluate` entry or a design | `docs/superpowers/spikes/S-NN-<topic>.md` from [templates/spike.md](templates/spike.md)                        | adopt-if answered, or the time-box hit     | session model |
| `decide`    | Record a lasting decision (as needed) | `documentation-and-adrs`                                                                             | the design, spike results                | `docs/adr/NNNN-<topic>.md`, a catalogue entry                                                                  | the ADR is accepted                        | session model |
| `plan`      | Implementation plan                   | `writing-plans`                                                                                      | the approved design                      | `docs/superpowers/plans/<date>-<topic>.md`                                                                     | the owner reviewed the plan                | session model |
| `implement` | Build on a branch                     | `subagent-driven-development` or `executing-plans`; `test-driven-development`; `using-git-worktrees` | the plan, the design                     | commits on a branch                                                                                            | every plan task is ticked                  | session model |
| `verify`    | Prove it works                        | `verification-before-completion`; `mise run gate`                                                    | the branch                               | gate output                                                                                                    | the gate is green                          | session model |
| `review`    | Independent review                    | `requesting-code-review`, `receiving-code-review` (evaluate); `review-changes`                       | the branch, the plan, the design         | findings, each fixed or answered                                                                               | no finding is open                         | session model |
| `handoff`   | Pause and resume across sessions      | evaluate                                                                                             | the plan, the branch state               | a handoff note                                                                                                 | the next session resumes without re-asking | session model |
| `retro`     | Retrospective                         | evaluate                                                                                             | the design, the plan, the pull request   | the plan's Retrospective section from [templates/retrospective.md](templates/retrospective.md); edits or tasks | every finding is an edit or a task         | session model |
| `ship`      | Pull request                          | `finishing-a-development-branch`                                                                     | the reviewed branch                      | a pull request                                                                                                 | the pull request is open; the owner merges | session model |

## Model routing

Draft 0 runs every stage on the session's model. Which stage should run on which model is an `evaluate` entry in the
[catalogue](catalogue.md); later drafts fill in the column.

## Stages

### `propose`

Every project change starts here, however small; a small change gets a short design. The design lists the approaches
considered and the one chosen. Specs are tracked ([ADR 0006](../adr/0006-tracked-specs-and-plans.md)): no personal
data, credentials or private examples.

### `spike`

Optional. Use it when a question blocks the design or a catalogue entry is `evaluate`: one question, measurable
adopt-if criteria, a time-box. Skip it when the answer is already known.

### `decide`

Optional. Use it for a decision that outlives the change (a new rule, a new tool, a reversed convention). Small
choices stay in the design.

### `plan`

The plan names its spec, its tasks, and a failing check for each task before the work.

### `implement`

Work on a branch (Conventional Branch, e.g. `chore/<topic>`), never on `main`. Commits follow AGENTS.md: Conventional
Commits, sentence case, at most 72 characters; stage named paths, then `git commit`. `TODO.md` changes only through
`xc`.

### `verify`

`hk fix --all`, then `mise run gate`. Report the result as it is; a failing gate is not done.

### `review`

A fresh reviewer reads the whole branch against the plan and the design. Findings are fixed, or answered with the
reason they stand.

### `handoff`

When work pauses before `ship`, leave a note a fresh session can resume from: what is done, what is next, decisions
not yet written down. The skill for it is still being evaluated.

### `ship`

Push the branch and open a pull request. Agents never merge, push to `main`, or create or move tags.

### `retro`

Before the pull request is ready, append a Retrospective section to the plan from
[templates/retrospective.md](templates/retrospective.md). Every finding ends as an edit in the same pull request or an
`xc` task tagged `process`. The skill for it is still being evaluated.
