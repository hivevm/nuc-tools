#!/usr/bin/env bash
#
# Sensor: unrun lines (OPS-coverage-names-unrun-lines).
#
# Names each line a change adds under src/ that no test runs: the lines the diff adds there that
# the lcov report of cargo-llvm-cov counts as run zero times. It runs the test suite instrumented,
# in cargo-llvm-cov's own target directory, and reports and never fails on what it names: a line a
# test runs and asserts nothing on counts as run, and a line only the parity harness reaches reads
# as unrun. The session that wrote the change judges each line before its review.
#
# The change is the diff from a base to the working tree, which is what the instrumented run
# measured. Without a base, the merge base of HEAD with origin/main (else main) is used; CI passes
# the pull request's base. A base of zeros, which a push event reports for a new branch, counts as
# none. A change that adds no line under src/ runs no suite: the sensor says so and exits 0, once
# it has found cargo-llvm-cov installed and rustup lists llvm-tools.
#
# Bash + git + awk, plus cargo-llvm-cov and the component llvm-tools-preview, both installed by
# .devcontainer/install-cargo-llvm-cov.sh. Usage:
#     scripts/sensor-unrun-lines.sh [--root <dir>] [--lcov <file>] [base]
# It reads the repository it lives in, as the checks do; --root names another, as its self-test
# does with each fixture. --lcov reads the given lcov report instead of running the suite, for the
# self-test. Exit code 0 whatever it names, and 2, with the cause and nothing reported, where
# cargo-llvm-cov is missing, the instrumented run fails, a missing llvm-tools-preview included,
# rustup lists no llvm-tools where the change adds no line under src/, the report cannot be read
# or names no file under src/ of the root, a base does not resolve, or an argument is not read
# (Q-1). A Rust file the change adds that the report does not name is named
# apart, its lines undecided.
#
# Self-test: scripts/test-sensor-unrun-lines.sh

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/root.sh"
usage="scripts/sensor-unrun-lines.sh [--root <dir>] [--lcov <file>] [base]"
name="Unrun lines sensor"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"

lcov=""
if [[ "${1:-}" == "--lcov" ]]; then
  (($# >= 2)) || { echo "$name: '--lcov' needs a file — usage: $usage" >&2; exit 2; }
  lcov="$2"
  shift 2
  [[ -f "$lcov" && -r "$lcov" ]] || { echo "$name: '$lcov' is no readable lcov report." >&2; exit 2; }
fi
rest_args "${BASH_SOURCE[0]}" "$usage" 1 "$@"
resolve_change "$name" "${1:-}" || exit 0
base="$CHANGE_BASE"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# The lines the change adds under src/, as '<path>:<line>': those the diff adds to the files git
# tracks, and every line of a file git does not track yet, which the diff leaves out.
{
  git -c core.quotePath=false diff -U0 --no-color --no-ext-diff --no-textconv "$base" -- src \
    | awk '
        /^\+\+\+ / { file = substr($0, 7); sub(/\t$/, "", file); next }
        /^@@/      { match($0, /\+[0-9]+/); line = substr($0, RSTART + 1, RLENGTH - 1) + 0; next }
        /^\+/      { print file ":" line; line++ }
      '
  git -c core.quotePath=false ls-files -z --others --exclude-standard -- src \
    | while IFS= read -r -d '' file; do
        # The name reaches awk by the environment, read and written nowhere else.
        # shellcheck disable=SC2094
        FILE="$file" awk '{ print ENVIRON["FILE"] ":" NR }' < "$file"
      done
} | sort -u > "$tmp/added"
short_base="$(git rev-parse --short "$base")"

if [[ -z "$lcov" ]]; then
  if ! cargo llvm-cov --version >/dev/null 2>&1; then
    echo "$name: cargo-llvm-cov is not installed, so no line is decided — on Linux, install it with .devcontainer/install-cargo-llvm-cov.sh <dir>; elsewhere, by cargo-llvm-cov's own instructions, with 'rustup component add llvm-tools-preview' (OPS-coverage-names-unrun-lines)." >&2
    exit 2
  fi
  # A change that adds no line under src/ leaves the report nothing to decide, so the suite does
  # not run for it. The tool is still required above, and the component the run would need here,
  # where no run shows it missing, so that the absence of either never passes.
  if [[ ! -s "$tmp/added" ]]; then
    if ! grep -q '^llvm-tools' <<<"$(cd "$ROOT" && rustup component list --installed 2>/dev/null)"; then
      echo "$name: rustup lists no llvm-tools for the pinned toolchain, so no line is decided — run 'rustup component add llvm-tools-preview' (OPS-coverage-names-unrun-lines)." >&2
      exit 2
    fi
    echo "$name ($short_base..working tree): the change adds no line under src/, so no suite runs."
    exit 0
  fi
  lcov="$tmp/lcov.info"
  if ! cargo llvm-cov --locked --lcov --output-path "$lcov" >"$tmp/run.log" 2>&1; then
    echo "$name: the instrumented test run failed, so no line is decided; its last lines:" >&2
    tail -n 20 "$tmp/run.log" | sed 's/^/    /' >&2
    exit 2
  fi
fi

# The lines the report counts zero times, as '<path>:<line>', the path relative to the root, and
# the files under src/ it names at all. The report names a file by its absolute path, which
# cargo-llvm-cov resolves through symbolic links, so the root is stripped in both its forms; a
# relative path is read from the root.
ROOT="$ROOT" PHYSICAL="$(pwd -P)" UNRUN="$tmp/unrun" awk -F'[:,]' '
  BEGIN { root = ENVIRON["ROOT"] "/"; physical = ENVIRON["PHYSICAL"] "/"; unrun = ENVIRON["UNRUN"] }
  /^SF:/ {
    file = substr($0, 4)
    if (index(file, root) == 1) file = substr(file, length(root) + 1)
    else if (index(file, physical) == 1) file = substr(file, length(physical) + 1)
    if (file ~ /^src\//) print file
  }
  /^DA:/ && $3 == 0 { print file ":" $2 > unrun }
' "$lcov" | sort -u > "$tmp/reported"
touch "$tmp/unrun"
sort -u -o "$tmp/unrun" "$tmp/unrun"
# A report that names no file under src/ of this root decided nothing about the change (Q-1).
if [[ ! -s "$tmp/reported" ]]; then
  echo "$name: the coverage report names no file under src/ of $ROOT, so no line is decided." >&2
  exit 2
fi

mapfile -t unrun < <(comm -12 "$tmp/added" "$tmp/unrun" | sort -t: -k1,1 -k2,2n)
# A Rust file the change adds, new since the base, that the report does not name: no module reaches
# it, or it holds no code the instrumentation counts. Its lines are not decided, and it is named as
# such. A file the base has already, such as one of module declarations alone, is left out.
unreported=()
while IFS= read -r file; do
  git cat-file -e "$base:$file" 2>/dev/null || unreported+=("$file")
done < <(sed 's/:[0-9]*$//' "$tmp/added" | grep '\.rs$' | sort -u | comm -23 - "$tmp/reported")
if ((${#unrun[@]} + ${#unreported[@]} == 0)); then
  echo "$name ($short_base..working tree): no line the change adds under src/ is unrun."
  exit 0
fi
echo "$name ($short_base..working tree): ${#unrun[@]} line(s) the change adds under src/ that no test runs, ${#unreported[@]} file(s) the report does not name, for the session to judge:"
((${#unrun[@]} == 0)) || printf '  - %s\n' "${unrun[@]}"
((${#unreported[@]} == 0)) || printf '  - %s: not in the report, no line of it decided\n' "${unreported[@]}"
exit 0
