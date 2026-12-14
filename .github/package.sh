#!/usr/bin/env bash
# Builds one release archive and its checksum into dist/, then tries the program as a user would get it. CI's build
# job runs it for each target; it runs the same in a terminal:
#
#   rustup target add <target>
#   bash .github/package.sh <target> <version>
#
# The version is baked into the program (docs/adr/0001-releases.md); Cargo.toml stays at 0.0.0.
set -euo pipefail

target=${1:?usage: package.sh <target> <version>}
version=${2:?usage: package.sh <target> <version>}

cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.."
name="xc-v$version-$target"

fail() {
  echo "$name: $1"
  exit 1
}

XC_VERSION=$version cargo build --package xc --release --locked --target "$target"

dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
mkdir -p dist "$dir/in/$name" "$dir/out"
cp "target/$target/release/xc" README.md LICENSE "$dir/in/$name/"
tar -czf "dist/$name.tar.gz" -C "$dir/in" "$name"
(cd dist && shasum -a 256 "$name.tar.gz" >"$name.tar.gz.sha256")

# From here on, only what a user downloads.
(cd dist && shasum -a 256 -c "$name.tar.gz.sha256")
tar -xzf "dist/$name.tar.gz" -C "$dir/out"
program="$dir/out/$name/xc"

kind=$(file -b "$program")
echo "$name: $kind"
# A musl program must be self-contained, not linked against the build machine's C library.
if [[ $target == *-musl && $kind != *"static-pie linked"* && $kind != *"statically linked"* ]]; then
  fail 'the program is not statically linked'
fi

reported=$("$program" --version) || fail 'xc --version failed'
[[ $reported == "xc $version" ]] || fail "xc --version printed '$reported', expected 'xc $version'"

# Bare xc, on this repository's own TODO.md.
tasks=$("$program") || fail 'bare xc failed'
[[ -n $tasks ]] || fail 'bare xc printed nothing'
echo "$name: ok"
