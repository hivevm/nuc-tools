#!/usr/bin/env bash
#
# The decided form of the action references, a commit SHA with its version comment, as a check:
# 'nuc sense action-refs --require sha', the port of the template's sensor, run at the root. The
# sensor nuc gate runs reports and fails nothing; this one fails on another form.
# Verifies: SEC-action-shas-checked-by-nuc
#
# A table [[check]] of nuc.toml runs it. Usage:
#     .github/scripts/check-action-refs.sh [--root <dir>]
# The root defaults to this repository; the self-test passes fixtures. Exit code as the sensor's: 0
# when every reference has the form, 1 otherwise, 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

cd "$ROOT" || exit 2
exec nuc sense action-refs --require sha
