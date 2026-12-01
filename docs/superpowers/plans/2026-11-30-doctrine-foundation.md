# Project doctrine, part 1: Foundation — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give xcheck a tracked, written project doctrine (stage map draft 0, catalogue, templates) and start
tracking every spec and plan.

**Architecture:** Documentation only. ADR 0006 records the tracking decision; `docs/doctrine/` holds the map, the
catalogue and templates; AGENTS.md, CONTRIBUTING.md and `.gitignore` point to them. "Tests" are shell assertions
(`grep`, `test`) plus `hk check --all`.

**Tech Stack:** Markdown, hk (dprint, typos, gitleaks, ls-lint, root-layout), cchk, git.

**Spec:** [docs/superpowers/specs/2026-11-30-doctrine-foundation-design.md](../specs/2026-11-30-doctrine-foundation-design.md)

## Global Constraints

- Branch: `chore/doctrine-foundation` from `main` (cchk allows `chore`). Never push to `main`, never merge.
- Commits: Conventional Commits, sentence-case subject ≤ 72 chars, types `docs` or `chore` only; stage with
  `git add <paths>`, then `git commit`; end each message with the attribution line from the session.
- Before every commit: `hk fix --all`, then `hk check --all` passes.
- No tracked file names or depends on the owner's personal automation commands, private local paths, private
  repositories or their commit hashes, or unrelated personal text. The exact patterns live only in the git-ignored
  `tmp/privacy-patterns.txt` (one extended regex per line), so this plan does not repeat them.
- `TODO.md` is changed only through `cargo run -q -p xc -- …`.
- Directory names kebab-case; no new top-level folder (root-layout step).

## Review Focus

- A redacted file still leaks: private path, hash or command name survives in a code span or link → Task 2 sweep.
- The map names a skill a fresh clone cannot get with no install hint → Task 3 asserts the install line.
- Catalogue and map disagree on a stage id or skill name → Task 4 cross-check step.
- AGENTS.md keeps the old "git-ignored" sentence somewhere besides the bullet replaced → Task 1 assertion.
- Relative links in new docs break (`../adr/…`, `../superpowers/…`) → Task 5 link check.

---

### Task 1: Decide tracking (ADR 0006, `.gitignore`, AGENTS rule)

**Files:**

- Create: `docs/adr/0006-tracked-specs-and-plans.md`
- Modify: `.gitignore` (remove the comment line and `/docs/superpowers/`, currently lines 37–38)
- Modify: `AGENTS.md` (_Specs, plans and releases_, first bullet)

**Interfaces:**

- Produces: ADR path `docs/adr/0006-tracked-specs-and-plans.md`; folder layout `docs/superpowers/{specs,plans,research,spikes}/`.

- [ ] **Step 1: Branch** — `git switch -c chore/doctrine-foundation`; `mise exec -- cchk --branch` passes.
- [ ] **Step 2: Failing check**

```bash
test -f docs/adr/0006-tracked-specs-and-plans.md && ! grep -q '^/docs/superpowers/' .gitignore &&
  ! grep -q 'git-ignored: they stay on the machine' AGENTS.md && echo OK
```

Expected now: no `OK`.

- [ ] **Step 3: Write ADR 0006** in the shape of ADR 0004 (`Status: accepted`, `Date: 2026-11-30`, Context,
      Decision, Alternatives considered, Consequences). Decision: every spec, plan, research note and spike under
      `docs/superpowers/` is tracked; implemented specs stay in place as history; the existing "move non-goals and
      decisions into the owning doc" rule still applies; privacy rule (no personal data, credentials, private
      repositories' contents or private examples; record the lesson only). Alternatives: track only the doctrine and
      records; track decisions and retrospectives only. Consequences: the ignore rule goes; existing local files are
      redacted before their first commit.
- [ ] **Step 4: Edit `.gitignore` and AGENTS.md** — replace the bullet with: specs, plans, research and spikes go in
      `docs/superpowers/` and are tracked ([ADR 0006](docs/adr/0006-tracked-specs-and-plans.md)); they never contain
      personal data, credentials or private examples, only the lessons drawn from them.
- [ ] **Step 5: Re-run Step 2** — expected `OK`; `git status --short docs/superpowers` now lists the local files.
- [ ] **Step 6: Commit** only `docs/adr/0006-tracked-specs-and-plans.md .gitignore AGENTS.md`:
      `docs(adr): Track specs and plans with their rationale`. Do not stage `docs/superpowers/` yet.

### Task 2: Redact and add the existing local files

**Files:**

- Modify: `docs/superpowers/plans/2026-11-29-docs-restructure.md` (lines ~33–35, 64 name private sources)
- Modify: `docs/superpowers/research/2026-11-29-agentic-renovations-process.md` (section 6 table and questions)
- Check: `docs/superpowers/specs/2026-11-29-agentic-renovations-study-design.md`, the Foundation spec, this plan

- [ ] **Step 1: Failing sweep**

```bash
! grep -rnE -f tmp/privacy-patterns.txt docs/superpowers docs/doctrine docs/adr/0006-* && echo CLEAN
```

Expected now: matches listed, no `CLEAN`.

- [ ] **Step 2: Redact** — docs-restructure plan: replace the source lines with "Sources: the owner's earlier private
      specs, read locally and not copied"; drop names of private projects and the hash; keep the neutral-data rule as
      "examples use neutral data". Research report: replace personal-command rows and question 5's names with "the
      owner's personal automation (out of scope)"; keep every lesson. Do not change meaning elsewhere.
- [ ] **Step 3: Re-run Step 1** — expected `CLEAN`; also `mise exec -- gitleaks dir docs/superpowers` reports no leaks.
- [ ] **Step 4: Commit** `git add docs/superpowers` →
      `docs(specs): Track the existing specs, plans and research, redacted`.

### Task 3: Stage map draft 0 (`docs/doctrine/README.md`)

**Files:**

- Create: `docs/doctrine/README.md`

**Interfaces:**

- Produces: stage ids `propose spike decide plan implement verify review handoff ship retro` (exact, in this order);
  columns `id · stage · guided by · inputs · outputs · done when · model`.

- [ ] **Step 1: Failing check**

```bash
f=docs/doctrine/README.md
for id in propose spike decide plan implement verify review handoff ship retro; do
  grep -q "| \`$id\` |" "$f" || echo "missing $id"
done
grep -q 'obra/superpowers' "$f" || echo "no install line"
```

Expected now: file missing.

- [ ] **Step 2: Write the file** with, in order: one line that the doctrine is revised by every run's retrospective;
      _Scope and routing_ (project vs product lists and the both-sides rule, verbatim from spec D2); _BUY over BUILD_
      (rule from spec D2); _Install_ (how to get the superpowers skills, source `obra/superpowers`, until part 2 pins
      them); _Map_ (the table from spec D2 with the inputs column filled: each stage's inputs are the outputs it reads);
      _Model routing_ (draft 0: session model for every stage; routing is `evaluate` in the catalogue); one `###`
      section per stage id (when to use, when to skip, repository rules that apply). Outputs paths exactly as the spec,
      including `docs/superpowers/spikes/S-NN-<topic>.md`.
- [ ] **Step 3: Re-run Step 1** — expected no output; `hk check --all` passes.
- [ ] **Step 4: Commit** `docs/doctrine/README.md` → `docs(doctrine): Add the project stage map, draft 0`.

### Task 4: Catalogue and templates

**Files:**

- Create: `docs/doctrine/catalogue.md`
- Create: `docs/doctrine/templates/spike.md`
- Create: `docs/doctrine/templates/retrospective.md`

**Interfaces:**

- Consumes: stage ids and skill names from Task 3.
- Produces: catalogue tables `Skills`, `Tools`, `Techniques`, `Conventions`; columns
  `name · source · stages · status · reason · adopt-if · searched`; status values `adopted | evaluate | rejected`.

- [ ] **Step 1: Failing check**

```bash
c=docs/doctrine/catalogue.md
for h in Skills Tools Techniques Conventions; do grep -q "^## $h" $c || echo "no $h"; done
grep -q 'surveys the actors' $c || echo "retro adopt-if missing"
test -f docs/doctrine/templates/spike.md && test -f docs/doctrine/templates/retrospective.md || echo "templates missing"
```

Expected now: failures.

- [ ] **Step 2: Write `catalogue.md`** — intro of the three moments (discovery → decision → installation) from spec
      D3; Skills table with every skill the map names (superpowers ones `adopted`, source `obra/superpowers (to confirm in
      part 2)`, note "not pinned yet"), the 13 AGENTS.md skills copied as they are, and `evaluate` rows: retrospective
      (adopt-if verbatim from spec D3), handoff, review, per-stage model routing. Tools/Techniques/Conventions: seed with
      what the map names (`mise run gate`, hk, cchk, Conventional Commits, TDD, ADRs); no audit.
- [ ] **Step 3: Write the templates** — `spike.md`: `S-NN` title, Question, Adopt if, Time-box, Result, Verdict.
      `retrospective.md`: section headings Actors surveyed, What slowed us, Where the doctrine was wrong or silent,
      Actions (each: edit in this PR, or `xc` task id tagged `process`).
- [ ] **Step 4: Cross-check** — every skill in the map's _guided by_ column appears in the Skills table:

```bash
for s in brainstorming create-technical-spike documentation-and-adrs writing-plans subagent-driven-development \
  executing-plans test-driven-development using-git-worktrees verification-before-completion requesting-code-review \
  receiving-code-review finishing-a-development-branch; do grep -q "\`$s\`" docs/doctrine/catalogue.md || echo "$s"; done
```

Expected: no output. Re-run Step 1: no output.

- [ ] **Step 5: Commit** the three files → `docs(doctrine): Add the catalogue and record templates`.

### Task 5: Pointers (AGENTS.md, CONTRIBUTING.md)

**Files:**

- Modify: `AGENTS.md` (_Repository map_; new one-line rule; _Agent skills_ intro)
- Modify: `CONTRIBUTING.md` (_Development workflow_)

- [ ] **Step 1: Failing check**

```bash
grep -q 'docs/doctrine/' AGENTS.md && grep -q 'docs/superpowers/' AGENTS.md && grep -q 'catalogue' AGENTS.md &&
  grep -q 'docs/doctrine' CONTRIBUTING.md && echo OK
```

- [ ] **Step 2: Edit** — Repository map: add `docs/doctrine/` (project doctrine: stage map, catalogue, templates) and
      `docs/superpowers/` (tracked specs, plans, research, spikes). Add the rule "Project changes follow
      [docs/doctrine/README.md](docs/doctrine/README.md)." Agent skills: a line saying decisions on skills are recorded
      in [the catalogue](docs/doctrine/catalogue.md); keep the table. CONTRIBUTING.md: one pointer line, no copy.
- [ ] **Step 3: Verify** — Step 1 prints `OK`; links resolve:

```bash
for f in AGENTS.md CONTRIBUTING.md docs/doctrine/*.md docs/adr/0006-*.md; do
  grep -oE '\]\([^)#]+' "$f" | sed 's/](//' | grep -v '://' | while read -r l; do
    test -e "$(dirname "$f")/$l" || echo "$f -> $l"
  done
done
```

Expected: no output.

- [ ] **Step 4: Commit** `AGENTS.md CONTRIBUTING.md` → `docs(agents): Point project changes to the doctrine`.

### Task 6: Gate, retrospective, pull request

- [ ] **Step 1:** re-run the Task 2 sweep (expected `CLEAN`); `hk fix --all`; `mise run gate` passes (paste the
      tail of the output in the PR).
- [ ] **Step 2: Retrospective** — append to this plan a section from `docs/doctrine/templates/retrospective.md`
      (first use): survey the owner and each subagent that took part; every action becomes an edit in this PR or an
      `xc add "<subject>" -t process` task. Stage `docs/superpowers/plans/2026-11-30-doctrine-foundation.md` and
      `TODO.md`, commit `docs(doctrine): Record the Foundation retrospective`.
- [ ] **Step 3: Pull request** — `git push -u origin chore/doctrine-foundation`; `gh pr create` with a body listing
      the redactions (Task 2) for the owner to approve. Do not merge.

## Retrospective

First use of [the template](../../doctrine/templates/retrospective.md), run by hand (the retrospective skill is still
`evaluate`).

### Actors surveyed

- **Owner:** pending; asked when the pull request was opened, and recorded in the pull request.
- **Executor (session agent):** the plan's checks assumed unpadded Markdown tables, which dprint pads; the privacy
  sweep's scope collided with tracked text the owner had already published; formatting touched the local files as soon
  as they stopped being ignored.
- **Design reviewer (builder check):** the map named skills a fresh clone cannot install, the privacy rule had no
  stated action for files that fail it, and spikes had no home.
- **Branch reviewer:** nothing checks that the map and the catalogue agree, and nothing checks relative links; the map's
  row order and the run order differed.

### What slowed us

- Checks written against the raw Markdown instead of the formatted Markdown.
- Three questions that only surfaced at review (install source, failing files, spike location).

### Where the doctrine was wrong or silent

- Silent on how the retrospective reaches the owner, who is an actor but not a session participant.
- Silent on keeping the map and the catalogue consistent; draft 0 relies on review alone.
- Silent on whether the map's row order is the run order (fixed: rows now run in order).

### Actions

- Edit in this pull request: the `retro` row now comes before `ship` in `docs/doctrine/README.md`.
- Task `KkIi` (`process`): add a Markdown link check to hk.
- Task `FV6x` (`process`): check in hk that the doctrine map and the catalogue agree.
- Task `fbi5` (`process`): clean up the deferred minor findings from the Foundation review.
- For the skills audit: the retrospective skill search must cover surveying an owner who is not in the session.
