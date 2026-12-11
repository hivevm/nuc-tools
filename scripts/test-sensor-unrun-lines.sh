#!/usr/bin/env bash
#
# Self-test of scripts/sensor-unrun-lines.sh.
#
# Each case builds a throwaway git repository under a temporary directory whose base commit on
# main holds a Rust source under src/, changes it in the working tree or in a commit on a branch,
# and hands the sensor an lcov report through --lcov, written for the change: one added line a test
# runs, one it does not. The cases of the instrumented run put a stand-in of cargo first on PATH,
# one without cargo-llvm-cov and one whose test run fails, so no case builds or runs a suite.
#
# Verifies: OPS-coverage-names-unrun-lines NUC-checks-are-bash
# Inputs: scripts/sensor-unrun-lines.sh scripts/lib/ .github/workflows/checks.yml
#
# Usage:
#     scripts/test-sensor-unrun-lines.sh
# Exit code 0 when every case passes, 1 otherwise.

# The assertions run through check, which ShellCheck cannot follow.
# shellcheck disable=SC2317,SC2329
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/selftest.sh"
SENSOR="$ROOT/scripts/sensor-unrun-lines.sh"
WORKFLOW="$ROOT/.github/workflows/checks.yml"

# commit <dir> <message> — stage everything and commit with a fixed identity.
commit() {
  fixture "$1"
  git -C "${1:?}" add -A
  git -C "${1:?}" -c user.name=fixture -c user.email=fixture@example.invalid commit -q -m "$2"
}

# repo <name> — a repository whose base commit on main holds src/lib.rs, lines 1 to 3, and
# README.md, printed as its path. The work goes on the branch 'feature'.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/src"
  git -C "${dir:?}" init -q -b main
  printf 'fn a() {\n    old();\n}\n' > "$dir/src/lib.rs"
  printf '# Fixture\n' > "$dir/README.md"
  commit "$dir" "base"
  git -C "${dir:?}" tag base
  git -C "${dir:?}" switch -q -c feature
  echo "$dir"
}

# change <dir> — add lines 4 to 7 to src/lib.rs and tests/a.rs in the working tree.
change() {
  printf 'fn b() {\n    run();\n    unrun();\n}\n' >> "$1/src/lib.rs"
  mkdir -p "$1/tests"
  printf 'fn helper() {}\n' > "$1/tests/a.rs"
}

# lcov <dir> — a report of src/lib.rs by its absolute path: line 2 of the base unrun, line 5 of
# the change run, line 6 unrun; and of tests/a.rs, outside src/, its added line unrun.
lcov() {
  {
    printf 'SF:%s/src/lib.rs\nDA:1,1\nDA:2,0\nDA:4,1\nDA:5,3\nDA:6,0\nend_of_record\n' "$1"
    printf 'SF:%s/tests/a.rs\nDA:1,0\nend_of_record\n' "$1"
  } > "$work/$(basename "$1").lcov"
  echo "$work/$(basename "$1").lcov"
}

# sense <dir> <arguments...> — run the sensor on the repository; sets output and status.
sense() {
  local dir="$1"
  shift
  fixture "$dir"
  output="$(bash "$SENSOR" --root "$dir" "$@" 2>&1)"
  status=$?
}
status_is() { [[ "$status" == "$1" ]]; }
output_has() { [[ "$output" == *"$1"* ]]; }
output_lacks() { [[ "$output" != *"$1"* ]]; }

# --- cases -----------------------------------------------------------------------------------

dir="$(repo worktree)"
change "$dir"
sense "$dir" --lcov "$(lcov "$dir")"
check "an added line no test runs is named" output_has "  - src/lib.rs:6"
check "it is counted alone" output_has ": 1 line(s)"
check "an added line a test runs is not named" output_lacks "src/lib.rs:5"
check "an unrun line the change did not add is not named" output_lacks "src/lib.rs:2"
check "a file outside src/ is not named" output_lacks "tests/a.rs"
check "the sensor exits 0 on what it names" status_is 0

dir="$(repo untracked)"
printf 'fn c() {\n    new();\n}\n' > "$dir/src/new.rs"
printf 'SF:%s/src/new.rs\nDA:1,1\nDA:2,0\nend_of_record\n' "$dir" > "$work/untracked.lcov"
sense "$dir" --lcov "$work/untracked.lcov"
check "an unrun line of a file git does not track yet is named" output_has "  - src/new.rs:2"
check "a run line of it is not named" output_lacks "src/new.rs:1"

dir="$(repo committed)"
change "$dir"
commit "$dir" "change"
sense "$dir" --lcov "$(lcov "$dir")" base
check "against a given base, the committed change is read" output_has "  - src/lib.rs:6"
sense "$dir" --lcov "$(lcov "$dir")" HEAD
check "against a base at the head, nothing is named" output_has "no line the change adds"
check "nothing named exits 0" status_is 0
sense "$dir" --lcov "$(lcov "$dir")"
check "without a base, the change since main is read" output_has "  - src/lib.rs:6"
sense "$dir" --lcov "$(lcov "$dir")" no-such-ref
check "a base that does not resolve exits 2" status_is 2

# The report as cargo-llvm-cov writes it, by the physical path, for a root reached through a link.
dir="$(repo linked)"
change "$dir"
ln -s "$dir" "$work/link"
report="$(lcov "$dir")"
fixture "$dir"
output="$(bash "$SENSOR" --root "$work/link" --lcov "$report" 2>&1)"; status=$?
check "a root reached through a link reads the report by the physical path" \
  output_has "  - src/lib.rs:6"
: > "$work/empty.lcov"
sense "$dir" --lcov "$work/empty.lcov"
check "an empty report exits 2" status_is 2
check "it says the report names no file under src/" output_has "names no file under src/"
sense "$dir" --lcov "$(lcov "$work/elsewhere")"
check "a report of another root exits 2" status_is 2

dir="$(repo unreported)"
change "$dir"
printf 'pub struct Z;\n' > "$dir/src/z.rs"
sense "$dir" --lcov "$(lcov "$dir")"
check "a Rust file the report does not name is named apart" \
  output_has "  - src/z.rs: not in the report"
check "it is counted apart" output_has "1 file(s) the report does not name"
check "a file the report does not name exits 0" status_is 0
printf 'mod z;\n' >> "$dir/src/lib.rs"
printf 'SF:%s/src/other.rs\nDA:1,1\nend_of_record\n' "$dir" > "$work/modules.lcov"
sense "$dir" --lcov "$work/modules.lcov"
check "a file of the base the report does not name is not named" output_lacks "src/lib.rs"

# Lines named in their numeric order, and a file whose name holds a space.
dir="$(repo ordered)"
printf 'fn b() {\n' >> "$dir/src/lib.rs"
for i in 5 6 7 8 9 10; do printf '    l%s();\n' "$i" >> "$dir/src/lib.rs"; done
printf '}\n' >> "$dir/src/lib.rs"
printf 'fn s() {\n    s();\n}\n' > "$dir/src/a b.rs"
git -C "$dir" add "src/a b.rs"
{
  printf 'SF:%s/src/lib.rs\nDA:6,0\nDA:10,0\nend_of_record\n' "$dir"
  printf 'SF:%s/src/a b.rs\nDA:2,0\nend_of_record\n' "$dir"
} > "$work/ordered.lcov"
sense "$dir" --lcov "$work/ordered.lcov"
in_order() { [[ "$output" == *"src/lib.rs:6"*"src/lib.rs:10"* ]]; }
check "the lines of a file are named in their numeric order" in_order
check "a file whose name holds a space is named" output_has "  - src/a b.rs:2"

sense "$dir" --lcov "$work/no-such.lcov"
check "a report that cannot be read exits 2" status_is 2
sense "$dir" --lcov
check "--lcov without a file exits 2" status_is 2
sense "$dir" --frobnicate
check "an unknown option exits 2" status_is 2
sense "$dir" base extra
check "a second base exits 2" status_is 2

# Stand-ins of cargo: one that has no llvm-cov subcommand, one whose instrumented run fails.
mkdir -p "$work/no-llvm-cov" "$work/red-run"
printf '#!/bin/sh\necho "error: no such command: llvm-cov" >&2\nexit 101\n' \
  > "$work/no-llvm-cov/cargo"
cat > "$work/red-run/cargo" <<EOF
#!/bin/sh
[ "\$2" = "--version" ] && { echo "cargo-llvm-cov 0.9.4"; exit 0; }
echo "\$*" > "$work/red-run.args"
echo "test the_fixture_case ... FAILED"
exit 101
EOF
chmod +x "$work/no-llvm-cov/cargo" "$work/red-run/cargo"
dir="$(repo instrumented)"
change "$dir"
fixture "$dir"
output="$(PATH="$work/no-llvm-cov:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "without cargo-llvm-cov the sensor exits 2" status_is 2
check "it names the installer" output_has ".devcontainer/install-cargo-llvm-cov.sh"
check "it names the installation outside Linux" \
  output_has "rustup component add llvm-tools-preview"
output="$(PATH="$work/red-run:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "a failed instrumented run exits 2" status_is 2
check "it names the failed run" output_has "instrumented test run failed"
check "it shows the run's last lines" output_has "the_fixture_case ... FAILED"
check "it names no line then" output_lacks "  - src/"
runs_locked() { grep -qw -- --locked "$work/red-run.args"; }
check "the instrumented run takes the lock as it stands" runs_locked

# A change that adds no line under src/: the tool and the component are still required, and no
# suite runs. Stand-ins of rustup: one that lists llvm-tools, one that lists none.
mkdir -p "$work/tools" "$work/no-tools"
printf '#!/bin/sh\necho llvm-tools-x86_64-unknown-linux-gnu\n' > "$work/tools/rustup"
printf '#!/bin/sh\nexit 0\n' > "$work/no-tools/rustup"
chmod +x "$work/tools/rustup" "$work/no-tools/rustup"
dir="$(repo outside-src)"
printf '# Changed\n' >> "$dir/README.md"
fixture "$dir"
rm -f "$work/red-run.args"
output="$(PATH="$work/red-run:$work/tools:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "a change outside src/ exits 0 past a failing run" status_is 0
check "it says that the change adds no line under src/" \
  output_has "the change adds no line under src/, so no suite runs"
no_run() { [[ ! -e "$work/red-run.args" ]]; }
check "it runs no suite" no_run
output="$(PATH="$work/no-llvm-cov:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "a change outside src/ without cargo-llvm-cov exits 2" status_is 2
check "it names the installer there too" output_has ".devcontainer/install-cargo-llvm-cov.sh"
output="$(PATH="$work/red-run:$work/no-tools:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "a change outside src/ without llvm-tools exits 2" status_is 2
check "it names the component" output_has "rustup component add llvm-tools-preview"
check "it runs no suite there either" no_run
dir="$(repo untracked-only)"
printf 'fn c() {\n    new();\n}\n' > "$dir/src/new.rs"
fixture "$dir"
output="$(PATH="$work/red-run:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"; status=$?
check "a file under src/ git does not track yet runs the suite" status_is 2
check "its run is the failed one" output_has "instrumented test run failed"

# The line of the first step that runs or installs <needle> in the workflow.
step_line() { grep -nF -- "$1" "$WORKFLOW" | head -n 1 | cut -d: -f1; }
installs_before_sensor() {
  local install verify sensor
  # shellcheck disable=SC2016 # the variable is the workflow's, not the shell's
  install="$(step_line 'install-cargo-llvm-cov.sh "$RUNNER_TEMP')"
  verify="$(step_line 'install-cargo-llvm-cov.sh --verify')"
  sensor="$(step_line 'scripts/sensor-unrun-lines.sh')"
  [[ -n "$install" && -n "$verify" && -n "$sensor" ]] \
    && ((install < verify && verify < sensor))
}
check "the sensors job installs and verifies cargo-llvm-cov before the sensor" \
  installs_before_sensor

summary "Unrun lines sensor self-test"
