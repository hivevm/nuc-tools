#!/usr/bin/env bash
#
# Checks that a trigger tag source/vX.Y.Z names the version the crate carries and a release not yet
# tagged, and prints the version (OPS-release-tag-on-pinned-commit): a tag over a Cargo.toml of
# another version would publish a nuc that reports, and is held to, a version other than its
# release's, and a release tag vX.Y.Z, once pushed, keeps naming its commit.
#
# Usage:
#     release/version.sh <trigger tag> [repository root]
# Exit code 0 when the tag is source/vX.Y.Z of the crate's version and the repository has no tag
# vX.Y.Z, 1 otherwise.

set -euo pipefail

(($# == 1 || $# == 2)) || { echo "usage: release/version.sh <trigger tag> [root]" >&2; exit 1; }
tag="$1"
ROOT="$(cd "${2:-$(dirname "${BASH_SOURCE[0]}")/..}" && pwd)"
num='(0|[1-9][0-9]*)'
[[ "$tag" =~ ^source/v$num\.$num\.$num$ ]] \
  || { echo "release/version.sh: '$tag' is no trigger tag source/vX.Y.Z" >&2; exit 1; }
version="${tag#source/v}"
crate="$(awk -F'"' '/^\[/ { section = $0 } section == "[package]" && /^version = "/ { print $2; exit }' "$ROOT/Cargo.toml")"
[[ "$version" == "$crate" ]] \
  || { echo "release/version.sh: the tag $tag is not the version $crate of Cargo.toml — move the version first" >&2; exit 1; }
if git -C "$ROOT" rev-parse -q --verify "refs/tags/v$version" > /dev/null; then
  echo "release/version.sh: the tag v$version exists — a release tag keeps naming its commit; cut the next patch" >&2
  exit 1
fi
echo "$crate"
