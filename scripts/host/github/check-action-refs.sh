#!/usr/bin/env bash
#
# The decided form of the action references, a commit SHA with its version comment, as a check:
# scripts/host/github/sensor-action-refs.sh beside it, with '--require sha'. The sensor's own line
# in scripts/check-all.sh reports and fails nothing; this one fails on another form.
# Verifies: SEC-action-shas-checked-by-nuc
#
# scripts/check-all.sh finds it by its name. Usage:
#     scripts/host/github/check-action-refs.sh [--root <dir>]
# The root defaults to this repository; the self-test passes fixtures. Exit code as the sensor's: 0
# when every reference has the form, 1 otherwise, 2 on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../../lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../lib/root.sh"
SENSOR="$(cd -- "$(dirname "${BASH_SOURCE[0]}")" && pwd)/sensor-action-refs.sh"
usage="scripts/host/github/check-action-refs.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

exec bash "$SENSOR" --root "$ROOT" --require sha
