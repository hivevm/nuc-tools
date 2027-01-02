#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-review-binding.sh. Verifies: NUC-main-only-via-pr §8
#
# Each case builds a fixture root under a temporary directory whose .github/workflows/checks.yml
# hands the range as the gate step of this repository does, puts a stand-in of nuc first on the
# PATH, which writes the arguments it got and exits as the case asks, and runs the check with the
# variables of one kind of run. It asserts the exit code, a needle of the output, and whether the
# stand-in ran and with which arguments. The sensor itself is nuc's, tested where nuc is built.
#
# Inputs: .github/scripts/check-review-binding.sh scripts/lib/ .agents/lib/
#
# Usage:
#     .github/scripts/test-check-review-binding.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/selftest.sh"
CHECK="$ROOT/.github/scripts/check-review-binding.sh"

# The stand-in of nuc: it writes its arguments, one line, to the file STAND_IN_LOG names, and
# exits with STAND_IN_EXIT, 0 by default.
bin="$work/bin"
mkdir -p "$bin"
cat > "$bin/nuc" <<'EOF'
#!/usr/bin/env bash
echo "stand-in sensor report"
printf '%s\n' "$*" > "$STAND_IN_LOG"
exit "${STAND_IN_EXIT:-0}"
EOF
chmod +x "$bin/nuc"

# root <dir> [drop] — write a fixture root whose checks.yml hands the range; the line whose key is
# drop is left out.
# shellcheck disable=SC2016 # the expressions are the workflow's
root() {
  local dir="$1" drop="${2:-}" line
  mkdir -p "$dir/.github/workflows"
  {
    echo 'jobs:'
    echo '  checks:'
    echo '    steps:'
    echo '      # INTO: ${{ github.base_ref }} in a comment counts for nothing.'
    echo '      - name: Run the checks'
    echo '        env:'
    for line in 'INTO: ${{ github.base_ref }}' \
      'BASE: ${{ github.event.pull_request.base.sha }}' \
      'HEAD_SHA: ${{ github.event.pull_request.head.sha }}' \
      'AUTHOR: ${{ github.event.pull_request.user.login }}'; do
      [[ -n "$drop" && "$line" == "$drop:"* ]] || echo "          $line"
    done
  } > "$dir/.github/workflows/checks.yml"
}

# expect <pass|fail> <name> <dir> <needle> <ran> [VAR=value...] — run the check in a clean
# environment with the stand-in first on the PATH and the variables given; its output must contain
# the needle, and the stand-in must have got the arguments ran names, or not run where ran is '-'.
expect() {
  local want="$1" name="$2" dir="$3" needle="$4" ran="$5" out rc got="-"
  shift 5
  local log="$work/log"
  rm -f "$log"
  out="$(env -u INTO -u BASE -u HEAD_SHA -u AUTHOR -u GITHUB_EVENT_NAME PATH="$bin:$PATH" \
    STAND_IN_LOG="$log" "$@" bash "$CHECK" --root "$dir" 2>&1)"; rc=$?
  [[ -f "$log" ]] && got="$(cat "$log")"
  if [[ ( "$want" == pass && $rc -eq 0 || "$want" == fail && $rc -ne 0 ) \
    && "$out" == *"$needle"* && "$got" == "$ran" ]]; then
    passed=$((passed + 1))
    return
  fi
  failed=$((failed + 1))
  echo "FAIL: $name (expected $want with \"$needle\" and the stand-in run as '$ran'; exit $rc, run as '$got')" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
}

d="$work/handed"
root "$d"
ran="sense review-binding --require b0 h0"

expect pass "a local run has no pull request" "$d" "no pull request into main" -
expect pass "a push to main has no pull request" "$d" "no pull request into main" - \
  GITHUB_EVENT_NAME=push INTO= BASE= HEAD_SHA=
expect pass "a pull request into a feat/ branch is not judged" "$d" "INTO='feat/x'" - \
  GITHUB_EVENT_NAME=pull_request INTO=feat/x BASE=b0 HEAD_SHA=h0
expect pass "a pull request into main whose hand-off binds passes" "$d" "stand-in sensor report" \
  "$ran" GITHUB_EVENT_NAME=pull_request INTO=main BASE=b0 HEAD_SHA=h0
expect fail "a pull request into main whose hand-off binds not fails as the sensor" "$d" \
  "stand-in sensor report" "$ran" GITHUB_EVENT_NAME=pull_request INTO=main BASE=b0 HEAD_SHA=h0 \
  STAND_IN_EXIT=1
expect pass "a pull request of Dependabot into main is not judged" "$d" "of Dependabot" - \
  GITHUB_EVENT_NAME=pull_request INTO=main BASE=b0 HEAD_SHA=h0 'AUTHOR=dependabot[bot]'
expect pass "a pull request of another author into main is judged" "$d" "stand-in sensor report" \
  "$ran" GITHUB_EVENT_NAME=pull_request INTO=main BASE=b0 HEAD_SHA=h0 AUTHOR=dependabot
expect fail "a pull request into main without its head cannot be decided" "$d" \
  "without BASE or HEAD_SHA" - GITHUB_EVENT_NAME=pull_request INTO=main BASE=b0 HEAD_SHA=
expect fail "a pull request into main without its base cannot be decided" "$d" \
  "without BASE or HEAD_SHA" - INTO=main HEAD_SHA=h0
expect fail "a pull_request run whose step hands no INTO fails" "$d" "hands no range" - \
  GITHUB_EVENT_NAME=pull_request

for key in INTO BASE HEAD_SHA AUTHOR; do
  d="$work/no-$key"
  root "$d" "$key"
  expect fail "a gate step that hands no $key fails on every run" "$d" "no line '$key: " -
done

d="$work/no-workflow"
mkdir -p "$d"
expect fail "a tree without checks.yml fails" "$d" "not found" -

expect fail "a root that does not exist" "$work/missing" "is not a directory" -

out="$(bash "$CHECK" --verbose 2>&1)"; rc=$?
if ((rc == 2)) && [[ "$out" == *"unknown argument '--verbose'"* ]]; then
  passed=$((passed + 1))
else
  failed=$((failed + 1))
  echo "FAIL: an argument the check does not read (exit $rc)" >&2
fi

summary "Review binding check self-test"
