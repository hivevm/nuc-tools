#!/usr/bin/env bash
#
# The one cargo-llvm-cov the sensor of the lines no test runs reports with
# (OPS-unrun-lines-as-declared-check). The Dev Container installs it on creation (postCreateCommand
# of
# devcontainer.json), and the job checks of .github/workflows/checks.yml before the sensor, so the
# report in the container is the report in CI. The version and the checksums of its release
# archives are written here and nowhere else: a change of version is a change of this file.
#
# The archive comes from the release page of taiki-e/cargo-llvm-cov, the static musl build, and is
# refused unless its SHA-256 is the one below; nothing is installed then. The checksum decides, not
# the release's attestation. The checksums were read from the release's own asset digests and
# agreed with the archives downloaded on 2026-12-10. After the binary, the component
# llvm-tools-preview is added through rustup, to the toolchain rust-toolchain.toml pins, which
# itself stays as it reads.
#
# Usage:
#     .devcontainer/install-cargo-llvm-cov.sh <dir>     install cargo-llvm-cov into <dir>, through
#                                                       sudo where <dir> is not writable, and add
#                                                       llvm-tools-preview
#     .devcontainer/install-cargo-llvm-cov.sh --verify  check that the cargo-llvm-cov on PATH is
#                                                       this one and llvm-tools-preview is added
#     .devcontainer/install-cargo-llvm-cov.sh --version print the pinned version
# Exit code 0 on success, 1 on a refused archive, a failed download or component, another version
# on PATH, or a component missing, and 2 on an argument it does not read or a system or machine it
# has no archive for.
#
# CARGO_LLVM_COV_BASE_URL replaces the release page, for the self-test; the checksum still decides.
#
# Self-test: scripts/test-install-cargo-llvm-cov.sh

set -euo pipefail

VERSION=0.9.4
SHA256_x86_64=bbb821cd0a04d712d80a667724b86139373fdf534e51cdbf158ece6d90613267
SHA256_aarch64=b167ba9b715c7d250583b39e7f5c69ede91e68eafe0d40d2b447b13bb4278505

usage="usage: install-cargo-llvm-cov.sh <dir> | --verify | --version"
# rustup reads the pinned toolchain from rust-toolchain.toml of the directory it runs in.
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# Whether rustup lists llvm-tools among the components of the pinned toolchain.
has_llvm_tools() {
  local installed
  installed="$(cd "$root" && rustup component list --installed 2>/dev/null)" || return 1
  grep -q '^llvm-tools' <<<"$installed"
}

case "${1:-}" in
  --version | --verify)
    [[ $# -eq 1 ]] || { echo "install-cargo-llvm-cov: $usage" >&2; exit 2; }
    ;;
esac

case "${1:-}" in
  --version)
    echo "$VERSION"
    exit 0
    ;;
  --verify)
    found="$(cargo-llvm-cov llvm-cov --version 2>/dev/null | sed -n 's/^cargo-llvm-cov //p')" \
      || found=""
    if [[ "$found" != "$VERSION" ]]; then
      echo "install-cargo-llvm-cov: cargo-llvm-cov on PATH is '${found:-absent}', not the pinned $VERSION" >&2
      exit 1
    fi
    if ! has_llvm_tools; then
      echo "install-cargo-llvm-cov: rustup lists no llvm-tools for the pinned toolchain" >&2
      exit 1
    fi
    echo "install-cargo-llvm-cov: cargo-llvm-cov $VERSION, llvm-tools-preview"
    exit 0
    ;;
  "" | -*)
    echo "install-cargo-llvm-cov: $usage" >&2
    exit 2
    ;;
esac
[[ $# -eq 1 ]] || { echo "install-cargo-llvm-cov: $usage" >&2; exit 2; }
dir="$1"

# The pinned archives are Linux ones: on macOS, whose Apple machines uname calls arm64 as well,
# one would install and pass its checksum, then not run.
system="$(uname -s)"
if [[ "$system" != Linux ]]; then
  echo "install-cargo-llvm-cov: no pinned archive for the system '$system', only for Linux — install cargo-llvm-cov by its own instructions and run 'rustup component add llvm-tools-preview'" >&2
  exit 2
fi
arch="$(uname -m)"
case "$arch" in
  x86_64 | amd64) arch=x86_64; sha="$SHA256_x86_64" ;;
  aarch64 | arm64) arch=aarch64; sha="$SHA256_aarch64" ;;
  *)
    echo "install-cargo-llvm-cov: no pinned archive for the machine '$arch'" >&2
    exit 2
    ;;
esac

base="${CARGO_LLVM_COV_BASE_URL:-https://github.com/taiki-e/cargo-llvm-cov/releases/download}"
name="cargo-llvm-cov-$arch-unknown-linux-musl.tar.gz"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

if ! curl -fsSL --retry 3 -o "$tmp/$name" "$base/v$VERSION/$name"; then
  echo "install-cargo-llvm-cov: could not download $base/v$VERSION/$name" >&2
  exit 1
fi
got="$(sha256sum "$tmp/$name")"
got="${got%% *}"
if [[ "$got" != "$sha" ]]; then
  echo "install-cargo-llvm-cov: $name has the SHA-256 $got, not the pinned $sha; nothing installed" >&2
  exit 1
fi

mkdir "$tmp/unpacked"
if ! tar -xzf "$tmp/$name" -C "$tmp/unpacked" cargo-llvm-cov; then
  echo "install-cargo-llvm-cov: could not unpack cargo-llvm-cov from $name" >&2
  exit 1
fi
mkdir -p "$dir" 2>/dev/null || sudo mkdir -p "$dir"
if [[ -w "$dir" ]]; then
  install -m 0755 "$tmp/unpacked/cargo-llvm-cov" "$dir/cargo-llvm-cov"
else
  sudo install -m 0755 "$tmp/unpacked/cargo-llvm-cov" "$dir/cargo-llvm-cov"
fi
if ! (cd "$root" && rustup component add llvm-tools-preview); then
  echo "install-cargo-llvm-cov: rustup could not add llvm-tools-preview" >&2
  exit 1
fi
echo "install-cargo-llvm-cov: cargo-llvm-cov $VERSION in $dir, llvm-tools-preview added"
