#!/usr/bin/env bash
#
# Self-test of scripts/check-wait-on-substitution.sh.
#
# Each case builds a git repository under a temporary directory — a README that names the template
# release, a file of the template that waits on a process substitution and the list that names its
# blob, and a file of the project that waits for a job — runs the check against it, and asserts the
# exit code and, for a failing case, the key and the data of the finding. The cases stand in
# scripts/fixtures/check-wait-on-substitution.txt, which says its format. The table is read twice,
# the second time against a copy of the check that rewords its messages.
#
# Inputs: scripts/check-wait-on-substitution.sh scripts/lib/ .agents/lib/ scripts/fixtures/check-wait-on-substitution.txt
#
# Usage:
#     scripts/test-check-wait-on-substitution.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
CHECK="$ROOT/scripts/check-wait-on-substitution.sh"
TABLE="$ROOT/scripts/fixtures/check-wait-on-substitution.txt"

# blobs <dir> <release> <path>... — write the list of the template's blobs.
blobs() {
  local dir="$1" release="$2" path
  shift 2
  {
    echo "# Template release $release"
    for path in "$@"; do echo "$(git -C "$dir" hash-object "$path") $path"; done
  } > "$dir/scripts/template.blobs"
}

# repo <name> — a fixture that passes the check, printed as its path.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/scripts"
  git init -q "$dir"
  echo '- **Template release:** v0.11.0' > "$dir/README.md"
  # shellcheck disable=SC2016 # the fixture's own text
  printf '#!/usr/bin/env bash\nmapfile -t a < <(ls)\nwait "$!"\n' > "$dir/scripts/tpl.sh"
  # shellcheck disable=SC2016 # the fixture's own text
  printf '#!/usr/bin/env bash\nsleep 1 &\nwait "$!"\n' > "$dir/scripts/own.sh"
  blobs "$dir" v0.11.0 scripts/tpl.sh
  echo "$dir"
}

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name tree s op arg d path text release out
  local -a args
  while IFS= read -r line; do
    [[ "$line" =~ ^(pass|fail) ]] || continue
    n=$((n + 1))
    IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
    d="$(repo "$1-$n")" release=v0.11.0
    [[ "$tree" != - ]] || tree=""
    while IFS= read -r s; do
      [[ -n "$s" ]] || continue
      read -r op arg <<< "$s"
      read -r -a args <<< "$arg"
      case "$op" in
        rm) rm -f "${d:?}/$arg" ;;
        write)
          path="${arg%% *}" text="${s#write "${arg%% *}" }"
          mkdir -p "$(dirname "$d/$path")" && printf '%s' "${text//\\n/$'\n'}" > "$d/$path" ;;
        blobs) blobs "$d" "$release" "${args[@]}" ;;
        release) release="${args[0]}"; echo "- **Template release:** $release" > "$d/README.md" ;;
        header)
          { printf '%s\n' "$arg"; tail -n +2 "$d/scripts/template.blobs"; } > "$d/blobs.new" \
            && mv "$d/blobs.new" "$d/scripts/template.blobs" ;;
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
sed -E '/\[wait\//s/ (a|its|the|of) / reworded /g' "$CHECK" > "$copy/check-wait-on-substitution.sh"
keyed="$(grep -c '\[wait/' "$CHECK")"
check "a copy of the check rewords each message with a key" \
  test "$keyed" -gt 0 -a "$keyed" -eq "$(grep -c ' reworded .*\[wait/' "$copy/check-wait-on-substitution.sh")"
CHECK="$copy/check-wait-on-substitution.sh"
table_cases reworded
CHECK="$ROOT/scripts/check-wait-on-substitution.sh"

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

summary "Wait-on-substitution self-test"
