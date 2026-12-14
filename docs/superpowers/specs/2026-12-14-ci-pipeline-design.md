# A clearer, faster and safer CI pipeline: design

Date: 2026-12-14 · Size: a small change · Status: approved 2026-12-14 · Pull request: #8

## Intent

The first release, v0.1.0, is about to run on `.github/workflows/ci.yml`. The owner wants that pipeline efficient,
well documented and in line with what good Rust CLIs do, and wants it delivered in pull request #8. This replaces two
lines of the [next-by-default design](2026-12-14-next-by-default-design.md): the pipeline as a non-goal, and no other
change in the same pull request.

Evidence: timings of the last two runs, and the workflows of ripgrep, bat, fd, just, zoxide, starship, hk, typos, eza
and git-cliff.

## Goals

- A job's name says what it proves; its comment says why it exists and what waits for it.
- Each check runs once per system, apart from the overlaps listed under "Left as they are".
- Release builds are tried on every pull request, and every release program is run before it is published.
- Nothing is published, and nothing can be merged, unless every check passed.

## Non-goals

- More platforms. A Linux ARM build becomes a task; Windows is not planned.
- Package managers, crates.io, or replacing semantic-release.
- Moving checks out of the mise tasks.

## Anti-goals

- A check silently dropped while merging jobs.
- A merge rule that passes because a job was skipped.

## Approaches

On whether `main` checks again after a merge, the owner chose **yes, alongside the release work**: `plan` and `build`
start at once and only `release` waits. Rejected: trusting the pull request's checks. It is faster, but safe only with a
strict merge rule, and a direct push would ship unchecked.

On the structure:

1. **One file, clearer jobs.** Chosen by the owner. One path to read from top to bottom, with the checks still in mise
   tasks; the file stays fairly long.
2. **Two files, checks and release.** Shorter files, but they must call each other, and one release spans both.
3. **One job per check.** A failure is obvious from its name, but each job repeats about 20 seconds of setup, and the
   checks leave the mise tasks, against AGENTS.md.

## The jobs

| Job id    | Name                                          | Runs on                                         | Waits for                                    |
| --------- | --------------------------------------------- | ----------------------------------------------- | -------------------------------------------- |
| `linux`   | Full checks (Linux)                           | pull requests, `main`                           | -                                            |
| `macos`   | Checks (macOS)                                | pull requests, `main`                           | -                                            |
| `msrv`    | Oldest supported Rust                         | pull requests, `main`                           | -                                            |
| `install` | Install from source                           | pull requests, `main`                           | -                                            |
| `plan`    | Plan the version                              | `main`                                          | -                                            |
| `build`   | Build and try (macOS ARM, macOS Intel, Linux) | pull requests; `main` when a version is planned | `plan`                                       |
| `ready`   | Ready to merge                                | always                                          | `linux`, `macos`, `msrv`, `install`, `build` |
| `release` | Publish the release                           | `main` when a version is planned                | `ready`, `plan`, `build`                     |

- **`linux`** runs `mise run audit`, which already contains all of `mise run gate` except the documentation tests. Those
  join the audit as an hk `doctest` step, so one task holds every check. It gets the Cargo cache the old gate had.
- **`macos`** runs `mise run gate`, as today.
- **`build`** runs on pull requests with version `0.0.0-ci`. On `main` it runs only when `plan` found a version. After
  packaging, each job unpacks its archive, verifies the checksum, checks that `xc --version` prints the version it was
  built with, and runs bare `xc` against this repository's `TODO.md`. Archives from a pull request are never published.
- **`ready`** runs even when something failed. It passes only if the four checks succeeded, and `build` succeeded or, on
  `main` without a planned version, was skipped. Any other result fails it, a skipped check included.
- **`plan`** and **`release`** run on any `main` run, so a manual run can retry a release. Pull requests never reach
  them.
- No job name contains an expression that shows up raw when the job is skipped, as `Build (${{ matrix.target }})` does
  today.

## Release files

- Linux x86-64 moves from `x86_64-unknown-linux-gnu` to `x86_64-unknown-linux-musl`: a self-contained program. Today's
  is built on Ubuntu 26.04 and needs a C library at least as new as the one it was linked against. Nothing has been
  released, so no download changes name.
- The `release` job signs a proof of origin for the three archives with `actions/attest`, before semantic-release runs:
  a failure there leaves no tag behind. `gh attestation verify <archive> --repo roalcantara/xcheck` checks it. Only this
  job gets `id-token: write` and `attestations: write`.
- The release still has six files.

## Merge rule

The ruleset on `main` gains a required status check, `Ready to merge`, beside the deletion and force-push rules. It also
blocks a direct push of commits that have not passed. It does not require branches to be up to date, because `main`
checks again. It is a GitHub setting: it is added after `ready` has passed once on #8, and only when the owner says so.

## Documentation

- `ci.yml` opens with the job graph and what runs when. Each job has a comment: why it exists, what waits for it.
- Corrected: the header and ADR 0001 say the audit runs only on `main`; ADR 0001 says runs on `main` are "queued, never
  cancelled", but GitHub keeps one waiting run and replaces it with the newest, which is safe because semantic-release
  reads every commit since the last tag; `setup/action.yml` says mise builds some tools with cargo.
- ADR 0001 records this pipeline and its rejected options. AGENTS.md updates what `mise run audit` contains. README.md
  says how to verify a download.

## Left as they are

- `install` (it proves the `cargo install` path) and `msrv`.
- The tests run twice inside the audit, plain and under coverage, and once on the oldest Rust: a few seconds each, for
  different answers.
- Action pins, locked tools, `persist-credentials: false` and per-job permissions.

## Proving it

- On #8: all three builds and `Ready to merge` pass. The old job names are gone, and the Linux archive's program is
  reported as statically linked.
- The `ready` rule is tested against every result it can meet (success, failure, cancelled, skipped) before it is
  relied on.
- `mise run audit` fails when a documentation test fails.
- Cannot be tried before the merge: `plan` in parallel, the signature, and publishing. The recovery table in the
  next-by-default design covers them.

## Commits

`ci`, `build` and `docs` only: none changes the version, which stays v0.1.0, or the release notes. The description of #8
gains a section on the pipeline.

## Left to the builder

- The exact shell in the `ready` and try-it-out steps.
- The runner for the macOS Intel build, if `macos-latest` cannot run Intel programs.
- The musl linker setup, if the plain Rust target is not enough.
