#!/usr/bin/env bash
#
# Review binding check of a pull request into main (NUC-main-only-via-pr §8).
#
# The review binds a branch while its head keeps the reviewed tree and the reviewed base. A branch
# that stands on another can lose it with no commit of its own: the branch below merges, main
# moves under it, and its merge base with main is no longer the base its hand-off names. The
# review binding sensor then finds no hand-off commit that binds the head, and 'nuc sense
# review-binding --require' exits 1 (API-review-binding-fails-unbound). This check runs that
# sensor on a pull request into main, so that CI fails such a pull request until its branch gets
# a review and a hand-off again.
#
# A declared check takes no range: 'nuc gate' spawns its vector with no variable in it
# (SEC-checks-and-gh-spawned-directly §3, §4). The sensor needs the pull request's own head, not
# the merge commit the checkout of a pull request is: the merge base of that merge with main is
# main itself, which no hand-off names. So this check reads the range from the environment that
# 'nuc gate' passes on (SEC-checks-and-gh-spawned-directly §5), the three variables the gate step
# of .github/workflows/checks.yml hands 'nuc gate --ci':
#
#   INTO      the branch the pull request goes into, github.base_ref;
#   BASE      its base, github.event.pull_request.base.sha;
#   HEAD_SHA  its head, github.event.pull_request.head.sha;
#   AUTHOR    its author, github.event.pull_request.user.login.
#
# 1. Where INTO is main, it runs 'nuc sense review-binding --require "$BASE" "$HEAD_SHA"', the
#    released nuc the gate runs on (SEC-gates-never-run-their-build), and exits as the sensor does.
#    The sensor holds the hand-off to the merge base of the head with BASE, so a base that moved
#    since the branch was cut, and no branch below merged, still binds. An empty BASE or HEAD_SHA
#    fails: a check that cannot decide never passes.
# 2. Where INTO is any other value or unset, there is no pull request into main: a push to main,
#    whose merge holds no hand-off of its own, the weekly run, a run started by hand, a pull
#    request into a feat/ branch, and every local run of 'nuc gate'. It passes and says so.
# 3. Where GITHUB_EVENT_NAME is pull_request and INTO is unset, the step no longer hands the
#    range, and it fails rather than pass every pull request.
# 4. On every run, it holds .github/workflows/checks.yml to the four lines of the gate step's env
#    that set the variables above to those values, each a line of the key and the expression alone,
#    indented as it may be, wherever in the workflow it stands. A workflow that renamed one would
#    have step 1 never run.
# 5. Where AUTHOR is dependabot[bot], the pull request passes before step 1: Dependabot's pull
#    requests carry no hand-off, and no session reviews them, as the maintainer decided on
#    2027-01-02. GitHub reserves that login to the app, so no other author takes the pass.
#
# Pure bash + coreutils/grep. Usage:
#     .github/scripts/check-review-binding.sh [--root <dir>]
# The root defaults to this repository; .github/scripts/test-check-review-binding.sh passes
# fixtures and a stand-in of nuc first on the PATH.
# Exit code 0 when the check passes, 1 otherwise, 2 when the root does not exist or on an argument
# it does not read; the sensor's own exit where it runs.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/check.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/check.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-review-binding.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

WORKFLOW=".github/workflows/checks.yml"
# shellcheck disable=SC2016 # the expressions are the workflow's
HANDED=(
  'INTO: ${{ github.base_ref }}'
  'BASE: ${{ github.event.pull_request.base.sha }}'
  'HEAD_SHA: ${{ github.event.pull_request.head.sha }}'
  'AUTHOR: ${{ github.event.pull_request.user.login }}'
)

# Rule 4: checks.yml holds the lines by which the gate step hands the range under the names this
# check reads; any line of the workflow, not only one of that step, counts.
if [[ -f "$ROOT/$WORKFLOW" ]]; then
  # The workflow's lines but its full-line comments, each without its indentation.
  lines="$(grep -vE '^[[:space:]]*#' "$ROOT/$WORKFLOW" | sed 's/^[[:space:]]*//')"
  for line in "${HANDED[@]}"; do
    grep -qxF -- "$line" <<< "$lines" \
      || add_error "$WORKFLOW: no line '$line' in the env of the gate step — the check would read no pull request"
  done
else
  add_error "$WORKFLOW: not found — no step hands the range of a pull request"
fi

if ((${#errors[@]})); then
  echo "Review binding check: ${#errors[@]} finding(s):" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi

# Rule 3: a pull request whose step hands no target.
if [[ "${GITHUB_EVENT_NAME:-}" == pull_request && -z "${INTO+set}" ]]; then
  echo "Review binding check: a pull_request run without INTO — the gate step hands no range" >&2
  exit 1
fi

# Rule 2: no pull request into main.
if [[ "${INTO:-}" != main ]]; then
  echo "Review binding check passed: no pull request into main to judge (INTO='${INTO:-}')."
  exit 0
fi

# Rule 5: a pull request of Dependabot carries no hand-off, and no session reviews it.
if [[ "${AUTHOR:-}" == 'dependabot[bot]' ]]; then
  echo "Review binding check passed: a pull request of Dependabot is not judged (AUTHOR='$AUTHOR')."
  exit 0
fi

# Rule 1: a pull request into main.
if [[ -z "${BASE:-}" || -z "${HEAD_SHA:-}" ]]; then
  echo "Review binding check: a pull request into main without BASE or HEAD_SHA (BASE='${BASE:-}', HEAD_SHA='${HEAD_SHA:-}') — nothing to decide" >&2
  exit 1
fi
nuc sense review-binding --require "$BASE" "$HEAD_SHA"
