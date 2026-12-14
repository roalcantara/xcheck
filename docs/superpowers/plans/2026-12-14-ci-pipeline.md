# A clearer, faster and safer CI pipeline Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or
> superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** `ci.yml` runs each check once per system, tries the release builds on every pull request, publishes only when
everything passed, and explains itself.

**Architecture:** One workflow file. Checks stay in `mise run audit` (Linux) and `mise run gate` (macOS). A small tested
script decides "Ready to merge". `plan` and `build` run beside the checks; `release` waits for all of them.

**Tech Stack:** GitHub Actions, mise, hk 2.15.0, bash, jq, semantic-release, `actions/attest`.

**Spec:** [docs/superpowers/specs/2026-12-14-ci-pipeline-design.md](../specs/2026-12-14-ci-pipeline-design.md)

## Global Constraints

- Work on `feat/next-by-default` (pull request #8). Do not touch Rust sources.
- Commit types `ci`, `build`, `docs`, `chore` only: the release stays v0.1.0. Sentence-case subject, at most 72
  characters; stage named paths; `mise exec -- hk fix --all` before each commit.
- Job names, exactly: `Full checks (Linux)`, `Checks (macOS)`, `Oldest supported Rust`, `Install from source`,
  `Plan the version`, `Build and try`, `Ready to merge`, `Publish the release`.
- Every action is pinned to a full commit SHA with its version in a comment. Every checkout keeps
  `persist-credentials: false`. `permissions: {}` stays at the top; each job asks for what it needs.
- No existing check is dropped. `TODO.md` changes only through `xc`.
- Agents never merge, push to `main`, or create, move or delete tags. The GitHub ruleset changes only in Task 6, with
  the owner's explicit yes.

## Review Focus

1. **A cancelled or skipped check** must fail `Ready to merge`: GitHub counts a skipped required job as passed. Task 2.
2. **A missing job or empty input** to the ready script must fail, not pass for want of failures. Task 2.
3. **`plan` fails on `main`**: `build` is skipped and `release` must not run. Task 3, Step 4.
4. **An archive whose program reports the wrong version** must stop the release. Task 3, Step 5.
5. **A manual run on a branch** must behave like a pull request and never publish. Task 3, Step 4.

## Files

| File                                                  | Change                                                   |
| ----------------------------------------------------- | -------------------------------------------------------- |
| `hk.pkl`                                              | `doctest` step (candidate); `ready-rule` step (baseline) |
| `.github/ready.sh`, `.github/ready_test.sh` (new)     | The merge rule and its tests                             |
| `.github/workflows/ci.yml`                            | Jobs, names, conditions, comments                        |
| `.github/actions/setup/action.yml`                    | Outdated comment                                         |
| `docs/adr/0001-releases.md`, `AGENTS.md`, `README.md` | Match the pipeline                                       |
| `TODO.md`                                             | Linux ARM task, through `xc`                             |

---

### Task 1: The audit holds every check

**Files:** Modify `hk.pkl`, `AGENTS.md`

**Interfaces:** Produces `mise run audit` as a superset of `mise run gate`.

- [x] **Step 1: See the gap.** Add a failing documentation test above `lex` in `crates/xc-core/src/words.rs`
      (`/// ```` / `/// assert!(false);`/`/// ````), then run
      `mise exec -- hk check --all --profile candidate --step doctest`. Expected: no such step.
- [x] **Step 2: Add the step** `doctest` to `candidate_steps`, with `profiles = List("candidate")` and
      `check = "mise exec -- cargo test --doc --workspace --locked"`. Comment: nextest does not run them.
- [x] **Step 3: Check it.** The Step 1 command now FAILS on `assert!(false)`. Remove the test
      (`git diff --stat crates` prints nothing). The command passes.
- [x] **Step 4: AGENTS.md, Validation.** The audit sentence becomes: `mise run audit` runs all of the gate's checks plus
      the slow and release ones (coverage, full-history gitleaks, zizmor).
- [x] **Step 5: Commit** `build(tools): Run documentation tests in the audit`

### Task 2: The rule behind "Ready to merge"

**Files:** Create `.github/ready.sh`, `.github/ready_test.sh`; modify `hk.pkl`

**Interfaces:** `.github/ready.sh` reads two variables and exits 0 (ready) or 1, printing one line per job that blocks:

- `NEEDS`: GitHub's `toJSON(needs)`, an object of job id to `{"result": …}`.
- `BUILD_OPTIONAL`: `true` when a skipped `build` is acceptable; anything else means it is not.

Required jobs, listed in the script: `linux`, `macos`, `msrv`, `install`, `build`.

- [x] **Step 1: Write `.github/ready_test.sh`.** Start from all five jobs `success` and change one thing per case:

| Case                                                             | `BUILD_OPTIONAL` | Exit |
| ---------------------------------------------------------------- | ---------------- | ---- |
| every job `success`                                              | `false`          | 0    |
| `build` `skipped`                                                | `true`           | 0    |
| `build` `skipped`                                                | `false`, unset   | 1    |
| `build` `failure`; `build` `cancelled`                           | `true`           | 1    |
| each of the other four as `failure`, `cancelled`, then `skipped` | `true`           | 1    |
| `install` missing from the object                                | `true`           | 1    |
| `NEEDS` is `{}`, empty, or not JSON                              | `true`           | 1    |

- [x] **Step 2: Run it**: `bash .github/ready_test.sh`. Expected: FAIL, `ready.sh` does not exist.
- [x] **Step 3: Write `.github/ready.sh`** (`set -euo pipefail`, `jq`). A job passes only when its result is exactly
      `success`, or it is `build`, `skipped`, and `BUILD_OPTIONAL` is `true`.
- [x] **Step 4: Add the hk step** `ready-rule` to `baseline_steps`: `glob = List(".github/ready*.sh")`,
      `check = "bash .github/ready_test.sh"`. Run `mise exec -- hk check --all --step ready-rule --step shellcheck`.
      Expected: PASS.
- [x] **Step 5: Commit** `ci: Add a tested rule for when a change is ready`

### Task 3: The pipeline

**Files:** Modify `.github/workflows/ci.yml`, `.github/actions/setup/action.yml`

**Interfaces:** Consumes `mise run audit` (Task 1) and `.github/ready.sh` (Task 2). Produces the check name
`Ready to merge` (Task 6).

- [x] **Step 1: The check jobs.** `gate` becomes `linux` (`mise run audit`, `fetch-depth: 0`, `rust-cache: 'true'`,
      45 minutes) and `macos` (`mise run gate`, `rust-cache: 'true'`, 30 minutes); both keep `GITHUB_TOKEN`. `audit`
      goes. `msrv` and `install` change only in name and comments.
- [x] **Step 2: The release jobs.**

| Job       | `needs`                                      | `if`                                                                                      |
| --------- | -------------------------------------------- | ----------------------------------------------------------------------------------------- |
| `plan`    | none                                         | `github.ref == 'refs/heads/main'`                                                         |
| `build`   | `plan`                                       | `!cancelled() && (github.ref != 'refs/heads/main' \|\| needs.plan.outputs.version != '')` |
| `ready`   | `linux`, `macos`, `msrv`, `install`, `build` | `always()`                                                                                |
| `release` | `ready`, `plan`, `build`                     | `github.ref == 'refs/heads/main' && needs.plan.outputs.version != ''`                     |

`ready` checks out the repository and runs `bash .github/ready.sh` with `NEEDS: ${{ toJSON(needs) }}` and
`BUILD_OPTIONAL: ${{ github.ref == 'refs/heads/main' }}`; it needs only `contents: read`, and 5 minutes.

- [x] **Step 3: `build`.** `VERSION` and `XC_VERSION` are `${{ needs.plan.outputs.version || '0.0.0-ci' }}`. The Linux
      target is `x86_64-unknown-linux-musl`. The job name is the plain text `Build and try`, so nothing raw shows when it
      is skipped. After packaging, a step `Unpack and try the program` works from the archive in a new temporary
      directory: `shasum -a 256 -c` passes; `xc --version` is exactly `xc $VERSION`; bare `xc`, run from the checkout,
      exits 0 and prints something; `file` describes the program, and on Linux must say `static-pie linked` or
      `statically linked`. Artifacts upload only on `main`. No Cargo cache here: release programs are built clean.
- [x] **Step 4: Check the conditions** by reading each row against the table, then record the result in the commit body:

| Run                                 | `plan`  | `build` | `ready` | `release` |
| ----------------------------------- | ------- | ------- | ------- | --------- |
| pull request, or manual on a branch | skipped | runs    | runs    | skipped   |
| `main`, nothing to release          | runs    | skipped | passes  | skipped   |
| `main`, a version, all green        | runs    | runs    | passes  | runs      |
| `main`, a version, one check fails  | runs    | runs    | fails   | skipped   |
| `main`, `plan` fails                | fails   | skipped | passes  | skipped   |

- [x] **Step 5: Prove the try-out step catches a bad program.** Run its script locally on a macOS ARM archive built
      with `XC_VERSION=0.0.0-ci`: passes with `VERSION=0.0.0-ci`, fails with `VERSION=9.9.9`.
- [x] **Step 6: `release`.** Add `id-token: write` and `attestations: write` to its permissions. Between the download
      and `mise run release`, add
      `actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2` with `subject-path: dist/*.tar.gz`. Comment: it
      comes first so that a failure leaves no tag.
- [x] **Step 7: Comments.** The file header shows this, then says what runs when:

```yaml
#   linux ─ macos ─ msrv ─ install ─┐
#                                   ├─ ready ─┐
#   plan ─ build ───────────────────┘         ├─ release (main, when there is a version)
#     └───────────────────────────────────────┘
```

Each job gets one to three lines: why it exists and what waits for it. The concurrency comment says: a run on `main`
is never cancelled once started; GitHub keeps one waiting run and replaces it with the newest, which loses nothing
because semantic-release reads every commit since the last tag. In `setup/action.yml`, remove the claim that mise
builds tools with cargo; keep the toolchain first because the Cargo cache key depends on it.

- [x] **Step 8: Run** `mise run audit`. Expected: PASS, with actionlint, pinact, zizmor and shellcheck green.
- [x] **Step 9: Commit** `ci: Check once, try the builds, and gate only the release`

### Task 4: Documentation and follow-up

**Files:** Modify `docs/adr/0001-releases.md`, `README.md`, `TODO.md`

- [x] **Step 1: ADR 0001.** Rewrite the **Pipeline** bullet to the jobs table's behaviour, including the waiting-run
      correction, and say the Linux archive is self-contained (musl). Update the bullet on `GITHUB_TOKEN` (the checks gate
      the release inside `ci.yml`). Add a consequence: each archive has a signed proof of origin. Extend the rejected
      options with: trusting the pull request's checks on `main`; two workflow files; one job per check, each with its
      reason from the spec.
- [x] **Step 2: README, Installation**, after the releases-page paragraph:

````markdown
Each archive has a SHA-256 file and a signed proof that this repository's CI built it:

```bash
gh attestation verify xc-vX.Y.Z- --repo roalcantara/xcheck <target >.tar.gz
```
````

- [x] **Step 3: Add the task**:
      `cargo run -q -p xc -- add "Ship a Linux ARM64 release archive" -p low -t ci,distribution`
- [x] **Step 4: Check**: `mise run gate` passes, and
      `grep -rn 'linux-gnu\|queued, never' README.md AGENTS.md docs/adr .github/workflows` prints nothing.
- [x] **Step 5: Commit** the docs as `docs(adr): Describe the new pipeline and its rejected options`, and `TODO.md` as
      `chore(tasks): Track a Linux ARM64 archive`

### Task 5: Prove it on pull request #8

- [x] **Step 1: Push** the branch and watch the run: `gh pr checks 8 --watch`.
- [x] **Step 2: Check the result.** `Ready to merge` passes, all three `Build and try` jobs pass, `Plan the version` and
      `Publish the release` are skipped, and no job from the old pipeline is listed. The Linux log says the program is
      statically linked. If `macos-latest` cannot run the Intel program, use GitHub's Intel macOS runner for that row.
- [x] **Step 3: Compare times** with run `49291475396` (slowest job: 97 s) and report both, slower or not.
- [x] **Step 4: Update the description** of #8: a section on the pipeline, the Linux self-contained archive, and what
      runs for the first time after the merge (parallel `plan`, signing, publishing).

### Task 6: Require "Ready to merge" (owner's yes needed)

- [x] **Step 1: Ask the owner**, stating that it blocks merging without a pass and direct pushes of unchecked commits.
- [x] **Step 2: Update ruleset `28321826`**: keep `deletion` and `non_fast_forward`; add `required_status_checks` with
      the context `Ready to merge`, `integration_id` 15368 (GitHub Actions) and
      `strict_required_status_checks_policy: false`.
- [x] **Step 3: Read it back** with `gh api repos/roalcantara/xcheck/rulesets/28321826`. Expected: three rules,
      `enforcement` `active`, and #8 still mergeable.

### After the owner merges

Run Task 5 of the [next-by-default plan](2026-12-14-next-by-default.md), with two changes: the Linux asset is
`x86_64-unknown-linux-musl`, and `gh attestation verify` must pass for the three archives. `Publish the release` must
have started only after `Ready to merge` passed.
