#!/usr/bin/env bash
#
# The one cargo-mutants the sensor of the surviving mutants runs
# (DEV-review-reads-mutants-on-instruction). The Dev Container installs it on creation, by an entry
# of its own in the postCreateCommand of devcontainer.json whose failure leaves the creation to
# pass.
# No job of CI installs it, since none runs the sensor. The version and the checksum of its release
# archive are written here and nowhere else: a change of version is a change of this file.
#
# On Linux x86_64 the archive comes from the release page of sourcefrog/cargo-mutants, and is
# refused unless its SHA-256 is the one below; nothing is installed then. The checksum was read
# from the release's own asset digest and agreed with the archive downloaded on 2026-12-19. The
# release has no archive for Linux on another machine, such as arm64: there the same version is
# built from crates.io by 'cargo install --locked', held by the tool's own Cargo.lock alone.
#
# Usage:
#     .devcontainer/install-cargo-mutants.sh <dir>     install cargo-mutants into <dir>, through
#                                                      sudo where <dir> is not writable
#     .devcontainer/install-cargo-mutants.sh --verify  check that the cargo-mutants on PATH is
#                                                      this one
#     .devcontainer/install-cargo-mutants.sh --version print the pinned version
# Exit code 0 on success, 1 on a refused archive, a failed download or build, or another version
# on PATH, and 2 on an argument it does not read or a system other than Linux.
#
# CARGO_MUTANTS_BASE_URL replaces the release page, for the self-test; the checksum still decides.
#
# Self-test: scripts/test-install-cargo-mutants.sh

set -euo pipefail

VERSION=27.1.0
SHA256_x86_64=dfe6dc37d0342c891d2829b5a695aa57c2d0edecef7e7d0399a30cc6e206411e

usage="usage: install-cargo-mutants.sh <dir> | --verify | --version"
[[ $# -eq 1 ]] || { echo "install-cargo-mutants: $usage" >&2; exit 2; }

case "$1" in
  --version)
    echo "$VERSION"
    exit 0
    ;;
  --verify)
    found="$(cargo-mutants mutants --version 2>/dev/null | sed -n 's/^cargo-mutants //p')" \
      || found=""
    if [[ "$found" != "$VERSION" ]]; then
      echo "install-cargo-mutants: cargo-mutants on PATH is '${found:-absent}', not the pinned $VERSION" >&2
      exit 1
    fi
    echo "install-cargo-mutants: cargo-mutants $VERSION"
    exit 0
    ;;
  "" | -*)
    echo "install-cargo-mutants: $usage" >&2
    exit 2
    ;;
esac
dir="$1"

system="$(uname -s)"
if [[ "$system" != Linux ]]; then
  echo "install-cargo-mutants: installs on Linux only, not on '$system' — there, run 'cargo install --locked cargo-mutants@$VERSION'" >&2
  exit 2
fi
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/bin"

arch="$(uname -m)"
case "$arch" in
  x86_64)
    base="${CARGO_MUTANTS_BASE_URL:-https://github.com/sourcefrog/cargo-mutants/releases/download}"
    name="cargo-mutants-x86_64-unknown-linux-gnu.tar.gz"
    if ! curl -fsSL --retry 3 -o "$tmp/$name" "$base/v$VERSION/$name"; then
      echo "install-cargo-mutants: could not download $base/v$VERSION/$name" >&2
      exit 1
    fi
    got="$(sha256sum "$tmp/$name")"
    got="${got%% *}"
    if [[ "$got" != "$SHA256_x86_64" ]]; then
      echo "install-cargo-mutants: $name has the SHA-256 $got, not the pinned $SHA256_x86_64; nothing installed" >&2
      exit 1
    fi
    if ! tar -xzf "$tmp/$name" -C "$tmp/bin" cargo-mutants; then
      echo "install-cargo-mutants: could not unpack cargo-mutants from $name" >&2
      exit 1
    fi
    ;;
  *)
    # Built outside the repository, by rustup's default toolchain. In it, rustup would install the
    # toolchain rust-toolchain.toml pins while another entry of postCreateCommand does the same,
    # and the two would collide.
    if ! (cd "$tmp" && cargo install --locked --root "$tmp" "cargo-mutants@$VERSION"); then
      echo "install-cargo-mutants: could not build cargo-mutants $VERSION for the machine '$arch'" >&2
      exit 1
    fi
    ;;
esac

mkdir -p "$dir" 2>/dev/null || sudo mkdir -p "$dir"
if [[ -w "$dir" ]]; then
  install -m 0755 "$tmp/bin/cargo-mutants" "$dir/cargo-mutants"
else
  sudo install -m 0755 "$tmp/bin/cargo-mutants" "$dir/cargo-mutants"
fi
echo "install-cargo-mutants: cargo-mutants $VERSION in $dir"
