#!/usr/bin/env bash
#
# Self-test of scripts/check-git-settings.sh. Verifies: NUC-container-hides-host-daemon
#
# Each case builds a fixture under a temporary directory — a .devcontainer/devcontainer.json whose
# postStartCommand runs the four git settings in one entry — runs the check against it, and
# asserts the exit code and, for a failing case, the key of the finding. The cases stand in
# scripts/fixtures/check-git-settings.txt, which says its format: the baseline and this
# repository's own definition pass, and the settings split across entries or strings fail. The
# table is read twice, the second time against a copy of the check that rewords its messages.
#
# Inputs: scripts/check-git-settings.sh scripts/lib/ .agents/lib/ scripts/fixtures/check-git-settings.txt .devcontainer/devcontainer.json
#
# Usage:
#     scripts/test-check-git-settings.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-git-settings.sh"
TABLE="$ROOT/scripts/fixtures/check-git-settings.txt"
POST='{ "repository": "git config core.hooksPath .githooks && git config merge.ff false && git config pull.ff only && git config merge.adr-index.driver '"'"'.githooks/merge-adr-index %O %A %B %S %X %Y'"'"'" }'

# definition <dir> <post> — write the fixture's devcontainer.json with the value as its
# postStartCommand.
definition() {
  mkdir -p "$1/.devcontainer"
  printf '{\n  "name": "fixture",\n  "postStartCommand": %s\n}\n' "$2" > "$1/.devcontainer/devcontainer.json"
}

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name tree s op arg d out
  while IFS= read -r line; do
    [[ "$line" =~ ^(pass|fail) ]] || continue
    n=$((n + 1))
    IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
    d="$work/$1-$n"
    definition "$d" "$POST"
    [[ "$tree" != - ]] || tree=""
    while IFS= read -r s; do
      [[ -n "$s" ]] || continue
      read -r op arg <<< "$s"
      case "$op" in
        rm) rm -r "${d:?}/$arg" ;;
        post) definition "$d" "${s#post }" ;;
        copy) cp "$ROOT/$arg" "$d/$arg" ;;
        *) echo "fixture table: unknown step '$op'" >&2; exit 1 ;;
      esac
    done <<< "${tree//; /$'\n'}"
    out="$(bash "$CHECK" --root "$d" 2>&1)"
    table_case "$name" "$want" "$needle" "$?" "$out"
  done < "$TABLE"
  ((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }
}
table_cases table

# --- the key decides, not the wording ------------------------------------------------------

copy="$work/reworded/scripts"
mkdir -p "$copy"
cp -R "$ROOT/scripts/lib" "$copy/"
mkdir -p "$copy/../.agents" && cp -R "$ROOT/.agents/lib" "$copy/../.agents/"
sed -E '/\[gitsettings\//s/ (a|is|no|not|the|on|of) / reworded /g' "$CHECK" > "$copy/check-git-settings.sh"
keyed="$(grep -c '\[gitsettings/' "$CHECK")"
check "a copy of the check rewords each message with a key" \
  test "$keyed" -gt 0 -a "$keyed" -eq "$(grep -c ' reworded .*\[gitsettings/' "$copy/check-git-settings.sh")"
CHECK="$copy/check-git-settings.sh"
table_cases reworded
CHECK="$ROOT/scripts/check-git-settings.sh"

# --- arguments -----------------------------------------------------------------------------

# refused <argument...> — the check stops with exit 2 and names the first argument.
# shellcheck disable=SC2317,SC2329 # run by check
refused() {
  local out rc
  out="$(bash "$CHECK" "$@" 2>&1)"; rc=$?
  ((rc == 2)) && [[ "$out" == *"unknown argument '$1'"* ]]
}
check "a root given as a first argument is refused" refused "$work"
check "an argument the check does not read is refused" refused --verbose

summary "Git settings self-test"
