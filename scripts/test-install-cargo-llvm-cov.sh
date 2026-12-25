#!/usr/bin/env bash
#
# Self-test of .devcontainer/install-cargo-llvm-cov.sh, the one cargo-llvm-cov of the Dev Container
# and of the job checks of CI. Verifies: OPS-unrun-lines-as-declared-check
#
# Each case serves a fake release archive from a directory under $work through
# CARGO_LLVM_COV_BASE_URL, and puts a stand-in of rustup first on PATH, so no case reaches the
# network or changes the toolchain. A copy of the script whose checksums are those of the fake
# archive installs it; the script itself refuses it. The download of the real archive is not
# tested: it needs the network, and the job checks of CI runs it on every push.
#
# Inputs: .devcontainer/install-cargo-llvm-cov.sh .devcontainer/devcontainer.json scripts/lib/ .agents/lib/
#
# Usage:
#     scripts/test-install-cargo-llvm-cov.sh
# Exit code 0 when every case passes, 1 otherwise.

# The assertions run through check, which ShellCheck cannot follow.
# shellcheck disable=SC2317,SC2329
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"

SCRIPT="$ROOT/.devcontainer/install-cargo-llvm-cov.sh"
CONFIG="$ROOT/.devcontainer/devcontainer.json"
version="$(bash "$SCRIPT" --version)"

# A fake release: an archive of the layout the real one has, holding a cargo-llvm-cov that prints
# its version as the real one does when cargo runs it.
case "$(uname -m)" in
  aarch64 | arm64) arch=aarch64 ;;
  *) arch=x86_64 ;;
esac

# The install cases run as on Linux, whatever the host: the pinned archives are Linux ones, and
# another system is refused, which its own case below shows.
mkdir -p "$work/linux"
# shellcheck disable=SC2016 # the stand-in's own arguments, expanded when it runs
printf '#!/bin/sh\ncase "$1" in -s) echo Linux ;; *) exec %s "$@" ;; esac\n' "$(command -v uname)" \
  > "$work/linux/uname"
chmod +x "$work/linux/uname"
PATH="$work/linux:$PATH"
mkdir -p "$work/release/v$version" "$work/pack"
printf '#!/bin/sh\nprintf "cargo-llvm-cov %s\\n"\n' "$version" > "$work/pack/cargo-llvm-cov"
chmod +x "$work/pack/cargo-llvm-cov"
archive="$work/release/v$version/cargo-llvm-cov-$arch-unknown-linux-musl.tar.gz"
tar -czf "$archive" -C "$work/pack" cargo-llvm-cov
fake_sha="$(sha256sum "$archive")"
fake_sha="${fake_sha%% *}"

# The script with the fake archive's checksums in place of the pinned ones.
sed -E "s/^(SHA256_[a-z0-9_]+)=.*/\1=$fake_sha/" "$SCRIPT" > "$work/trusting.sh"

# Stand-ins of rustup: one that adds the component and lists it, one that lists none, one that
# fails to add it. Each records its arguments.
mkdir -p "$work/rustup-ok" "$work/rustup-none" "$work/rustup-fails"
cat > "$work/rustup-ok/rustup" <<EOF
#!/bin/sh
echo "\$*" >> "$work/rustup.log"
[ "\$*" = "component list --installed" ] && echo "llvm-tools-$arch-unknown-linux-gnu"
exit 0
EOF
printf '#!/bin/sh\nexit 0\n' > "$work/rustup-none/rustup"
printf '#!/bin/sh\nexit 1\n' > "$work/rustup-fails/rustup"
chmod +x "$work"/rustup-*/rustup

# run <rustup dir> <script> <arguments...> — run it against the fake release with that rustup;
# sets output and status.
run() {
  local rustup="$1"
  shift
  output="$(PATH="$rustup:$PATH" CARGO_LLVM_COV_BASE_URL="file://$work/release" bash "$@" 2>&1)"
  status=$?
}
status_is() { [[ "$status" == "$1" ]]; }
output_has() { [[ "$output" == *"$1"* ]]; }
absent() { [[ ! -e "$1" ]]; }
reports_version() { [[ "$("$1" llvm-cov --version)" == "cargo-llvm-cov $version" ]]; }
rustup_added() { grep -qx 'component add llvm-tools-preview' "$work/rustup.log"; }

run "$work/rustup-ok" "$SCRIPT" "$work/refused"
check "an archive with another checksum is refused" status_is 1
check "the refusal names the pinned checksum" output_has "not the pinned"
check "a refused archive installs nothing" absent "$work/refused/cargo-llvm-cov"
check "a refused archive adds no component" absent "$work/rustup.log"

run "$work/rustup-ok" "$work/trusting.sh" "$work/installed"
check "an archive with the pinned checksum installs" status_is 0
check "the installed cargo-llvm-cov is the pinned version" \
  reports_version "$work/installed/cargo-llvm-cov"
check "the install adds llvm-tools-preview through rustup" rustup_added

run "$work/rustup-fails" "$work/trusting.sh" "$work/no-component"
check "a component rustup cannot add fails" status_is 1
check "the failure names the component" output_has "llvm-tools-preview"

run "$work/rustup-ok" "$work/trusting.sh" "$work/none" extra
check "a second directory is refused" status_is 2
run "$work/rustup-ok" "$SCRIPT"
check "no directory is refused" status_is 2
run "$work/rustup-ok" "$SCRIPT" --frobnicate
check "an unknown option is refused" status_is 2
run "$work/rustup-ok" "$SCRIPT" --verify extra
check "an argument after --verify is refused" status_is 2

output="$(PATH="$work/rustup-ok:$PATH" CARGO_LLVM_COV_BASE_URL="file://$work/no-release" \
  bash "$SCRIPT" "$work/missing" 2>&1)"
status=$?
check "a failed download fails" status_is 1
check "a failed download installs nothing" absent "$work/missing/cargo-llvm-cov"

verify() {
  output="$(PATH="$1:$PATH" bash "$SCRIPT" --verify 2>&1)"
  status=$?
}
verify "$work/installed:$work/rustup-ok"
check "the pinned version on PATH with the component verifies" status_is 0
verify "$work/installed:$work/rustup-none"
check "the pinned version without the component fails" status_is 1
check "the failure names the component" output_has "llvm-tools"
mkdir -p "$work/other"
printf '#!/bin/sh\nprintf "cargo-llvm-cov 0.0.1\\n"\n' > "$work/other/cargo-llvm-cov"
chmod +x "$work/other/cargo-llvm-cov"
verify "$work/other:$work/rustup-ok"
check "another version on PATH fails" status_is 1
check "the failure names the version found" output_has "'0.0.1'"
mkdir -p "$work/nobin"
for tool in sed grep bash dirname; do ln -s "$(command -v "$tool")" "$work/nobin/$tool"; done
output="$(PATH="$work/nobin:$work/rustup-ok" "$work/nobin/bash" "$SCRIPT" --verify 2>&1)"
status=$?
check "no cargo-llvm-cov on PATH fails" status_is 1
check "the failure says it is absent" output_has "'absent'"

container_installs() {
  grep -qF 'bash .devcontainer/install-cargo-llvm-cov.sh /usr/local/bin' "$CONFIG"
}
check "the container installs the pinned cargo-llvm-cov" container_installs
container_verifies() { grep -qF 'install-cargo-llvm-cov.sh --verify' "$CONFIG"; }
check "the container verifies the version it installed" container_verifies

# On macOS, whose Apple machines uname calls arm64 as it does on Linux for ARM, the Linux archive
# would install and pass its checksum, then not run: the system is refused before anything is
# fetched. The release is a missing one, so that a refusal that regressed reaches no network.
mkdir -p "$work/darwin" "$work/darwin-dir"
# shellcheck disable=SC2016 # the stand-in's own argument, expanded when it runs
printf '#!/bin/sh\ncase "$1" in -m) echo arm64 ;; *) echo Darwin ;; esac\n' > "$work/darwin/uname"
chmod +x "$work/darwin/uname"
output="$(PATH="$work/darwin:$work/rustup-ok:$PATH" CARGO_LLVM_COV_BASE_URL="file://$work/no-release" \
  bash "$SCRIPT" "$work/darwin-dir" 2>&1)"; status=$?
check "on macOS it exits 2" status_is 2
check "it names the system" output_has "'Darwin'"
installs_nothing() { [[ -z "$(ls -A "$work/darwin-dir")" ]]; }
check "it installs nothing there" installs_nothing

summary "cargo-llvm-cov install self-test"
