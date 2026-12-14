# 0001. Released by semantic-release, with GitHub Releases as the changelog

- Status: accepted
- Date: 2026-11-28

## Context

xc's first users are this repository, which manages its own `TODO.md` with xc, and the owner's dots repository.
Commit messages follow Conventional Commits (`.quick-commitlint.json`), which is all a release tool needs.

xc's predecessor (lida) released with semantic-release's `@semantic-release/git` and `@semantic-release/changelog`
plugins: each release committed `CHANGELOG.md` and the version bump to `main`, then pushed the tag. When GitHub rejected
a tag push, `main` carried the bump with no tag, and the next run released the same version twice. The owner's dots
repository hit the same failure and moved to GitHub Releases as the changelog, with the release tooling installed from
a lockfile; xc does the same from its first release.

## Decision

semantic-release (`.releaserc.yml`) derives each release from the commits since the last tag. It tags `vX.Y.Z` and
creates the GitHub Release, whose notes are the changelog, with three archives (macOS arm64 and x86-64, Linux x86-64
musl) and their SHA-256 files. It pushes nothing to `main`: no changelog file, no version commit.

- **Version.** `Cargo.toml`, `Cargo.lock` and `xc.usage.kdl` stay at `0.0.0`. The CLI reports `XC_VERSION` when it is
  set at build time, else the manifest version. CI's build job sets it to the planned version, so release binaries
  report their release; a build from source reports `0.0.0`.
- **Tooling.** semantic-release and its plugins come from the locked install in `.github/release/`
  (`npm ci --ignore-scripts`); `mise run release` runs it. Upgrading them is a lockfile change (Dependabot, weekly).
- **Pipeline.** One workflow, `.github/workflows/ci.yml`, which a terminal can repeat: mise tasks for the checks and the
  release, `.github/package.sh` for an archive, plain cargo for `msrv` and `install`. Every pull request and
  push to `main` runs four checks: `audit` on Linux (every check of `gate`, plus coverage, full-history gitleaks and
  zizmor), `gate` on macOS, `msrv` (the oldest Rust the manifest promises) and `install` (`cargo install` from the
  checkout). `build` packages the three archives and tries each one, on a pull request as version `0.0.0-ci`, so a
  broken archive blocks the merge. The `ready` job, "Ready to merge", runs even after a failure and passes only when
  every required job passed, so a skipped or cancelled job cannot count as one; the exception is `build` on `main`,
  where a skip is allowed because a failed or empty `plan` costs the release, not the merge. On `main`, `plan` asks for
  the version and `build` then bakes it in, and only `release` waits for `ready`. A run on `main` is never cancelled
  once started; GitHub keeps one run waiting and replaces it with the newest, which loses nothing because
  semantic-release reads every commit since the last tag. The Linux archive is built for musl, so it is a
  self-contained program rather than one linked against the runner's C library.
- **Merging.** Squash merging is off: semantic-release would read only the squash commit's title. Pull requests merge
  with a merge commit or a rebase. The owner merges every pull request, so every release is a merge the owner chose.

Versions start at `v0.0.1`, the tag on the first commit:

| Version | Rule                                                                                              |
| ------- | ------------------------------------------------------------------------------------------------- |
| v0.x    | `feat` → minor, `fix`/`perf` → patch, breaking → minor (pre-1.0).                                 |
| v1.0.0  | The breaking → minor rule is removed; the `--json` shape, exit codes and file formats are frozen. |

`ref`, `docs`, `chore`, `test`, `ci`, `build` and `style` commits release nothing.

Rejected: release-please (versions committed through a release pull request) keeps the manifest version right for
source builds, but adds a pull request per release and differs from the owner's other repositories. Keeping the
version commit and dropping only the changelog keeps the failure above. Trusting the pull request's checks on `main` is
faster, but safe only with a strict merge rule, and a direct push would ship unchecked. Two workflow files, checks and
release, would give shorter files, but they must call each other, and one release spans both. One job per check makes a
failure obvious from its name, but each job repeats about 20 seconds of setup, and the checks would leave the mise
tasks, against AGENTS.md.

Not planned: Windows archives, and replacing semantic-release. Package managers and crates.io wait for v1.0 (`TODO.md`).

## Consequences

- A commit's type decides whether it ships; `fix(ci)` is the way to make a pipeline fix produce a release.
- The releases page (`https://github.com/roalcantara/xcheck/releases`) is the only changelog.
- Each archive has a signed proof of origin from `actions/attest`, which `gh attestation verify` checks.
- `cargo install` from a tag reports `0.0.0`; install a release binary to get the version.
- Releases push with the workflow's `GITHUB_TOKEN`, which starts no other workflow, so the checks gate the release
  inside `ci.yml` instead of reacting to the tag.
- A rejected tag push leaves nothing behind on `main`: rerun the workflow.
- semantic-release pushes the tag before it publishes the release. If it stops in between, the version counts as
  released and a rerun alone does nothing: the owner deletes the tag and any draft release, then reruns the failed jobs.
- Every merge that ships is its own version, so a version is planned as one pull request, and version tags in `TODO.md`
  hold only if the pull requests merge in that order.
- `mise run release -- --dry-run --no-ci` previews the next release locally (`GITHUB_TOKEN=$(gh auth token)`).
