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
creates the GitHub Release, whose notes are the changelog, with three archives (macOS arm64 and x86-64, Linux x86-64)
and their SHA-256 files. It pushes nothing to `main`: no changelog file, no version commit.

- **Version.** `Cargo.toml`, `Cargo.lock` and `xc.usage.kdl` stay at `0.0.0`. The CLI reports `XC_VERSION` when it is
  set at build time, else the manifest version. CI's build job sets it to the planned version, so release binaries
  report their release; a build from source reports `0.0.0`.
- **Tooling.** semantic-release and its plugins come from the locked install in `.github/release/`
  (`npm ci --ignore-scripts`); `mise run release` runs it. Upgrading them is a lockfile change (Dependabot, weekly).
- **Pipeline.** One workflow, `.github/workflows/ci.yml`, calling only mise tasks: every pull request and push to
  `main` runs `gate` (Linux and macOS), `install` (`cargo install` from the checkout) and `msrv`; a push to `main`
  also runs `audit`, then `plan` (a semantic-release dry run). Only when `plan` finds a version do `build` and
  `release` run. Runs on `main` are queued, never cancelled.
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
version commit and dropping only the changelog keeps the failure above.

## Consequences

- A commit's type decides whether it ships; `fix(ci)` is the way to make a pipeline fix produce a release.
- The releases page (`https://github.com/roalcantara/xcheck/releases`) is the only changelog.
- `cargo install` from a tag reports `0.0.0`; install a release binary to get the version.
- Releases push with the workflow's `GITHUB_TOKEN`, which starts no other workflow, so the audit runs inside `ci.yml`
  and gates the release instead of reacting to the tag.
- A rejected tag push leaves nothing behind on `main`: rerun the workflow.
- semantic-release pushes the tag before it publishes the release. If it stops in between, the version counts as
  released and a rerun alone does nothing: the owner deletes the tag and any draft release, then reruns the failed jobs.
- Every merge that ships is its own version, so a version is planned as one pull request, and version tags in `TODO.md`
  hold only if the pull requests merge in that order.
- `mise run release -- --dry-run --no-ci` previews the next release locally (`GITHUB_TOKEN=$(gh auth token)`).
