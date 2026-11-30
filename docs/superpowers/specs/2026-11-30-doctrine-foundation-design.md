# Project doctrine, part 1: Foundation — design

- Status: draft for owner approval
- Date: 2026-11-30
- Research: [2026-11-29-agentic-renovations-process.md](../research/2026-11-29-agentic-renovations-process.md)

## Intent

xcheck has no written way to improve the repository itself (its gates, tooling, skills, agent docs and release
process). This work defines one: the **project doctrine**. It is the first of four parts:

1. **Foundation** (this document): the doctrine's home, a first-draft stage map, the catalogue, the record formats,
   and the switch to tracking every spec and plan.
2. **Pre-flight:** audit the project-scoped skills through the draft doctrine; produce the first real catalogue, fix
   the lock and AGENTS table, find or reject skills for the gaps, run the first retrospective, revise the map.
3. **Second run:** one project change that touches code (an hk step or a CI tweak), so TDD, the gate and snapshots run
   under the doctrine; retrospective; revise the map.
4. **Adoption kit:** templates and docs any repository can copy to adopt the doctrine.

The doctrine must later be reusable in any multi-agent repository, so it is written in generic terms with xcheck as
its first instance.

## Goals

- One page that names, for every stage of a project change, its id, the skill that guides it, inputs, outputs, the
  "done when" list and the model to use.
- A catalogue that records every adopted, evaluated and rejected skill, tool, technique and convention with a reason.
- Every spec and plan tracked in Git with its rationale, for history.
- A rule that prefers adopting an existing skill (BUY) to writing one (BUILD), with the search recorded.
- A retrospective at the end of each run whose findings become edits or tasks.

## Non-goals

- The **product** workflow (changes to `xc`, `xc-core`, output, schema). It will use spec-kit later, in its own
  folder. Foundation only states the routing rule between the two.
- Running the skills audit, installing or pinning skills, or choosing the retrospective, handoff and review skills:
  that is part 2. Foundation lists them as `evaluate`.
- Any reference to the owner's personal automation commands. They may later automate the doctrine from outside the
  repo; nothing in xcheck names or depends on them.

## Anti-goals (failure even if it works)

- A doctrine only its author can run: every stage must be runnable from a fresh clone by any agent or by hand.
- Write-only records: a retrospective finding that changes nothing.
- Built tooling where a plain table or an existing skill would do (no generator for the map).
- Private data in tracked specs.

## Constraints

- AGENTS.md rules stay: Conventional Commits (sentence case, ≤ 72 chars), named-path staging, `hk fix --all` then
  `mise run gate`, `TODO.md` only through `xc`, agents never merge or push to `main`.
- All changes here are `docs` or `chore` commits: nothing ships a release (ADR 0001).
- Markdown passes `hk check --all` (dprint, typos, link checks); directory names are kebab-case (`.ls-lint.yml`).
- Existing AGENTS.md rule that still applies: when a spec is implemented, its non-goals, rejected options and late
  decisions move into the document that owns them (PRODUCT.md, DESIGN.md, `docs/cli.md`, an ADR) in the same pull
  request. With tracking, the spec also stays in place as history.

## Approaches considered

1. **`docs/doctrine/` folder** with a map README, a catalogue and templates; specs and plans stay where superpowers
   writes them (`docs/superpowers/`), now tracked. **Chosen:** a plain table with stable ids is readable by people and
   by commands without a generator, and the folder keeps the project workflow apart from product docs.
2. Fold into existing files (map in CONTRIBUTING.md, catalogue in `docs/tooling.md`). Rejected: CONTRIBUTING.md is
   human onboarding; mixing them blurs the project/product split.
3. YAML stage file with generated Markdown. Rejected: a generator to build and maintain where a table suffices.

The name `doctrine` was chosen over `process` because "process" can easily become a product term.

## Decisions

### D1. Track every spec and plan (ADR 0006)

- New ADR `docs/adr/0006-tracked-specs-and-plans.md` (status accepted, same shape as 0001–0005: Context, Decision,
  Alternatives considered, Consequences). It reverses the "specs stay on the machine" rule. Alternatives recorded:
  track only the doctrine and records; track decisions and retrospectives only.
- Remove `/docs/superpowers/` and its comment from `.gitignore`.
- New privacy rule (in the ADR and AGENTS.md): tracked specs and plans never contain personal data, credentials,
  private repositories' contents or private examples; work from such material is summarised as the lesson only.
- Before the first commit, review the three existing local files (`plans/2026-11-29-docs-restructure.md`,
  `specs/2026-11-29-agentic-renovations-study-design.md`, `research/2026-11-29-agentic-renovations-process.md`)
  against that rule, plus this document and its plan. **Owner decision:** files that fail are redacted before their
  first commit — private parts removed or generalised, lessons kept — and the owner approves the redactions in the
  pull request diff. Known failures: the docs-restructure plan (paths to the owner's other local repositories, a
  private repository and commit hash, unrelated personal text) and the research report (names of the owner's
  personal commands and their state folder). `.gitignore` drops `/docs/superpowers/` entirely.
- Folder layout under `docs/superpowers/`: `specs/`, `plans/`, `research/` (as today) and `spikes/` (one file per
  spike, `S-NN-<topic>.md`; the catalogue's `evaluate` entries link to them) (_builder-check call_). Implemented specs
  stay in place.

### D2. `docs/doctrine/README.md`: the stage map, draft 0

Opens with one line saying the doctrine is revised by every run's retrospective. Then:

- **Scope and routing rule.** Project changes: hk, mise, CI, release process, `tools/`, skills, agent docs
  (AGENTS.md, CLAUDE.md, CONTEXT.md as a file), the doctrine itself. Product changes: `xc` behaviour, `xc-core`,
  output, the YAML schema, product docs. A change touching both goes to the product workflow; its project side becomes
  an `xc add` task tagged `process`. Until the product workflow exists, product changes keep today's practice.
- **The BUY-over-BUILD rule.** A stage without a fitting skill is entered in the catalogue as `evaluate` with
  measurable adopt-if criteria; it is searched (`find-skills`, GitHub, the web); the verdict is recorded. A skill is
  written only when the search finds nothing that fits, and its catalogue entry records what was searched and why
  nothing fit.
- **The map table** (columns: id · stage · guided by · inputs · outputs · done when · model). Draft 0 rows:

| id          | Stage                                 | Guided by                                                                                            | Outputs                                                             | Done when                              |
| ----------- | ------------------------------------- | ---------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------- | -------------------------------------- |
| `propose`   | Proposal and design                   | `brainstorming`                                                                                      | `docs/superpowers/specs/<date>-<topic>-design.md`                   | owner approved the design              |
| `spike`     | Time-boxed question (optional)        | `create-technical-spike`                                                                             | `docs/superpowers/spikes/S-NN-<topic>.md` from `templates/spike.md` | adopt-if answered or time-box hit      |
| `decide`    | Record a lasting decision (as needed) | `documentation-and-adrs`                                                                             | `docs/adr/NNNN-*.md`, catalogue entry                               | ADR accepted                           |
| `plan`      | Implementation plan                   | `writing-plans`                                                                                      | `docs/superpowers/plans/<date>-<topic>.md`                          | plan reviewed                          |
| `implement` | Build on a branch                     | `subagent-driven-development` or `executing-plans`; `test-driven-development`; `using-git-worktrees` | commits                                                             | plan tasks ticked                      |
| `verify`    | Prove it works                        | `verification-before-completion`; `mise run gate`                                                    | gate output                                                         | gate green                             |
| `review`    | Independent review                    | `requesting-code-review`, `receiving-code-review` (evaluate)                                         | findings resolved                                                   | no open findings                       |
| `handoff`   | Pause and resume across sessions      | evaluate                                                                                             | handoff note                                                        | next session resumes without re-asking |
| `ship`      | Pull request                          | `finishing-a-development-branch`                                                                     | PR, owner merges                                                    | PR opened                              |
| `retro`     | Retrospective                         | evaluate                                                                                             | plan's Retrospective section; edits or tasks                        | every finding is an edit or a task     |

Inputs per row are the previous rows' outputs plus the files the stage names; the builder writes them out.

- **Model column.** Draft 0 states only a default (the session's model) and leaves per-stage routing as an `evaluate`
  item for part 2; the column exists so later drafts fill it in.
- **One short section per stage** below the table: when to use it, when to skip it (e.g. `spike` and `decide` are
  optional), and the repository rules that apply at that stage (commit rules at `implement`, no-merge rule at `ship`).

### D3. `docs/doctrine/catalogue.md`

- Explains the three moments: discovery (`find-skills`, GitHub, web) → decision (this catalogue) → installation
  (`skills-lock.json`, `mise.toml`, `hk.pkl`).
- One table per kind: **Skills**, **Tools**, **Techniques**, **Conventions**. Columns: name · source · stage ids ·
  status (`adopted` | `evaluate` | `rejected`) · reason · adopt-if (for `evaluate`) · searched (for written skills).
- Draft 0 entries: the skills named in the map. The superpowers skills are `adopted` because the owner chose
  superpowers to guide the project workflow; source `obra/superpowers` (to confirm in part 2), with a note that they
  are not yet pinned in `skills-lock.json` and an install line in the doctrine README until part 2 pins them
  (_builder-check call_). The gaps are `evaluate`. Also: the three gaps (`retro`, `handoff`, `review`) and per-stage model routing as `evaluate`, and the existing
  AGENTS.md skill-table entries copied as they are. Auditing them is part 2.
- The retrospective `evaluate` entry carries the agreed adopt-if: works from the tracked spec and plan of a finished
  run; surveys the actors involved (the owner and every agent or subagent that took part) for friction or problems;
  produces a few concrete actions, each becoming an edit or a task; takes minutes; needs no new infrastructure.

### D4. `docs/doctrine/templates/`

- `spike.md`: `S-NN` title, Question, Adopt if (measurable), Time-box, Result, Verdict.
- `retrospective.md`: the section appended to a plan at `retro`: actors surveyed; what slowed us; where the doctrine
  was wrong or silent; actions (each: edit in this PR, or `xc` task id tagged `process`). Draft 0 runs it by hand
  until part 2 adopts or writes a skill.

### D5. AGENTS.md, CONTRIBUTING.md and the repository map

- AGENTS.md _Specs, plans and releases_: replace the first bullet with the tracking and privacy rule (ADR 0006).
- AGENTS.md _Repository map_: add `docs/doctrine/` and `docs/superpowers/`.
- AGENTS.md: add a one-line rule: project changes follow `docs/doctrine/README.md`.
- AGENTS.md _Agent skills_: keep the table in Foundation (part 2 reduces it to a link once the catalogue is audited),
  but add a line pointing to the catalogue as the record of decisions.
- CONTRIBUTING.md: one pointer to the doctrine, no copy.

## Left to the builder

- Wording, section order inside each new file, and the inputs column of the map.
- Whether the ADR and the doctrine land in one pull request or two (one is expected: they depend on each other).
- Branch name (Conventional Branch style) and the split into commits.
- Running this very change under draft 0 where it fits, and appending its Retrospective section to the plan as the
  first use of the template.
