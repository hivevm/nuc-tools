#!/usr/bin/env bash
#
# Sensor: surviving mutants (DEV-mutants-sensor-runs-on-instruction).
#
# Names each mutant of the lines a change adds under src/ that survives the tests, as
# cargo-mutants names it, and counts them. It reports and never fails on what it names: some
# mutants change nothing the program does, and no test can catch them. Caught mutants, mutants
# that do not build, and timeouts it counts and does not name, and it says so where none was caught
# and none survived, since the tests then decided nothing. The session that wrote the change judges
# each survivor before its review, and the reviewer reads the report.
#
# The change is the diff from a base to the working tree, files git does not track yet included.
# Without a base, the merge base of HEAD with origin/main (else main) is used; without a main
# there is nothing to compare, and the sensor says so and exits 0. Beside the lines a diff adds,
# cargo-mutants mutates those next to a line it removes. A change that touches nothing under src/
# runs nothing: the sensor says so and exits 0, once it has found cargo-mutants.
#
# It costs about one run of the tests per mutant, so the review skill names it as a step and no
# gate runs it. cargo-mutants' copies, its build, and its output stand under target/mutants/, and
# a second run at once is refused. The tests run in a copy that holds the repository's .git and
# nothing git ignores, with the system's temporary directory, not the one the copies lie in.
#
# Bash + git, plus cargo-mutants, installed by .devcontainer/install-cargo-mutants.sh. Usage:
#     scripts/sensor-surviving-mutants.sh [--root <dir>] [base]
# It reads the repository it lives in, as the checks do; --root names another, as its self-test
# does with each fixture. Exit code 0 whatever it names, and 2, with the cause and nothing
# reported, where cargo-mutants is missing, the change cannot be read or written down, the tests
# fail without a mutant, cargo-mutants fails otherwise, another run holds the lock, a base does not
# resolve, or an argument is not read (Q-1). On HUP, INT, and TERM it ends cargo-mutants first, then
# exits 129, 130, or 143.
#
# Self-test: scripts/test-sensor-surviving-mutants.sh

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/sensor-surviving-mutants.sh [--root <dir>] [base]"
name="Surviving mutants sensor"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 1 "${ARGS[@]}"
resolve_change "$name" "${ARGS[0]:-}" || exit 0
base="$CHANGE_BASE"
change="$(git rev-parse --short "$base")..working tree"

if ! cargo mutants --version >/dev/null 2>&1; then
  echo "$name: cargo-mutants is not installed, so no mutant is decided — on Linux, install it with .devcontainer/install-cargo-mutants.sh <dir>; elsewhere, with 'cargo install --locked' at the version its '--version' prints (DEV-mutants-sensor-runs-on-instruction)." >&2
  exit 2
fi

# refuse <cause> [<file>] — exit 2 with the cause, and the last lines of the file.
refuse() {
  echo "$name: $1, so no mutant is decided${2:+; its last lines:}" >&2
  [[ -z "${2:-}" ]] || tail -n 20 "$2" | sed 's/^/    /' >&2
  exit 2
}

tmp="$(mktemp -d)" || refuse "no temporary directory could be made"
trap 'rm -rf "$tmp"' EXIT

# print_change — the diff of the change under src/, fails where any part of it could not be read
# or written. The prefixes are the ones cargo-mutants strips, and the other options leave nothing
# to the user's configuration or the repository's attributes.
print_change() {
  local file
  local -a ends diff=(git -c core.quotePath=false diff -U3 --text --no-color --no-ext-diff
    --no-textconv --src-prefix=a/ --dst-prefix=b/)
  "${diff[@]}" "$base" -- src || return 1
  git ls-files -z --others --exclude-standard -- src > "$tmp/untracked" 2> "$tmp/unread" || {
    cat "$tmp/unread" >&2
    return 1
  }
  # git only warns of a directory it cannot read, and lists nothing of it.
  [[ ! -s "$tmp/unread" ]] || { cat "$tmp/unread" >&2; return 1; }
  while IFS= read -r -d '' file; do
    # With --no-index git exits 1 on a difference, a failed write of it included: cat writes it.
    "${diff[@]}" --no-index -- /dev/null "$file" | cat
    ends=("${PIPESTATUS[@]}")
    ((ends[0] <= 1 && ends[1] == 0)) || return 1
    # git exits 1 as well where the file is gone.
    [[ -e "$file" || -L "$file" ]] || { echo "$file is gone" >&2; return 1; }
  done < "$tmp/untracked"
}
print_change > "$tmp/change.diff" 2> "$tmp/errors" \
  || refuse "the diff of the change could not be taken" "$tmp/errors"
if [[ ! -s "$tmp/change.diff" ]]; then
  echo "$name ($change): the change changes nothing under src/, so no mutant runs."
  exit 0
fi

# .github/scripts/check-gates.sh refuses a path written under the build directory, and
# does not see this one, which is joined from a variable. The rule it holds is that no gate
# runs a build of the working tree (SEC-gates-never-run-their-build §5). This sensor is no gate,
# and it runs nothing from there itself. cargo-mutants builds its copies there and runs their
# tests, for a report that passes or refuses no change.
build="$ROOT/target"
out="$build/mutants"
# cargo-mutants waits for a run that writes the same output, then moves that output away, perhaps
# before this sensor has read it. So the sensor holds a lock of its own and refuses a second run.
# It never takes a lock over: two runs that did so at once would both go on.
lock="$out/run.lock"
mkdir -p "$out" || refuse "$out could not be made"
mkdir "$lock" 2>/dev/null \
  || refuse "$lock is held by another run, or was left by one that was killed — wait for that run to end, or, where none runs, remove it with 'rmdir $lock'"
trap 'rm -rf "$tmp" "$out/copies" "$lock"' EXIT
# stop <exit code> — end cargo-mutants, which ends the tests it runs, and wait for it, so that the
# copies and the lock go only once nothing uses them.
# shellcheck disable=SC2317,SC2329 # run by the traps
stop() {
  local run
  trap '' HUP INT TERM
  run="$(jobs -p)"
  [[ -z "$run" ]] || kill -TERM "$run" 2>/dev/null
  wait
  echo "$name: interrupted, so no mutant is decided." >&2
  exit "$1"
}
trap 'stop 129' HUP
trap 'stop 130' INT
trap 'stop 143' TERM
# cargo-mutants writes no list where the diff holds nothing it mutates: one left by an earlier run
# would be read as this run's.
{ rm -rf "$out/mutants.out" "$out/copies" && mkdir "$out/copies"; } \
  || refuse "the output of an earlier run in $out could not be removed"

# In the background, since bash runs a trap only once a command in the foreground has ended.
env -u CARGO_TARGET_DIR TMPDIR="$out/copies" cargo mutants --in-diff "$tmp/change.diff" \
  --copy-vcs true --gitignore true --output "$out" --jobs 1 --cargo-arg=--locked \
  "--cargo-arg=--config=env.TMPDIR.value=\"${TMPDIR:-/tmp}\"" \
  --cargo-arg=--config=env.TMPDIR.force=true > "$tmp/run.log" 2>&1 &
wait "$!"
code=$?

# listed <name> — sets LISTED to the mutants cargo-mutants wrote to that list, none without it.
listed() {
  LISTED=()
  [[ ! -f "$out/mutants.out/$1.txt" ]] || mapfile -t LISTED < "$out/mutants.out/$1.txt"
}
listed missed; survivors=("${LISTED[@]}")
listed caught; caught="${#LISTED[@]}"
listed unviable; counts="$caught caught, ${#LISTED[@]} not built"
listed timeout; counts+=", ${#LISTED[@]} timed out"
# cargo-mutants exits 0 when no mutant survived or timed out, 2 when one survived, 3 when one
# timed out, whether or not one survived, and 4 when the tests fail in the unmutated tree.
case "$code" in
  0) ;;
  2) ((${#survivors[@]} > 0)) || refuse "cargo-mutants exited 2 and lists no survivor" "$tmp/run.log" ;;
  3) ((${#LISTED[@]} > 0)) || refuse "cargo-mutants exited 3 and lists no timeout" "$tmp/run.log" ;;
  4) refuse "the tests fail without a mutant" "$tmp/run.log" ;;
  *) refuse "cargo-mutants failed with exit code $code" "$tmp/run.log" ;;
esac

if ((${#survivors[@]} > 0)); then
  echo "$name ($change): ${#survivors[@]} mutant(s) of the lines the change adds under src/ that survive the tests, for the session to judge ($counts):"
  printf '  - %s\n' "${survivors[@]}"
elif ((caught > 0)); then
  echo "$name ($change): no mutant of the lines the change adds under src/ survives the tests ($counts)."
else
  echo "$name ($change): no mutant of the lines the change adds under src/ was decided ($counts)."
fi
exit 0
