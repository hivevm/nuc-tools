#!/usr/bin/env bash
#
# Self-test of .devcontainer/install-cargo-mutants.sh, the one cargo-mutants of the Dev Container,
# and of its entry in devcontainer.json. Verifies: DEV-review-reads-mutants-on-instruction
#
# Each case serves a fake release archive from a directory under $work through
# CARGO_MUTANTS_BASE_URL, and puts stand-ins of uname and cargo first on PATH, so no case reaches
# the network or builds anything. A copy of the script whose checksum is that of the fake archive
# installs it; the script itself refuses it. No job of CI runs the download of the real archive or
# the build: the creation of the Dev Container does.
#
# Inputs: .devcontainer/install-cargo-mutants.sh .devcontainer/devcontainer.json scripts/lib/ .agents/lib/
#
# Usage:
#     scripts/test-install-cargo-mutants.sh
# Exit code 0 when every case passes, 1 otherwise.

# The assertions run through check, which ShellCheck cannot follow.
# shellcheck disable=SC2317,SC2329
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"

SCRIPT="$ROOT/.devcontainer/install-cargo-mutants.sh"
CONFIG="$ROOT/.devcontainer/devcontainer.json"
version="$(bash "$SCRIPT" --version)"

# machine <name> <system> <machine> — a directory whose uname answers so, whatever the host.
machine() {
  mkdir -p "$work/$1"
  # shellcheck disable=SC2016 # the stand-in's own arguments, expanded when it runs
  printf '#!/bin/sh\ncase "$1" in -m) echo %s ;; *) echo %s ;; esac\n' "$3" "$2" \
    > "$work/$1/uname"
  chmod +x "$work/$1/uname"
}
machine x86 Linux x86_64
machine arm Linux aarch64
machine darwin Darwin x86_64

# A fake release: an archive of the layout the real one has, holding a cargo-mutants that prints
# its version as the real one does.
mkdir -p "$work/release/v$version" "$work/pack"
# shellcheck disable=SC2016 # the stand-in's own arguments, expanded when it runs
printf '#!/bin/sh\n[ "$*" = "mutants --version" ] && echo "cargo-mutants %s"\n' "$version" \
  > "$work/pack/cargo-mutants"
chmod +x "$work/pack/cargo-mutants"
archive="$work/release/v$version/cargo-mutants-x86_64-unknown-linux-gnu.tar.gz"
tar -czf "$archive" -C "$work/pack" cargo-mutants
fake_sha="$(sha256sum "$archive")"
fake_sha="${fake_sha%% *}"

# The script with the fake archive's checksum in place of the pinned one.
sed -E "s/^(SHA256_x86_64)=.*/\1=$fake_sha/" "$SCRIPT" > "$work/trusting.sh"

# Stand-ins of cargo: one that installs the fake binary under its --root, one that fails to build.
# Each records its arguments, and the first the directory it ran in.
mkdir -p "$work/cargo-ok" "$work/cargo-fails"
cat > "$work/cargo-ok/cargo" <<STUB
#!/bin/sh
echo "\$*" >> "$work/cargo.log"
pwd > "$work/cargo.pwd"
while [ \$# -gt 0 ]; do [ "\$1" = --root ] && root="\$2"; shift; done
mkdir -p "\$root/bin" && cp "$work/pack/cargo-mutants" "\$root/bin/"
STUB
printf '#!/bin/sh\nexit 101\n' > "$work/cargo-fails/cargo"
chmod +x "$work"/cargo-*/cargo

# run <machine> <cargo dir> <script> <arguments...> — run it there against the fake release; sets
# output and status.
run() {
  local path="$work/$1:$work/$2"
  shift 2
  output="$(PATH="$path:$PATH" CARGO_MUTANTS_BASE_URL="${release:-file://$work/release}" \
    bash "$@" 2>&1)"
  status=$?
}
status_is() { [[ "$status" == "$1" ]]; }
output_has() { [[ "$output" == *"$1"* ]]; }
absent() { [[ ! -e "$1" ]]; }
reports_version() { [[ "$("$1" mutants --version)" == "cargo-mutants $version" ]]; }

run x86 cargo-ok "$SCRIPT" "$work/refused"
check "an archive with another checksum exits 1" status_is 1
check "the refusal names the pinned checksum" output_has "not the pinned"
check "a refused archive installs nothing" absent "$work/refused"

run x86 cargo-ok "$work/trusting.sh" "$work/installed"
check "an archive with the pinned checksum installs" status_is 0
check "the installed cargo-mutants is the pinned version" \
  reports_version "$work/installed/cargo-mutants"
check "where the release has an archive, nothing is built" absent "$work/cargo.log"

release="file://$work/no-release" run x86 cargo-ok "$work/trusting.sh" "$work/missing"
check "a failed download exits 1" status_is 1
check "the failure names the download" output_has "could not download"
check "a failed download installs nothing" absent "$work/missing"

run arm cargo-ok "$SCRIPT" "$work/built"
asked() {
  [[ "$(wc -l < "$work/cargo.log")" -eq 1 ]] \
    && grep -qE "^install --locked --root [^ ]+ cargo-mutants@${version//./\\.}\$" "$work/cargo.log"
}
check "on a machine without an archive it installs" status_is 0
check "it asks cargo for 'install --locked' at the pinned version" asked
check "the cargo-mutants it built is installed" reports_version "$work/built/cargo-mutants"
built_outside() { [[ "$(cat "$work/cargo.pwd")/" != "$ROOT"/* ]]; }
check "it builds outside the repository, so rustup installs no pinned toolchain" built_outside

run arm cargo-fails "$SCRIPT" "$work/unbuilt"
check "a failed build exits 1" status_is 1
check "the failure names the machine" output_has "'aarch64'"
check "a failed build installs nothing" absent "$work/unbuilt"

# The release is a missing one, so that a refusal that regressed reaches no network.
release="file://$work/no-release" run darwin cargo-ok "$SCRIPT" "$work/darwin-dir"
check "on macOS it exits 2" status_is 2
check "it names the system" output_has "'Darwin'"
check "it names the command that installs the pinned version there" \
  output_has "cargo install --locked cargo-mutants@$version"
check "it installs nothing there" absent "$work/darwin-dir"

run x86 cargo-ok "$work/trusting.sh" "$work/none" extra
check "a second directory is refused" status_is 2
run x86 cargo-ok "$SCRIPT"
check "no directory is refused" status_is 2
run x86 cargo-ok "$SCRIPT" --frobnicate
check "an unknown option is refused" status_is 2

run x86 installed "$SCRIPT" --verify
check "the pinned version on PATH verifies" status_is 0
mkdir -p "$work/other"
printf '#!/bin/sh\necho "cargo-mutants 0.0.1"\n' > "$work/other/cargo-mutants"
chmod +x "$work/other/cargo-mutants"
run x86 other "$SCRIPT" --verify
check "another version on PATH fails" status_is 1
check "the failure names the version found" output_has "'0.0.1'"
mkdir -p "$work/nobin"
for tool in sed bash; do ln -s "$(command -v "$tool")" "$work/nobin/$tool"; done
output="$(PATH="$work/nobin" bash "$SCRIPT" --verify 2>&1)"
status=$?
check "no cargo-mutants on PATH fails" status_is 1
check "the failure says it is absent" output_has "'absent'"

# The entry of the Dev Container: the one uncommented line of postCreateCommand that names the
# installer, and the command it holds, run where the installer is a stand-in.
entries="$(sed -n '/^  "postCreateCommand": {/,/^  }/p' "$CONFIG" \
  | grep -v '^[[:space:]]*//' | grep -F install-cargo-mutants.sh)"
entry_re='^    "cargo-mutants": "(bash \.devcontainer/install-cargo-mutants\.sh [^"]*)",?$'
command=""
[[ "$entries" =~ $entry_re ]] && command="${BASH_REMATCH[1]}"
own_entry() { [[ -n "$command" && "$command" != *install-cargo-llvm-cov* ]]; }
check "the container runs the installer as an entry of its own in postCreateCommand" own_entry
# entry <exit code of the install> <exit code of --verify> — run the command so.
entry() {
  mkdir -p "$work/container/.devcontainer"
  # shellcheck disable=SC2016 # the stand-in's own arguments, expanded when it runs
  printf 'echo "$1" >> "%s"\n[ "$1" = --verify ] && exit %s\nexit %s\n' \
    "$work/entry.log" "$2" "$1" > "$work/container/.devcontainer/install-cargo-mutants.sh"
  rm -f "$work/entry.log"
  output="$(cd "$work/container" && sh -c "${command:-exit 9}" 2>&1)"
  status=$?
}
ran() { [[ "$(tr '\n' ' ' < "$work/entry.log")" == "$1 " ]]; }
entry 0 0
check "the entry installs and verifies" ran "/usr/local/bin --verify"
silent() { [[ -z "$output" ]]; }
check "an entry that installed says nothing more" silent
entry 1 0
check "a failed install leaves the creation to pass" status_is 0
check "it says what stays missing" output_has "scripts/sensor-surviving-mutants.sh exits 2"
entry 0 1
check "a failed verify leaves the creation to pass" status_is 0

summary "cargo-mutants install self-test"
