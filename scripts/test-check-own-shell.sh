#!/usr/bin/env bash
#
# Self-test of scripts/check-own-shell.sh.
#
# Each case builds a fixture repository under a temporary directory, runs the check on it, and
# asserts the exit code and, where it fails, the file it names. A clean script passes. A warning
# in a '*.sh' file, in a hook under .githooks/, and in a reference shim under shims/ each fails.
# A script git ignores is not read, and an untracked one is.
#
# Inputs: scripts/check-own-shell.sh .agents/lib/
#
# Usage:
#     scripts/test-check-own-shell.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-own-shell.sh"

CLEAN=$'#!/usr/bin/env bash\nset -u\necho "ok"\n'
# shellcheck disable=SC2016  # the fixture's variable is the fixture's, not this script's
WARNS=$'#!/usr/bin/env bash\nname=$1\necho $name\n'

# repo <name> — a fixture repository with one clean, committed script.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/scripts"
  git init -q "$dir"
  printf '%s' "$CLEAN" > "$dir/scripts/clean.sh"
  git -C "$dir" add -A
  git -C "$dir" -c user.name=t -c user.email=t@example.com commit -qm base
  echo "$dir"
}

# expect <pass|fail> <name> <dir> [needle] — run the check; a needle must stand in its output.
expect() {
  local want="$1" name="$2" dir="$3" needle="${4:-}" out rc
  fixture "$dir"
  out="$(bash "$CHECK" --root "$dir" 2>&1)"; rc=$?
  if [[ "$want" == pass && $rc -eq 0 || "$want" == fail && $rc -eq 1 ]] \
     && [[ -z "$needle" || "$out" == *"$needle"* ]]; then
    passed=$((passed + 1))
    return
  fi
  failed=$((failed + 1))
  echo "FAIL: $name (expected $want${needle:+ with \"$needle\"}, exit $rc)" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
}

d="$(repo clean)"
expect pass "a clean script passes" "$d" "Own ShellCheck passed (1 files)"

d="$(repo script)"
printf '%s' "$WARNS" > "$d/scripts/warns.sh"
expect fail "an untracked script with a warning fails" "$d" "scripts/warns.sh"

d="$(repo hook)"
mkdir -p "$d/.githooks"
printf '%s' "$WARNS" > "$d/.githooks/pre-commit"
printf 'pre-commit 0000\n' > "$d/.githooks/nuc.blobs"
expect fail "a hook with a warning fails" "$d" ".githooks/pre-commit"

d="$(repo blobs)"
mkdir -p "$d/.githooks"
printf '%s' "$CLEAN" > "$d/.githooks/pre-commit"
printf 'release v1.0.0\n%s pre-commit\n' "$(printf '0%.0s' {1..40})" > "$d/.githooks/nuc.blobs"
expect pass "the hooks' blob list is not read as a script" "$d" "Own ShellCheck passed (2 files)"

d="$(repo shim)"
mkdir -p "$d/shims"
printf '%s' "$WARNS" > "$d/shims/pre-push"
expect fail "a reference shim with a warning fails" "$d" "shims/pre-push"

d="$(repo ignored)"
printf 'ignored.sh\n' > "$d/.gitignore"
printf '%s' "$WARNS" > "$d/ignored.sh"
expect pass "a script git ignores is not read" "$d" "Own ShellCheck passed (1 files)"

out="$(bash "$CHECK" --root "$work/clean" extra 2>&1)"; rc=$?
check "an argument it does not read exits 2" test "$rc" -eq 2
check "the refusal names the argument" test "$(grep -c "extra" <<< "$out")" -ge 1

summary "Own ShellCheck self-test"
