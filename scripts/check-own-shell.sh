#!/usr/bin/env bash
#
# ShellCheck on every shell script of the repository, as scripts/check-shell.sh of template
# release v0.14.5 ran it: every '*.sh' file git does not ignore, tracked or not, the git hooks
# under .githooks/ but their blob list, and the reference shims under shims/, which carry no
# ending. A table [[check]] of nuc.toml takes no pattern, so this script lists the files and the
# list never falls behind a new script. The rest of that script's lint, such as its refusal of
# 'sed -i', has no port yet (nuc-tools#218).
#
# Usage:
#     scripts/check-own-shell.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-own-shell.sh passes fixtures.
# Exit code 0 when ShellCheck passes every file, 1 otherwise, 2 when git cannot list the files,
# ShellCheck is missing, or on an argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-own-shell.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

if ! command -v shellcheck > /dev/null; then
  echo "Own ShellCheck: shellcheck is not on PATH; .devcontainer/install-shellcheck.sh installs it" >&2
  exit 2
fi
if ! listed="$(git -C "$ROOT" ls-files --cached --others --exclude-standard -- \
    '*.sh' '.githooks/*' 'shims/*' ':!.githooks/*.blobs')"; then
  echo "Own ShellCheck: git cannot list the files of $ROOT" >&2
  exit 2
fi
files=()
while IFS= read -r f; do
  [[ -n "$f" && -f "$ROOT/$f" ]] && files+=("$f")
done <<< "$listed"

if ((${#files[@]} == 0)); then
  echo "Own ShellCheck passed (no shell script)."
  exit 0
fi
if ! out="$(cd "$ROOT" && shellcheck -x "${files[@]}" 2>&1)"; then
  echo "Own ShellCheck FAILED:" >&2
  printf '%s\n' "$out" >&2
  exit 1
fi
echo "Own ShellCheck passed (${#files[@]} files)."
exit 0
