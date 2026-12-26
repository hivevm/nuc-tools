#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-action-refs.sh: it passes a fixture whose references are
# commit SHAs with a version comment, fails one that names a tag, reads the root it is given from
# any directory, and refuses an argument it does not read. The forms themselves are the cases of
# the tests of nuc's port of the sensor. Each fixture is a repository with a nuc.toml, which
# nuc sense reads.
#
# Verifies: SEC-action-shas-checked-by-nuc
# Inputs: .github/scripts/check-action-refs.sh scripts/lib/ .agents/lib/
#
# Usage:
#     .github/scripts/test-check-action-refs.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/selftest.sh"

# repo <name> <reference> — a fixture whose one workflow uses the reference, printed as its path.
repo() {
  mkdir -p "$work/$1/.github/workflows"
  git init -q "$work/$1"
  printf 'minimum = "0.13.0"\nrules = []\n' > "$work/$1/nuc.toml"
  printf 'jobs:\n  checks:\n    steps:\n      - uses: %s\n' "$2" > "$work/$1/.github/workflows/checks.yml"
  echo "$work/$1"
}
# exits <code> <args...> — whether the check, called by a relative path, exits with the code.
# shellcheck disable=SC2317,SC2329 # run through check
exits() {
  local want="$1" rc; shift
  (cd "$ROOT/.github" && bash scripts/check-action-refs.sh "$@" > "$work/out" 2>&1); rc=$?
  ((rc == want))
}
sha="$(repo sha 'actions/checkout@0123456789abcdef0123456789abcdef01234567 # v7.0.1')"
tag="$(repo tag 'actions/checkout@v7')"
check "a commit SHA with its version comment passes" exits 0 --root "$sha"
check "a tag fails" exits 1 --root "$tag"
check "the finding names the reference" grep -qF 'actions/checkout@v7' "$work/out"
check "an unknown argument exits 2" exits 2 --require major-tag

summary "Action references check self-test"
