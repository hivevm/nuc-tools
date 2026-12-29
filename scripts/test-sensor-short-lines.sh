#!/usr/bin/env bash
#
# Self-test of scripts/sensor-short-lines.sh.
#
# Each case of scripts/fixtures/sensor-short-lines.txt builds a throwaway git repository under a
# temporary directory: its base commit on main holds the case's file as main holds it, where it
# holds one, and the index and the working tree hold the file as the change leaves it. The sensor
# runs on it, and the lines it names in the file are the case's, no more and no fewer. The cases of
# its own name the base that does not resolve, the argument it does not read, the change that adds
# nothing, and a file git does not track.
#
# Verifies: OPS-short-lines-sensor-in-toml NUC-checks-run-by-nuc
# Inputs: scripts/sensor-short-lines.sh scripts/fixtures/sensor-short-lines.txt scripts/lib/ .agents/lib/
#
# Usage:
#     scripts/test-sensor-short-lines.sh
# Exit code 0 when every case passes, 1 otherwise.

# shellcheck disable=SC2317,SC2329,SC2059 # check runs the assertions; a case's file is a format
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
SENSOR="$ROOT/scripts/sensor-short-lines.sh"
TABLE="$ROOT/scripts/fixtures/sensor-short-lines.txt"

# commit <dir> <message> — stage everything and commit with a fixed identity.
commit() {
  fixture "$1"
  git -C "${1:?}" add -A
  git -C "${1:?}" -c user.name=fixture -c user.email=fixture@example.invalid commit -q --allow-empty -m "$2"
}

# repo <name> — a repository whose base commit on main holds README.md, printed as its path. The
# work goes on the branch 'feature'.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir"
  git -C "${dir:?}" init -q -b main
  printf '# Fixture\n' > "$dir/README.md"
  commit "$dir" "base"
  git -C "${dir:?}" switch -q -c feature
  echo "$dir"
}

# words <format> — the format with each '~N' replaced by a word of N letters.
words() {
  local text="$1" word
  while [[ "$text" =~ ~([0-9]+) ]]; do
    printf -v word '%*s' "${BASH_REMATCH[1]}" ''
    text="${text/"${BASH_REMATCH[0]}"/${word// /x}}"
  done
  printf '%s' "$text"
}

# write <dir> <file> <format> — write the file of a case into the repository.
write() {
  mkdir -p "$(dirname "$1/$2")"
  printf -- "$(words "$3")" > "$1/$2"
}

# sense <dir> <arguments...> — run the sensor on the repository; sets output and status.
sense() {
  local dir="$1"
  shift
  fixture "$dir"
  output="$(bash "$SENSOR" --root "$dir" "$@" 2>&1)"
  status=$?
}

# named <file> — the line numbers the output names in the file, comma-separated, or '-'.
named() {
  local lines
  lines="$(sed -n "s|^  - $1:\([0-9]*\)\$|\1|p" <<< "$output" | paste -sd, -)"
  echo "${lines:--}"
}

# --- the table -------------------------------------------------------------------------------

n=0
row='^[-0-9,]+ \| '
while IFS= read -r line; do
  table_row "$line" "$row" || continue
  n=$((n + 1))
  line="${line//\\|/$'\x1f'}"
  IFS='|' read -r want name file base change <<< "${line// | /|}"
  base="${base//$'\x1f'/|}" change="${change//$'\x1f'/|}"
  dir="$(repo "case-$n")"
  if [[ "$base" != - ]]; then
    write "$dir" "$file" "$base"
    commit "$dir" "main's file"
    git -C "$dir" branch -q -f main HEAD
  fi
  write "$dir" "$file" "$change"
  git -C "$dir" add -A
  sense "$dir"
  if [[ "$status" == 0 && "$(named "$file")" == "$want" ]]; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: $name (expected $want, exit $status)" >&2
    while IFS= read -r line; do printf '    %s\n' "$line"; done <<< "$output" >&2
  fi
done < "$TABLE"
check "the table holds cases" test "$n" -gt 30

# --- cases of its own ------------------------------------------------------------------------

dir="$(repo quiet)"
sense "$dir"
check "a change that adds nothing exits 0" test "$status" = 0
check "a change that adds nothing names no line" \
  output_holds "$output" "no line the change adds ends before a word that fits."

dir="$(repo committed)"
write "$dir" a.md '~40\nword\n'
commit "$dir" "the change"
sense "$dir"
check "a line the branch commits is named" test "$(named a.md)" = 1
check "the header names the base and the count" output_holds "$output" "line(s) the change adds"

dir="$(repo untracked)"
write "$dir" a.md '~40\nword\n'
sense "$dir"
check "a file git does not track is not read" test "$(named a.md)" = -

dir="$(repo unresolved)"
sense "$dir" no-such-base
check "a base that does not resolve exits 2" test "$status" = 2

sense "$dir" a b
check "an argument it does not read exits 2" test "$status" = 2

summary "Short lines sensor self-test"
