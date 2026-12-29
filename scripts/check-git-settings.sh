#!/usr/bin/env bash
#
# Git settings check for the Dev Container of this repository (NUC-container-hides-host-daemon §6).
#
# The rule devcontainer/git-settings of nuc holds that the postStartCommand of
# .devcontainer/devcontainer.json runs the four git settings the hooks rely on: 'git config
# core.hooksPath .githooks', 'git config merge.ff false', 'git config pull.ff only', and 'git config
# merge.adr-index.driver' with the driver's command as CONTRIBUTING.md writes it, which in a tree
# without the shim merge-adr-index is 'nuc hook merge-adr-index' (API-index-driver-is-nuc). This
# project holds all four in one JSON string of that value, since the entries of an object run in
# parallel and git locks its config file for each write: a setting can then stay unset. This check
# fails where the value runs all four but no one string of it holds them all, the key
# gitsettings/command:split. That rule is this project's own, carried over from its change to the
# template's check-devcontainer.sh of v0.14.5; no ADR decides it.
#
# The value is read from its key to the next top-level key, whatever its form: a string, an
# array, or an object, with full-line '//' comments dropped. A tree without the definition, or a
# value that lacks a setting, is not judged here: nuc's rule reports the setting absent.
#
# Pure bash + coreutils/awk/grep. Usage:
#     scripts/check-git-settings.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-git-settings.sh passes fixtures.
# Exit code 0 when the check passes, 1 otherwise, and 2 on an argument it does not read or a root
# that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/check.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/check.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-git-settings.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"
CONFIG=".devcontainer/devcontainer.json"

# top_level_value <file> <key> — the text of the value of a top-level key of the object, its
# full-line '//' comments dropped; strings are read with their escapes.
top_level_value() {
  grep -vE '^[[:space:]]*//' "$1" | awk -v want="$2" '
    { text = text $0 "\n" }
    END {
      n = length(text)
      for (i = 1; i <= n; i++) {
        c = substr(text, i, 1)
        if (in_string) {
          if (c == "\\") { s = s c substr(text, i + 1, 1); i++ }
          else if (c == "\"") {
            in_string = 0
            if (is_key) { capture = (s == want); is_key = 0; continue }
          } else s = s c
          if (capture && !is_key) printf "%s", (c == "\\" ? substr(text, i - 1, 2) : c)
          continue
        }
        if (c == "\"") { in_string = 1; s = ""; is_key = (depth == 1 && expect_key); expect_key = 0 }
        else if (c == "{" || c == "[") { depth++; if (depth == 1) expect_key = 1 }
        else if (c == "}" || c == "]") depth--
        else if (c == "," && depth == 1) expect_key = 1
        if (capture && !is_key) printf "%s", c
      }
    }'
}

if [[ ! -f "$ROOT/$CONFIG" ]]; then
  echo "Git settings check passed (the tree has no $CONFIG, nothing to judge) [gitsettings/check:none]"
  exit 0
fi

settings=("core.hooksPath .githooks" "merge.ff false" "pull.ff only"
  "merge.adr-index.driver 'nuc hook merge-adr-index %O %A %B %S %X %Y'")
post="$(top_level_value "$ROOT/$CONFIG" postStartCommand | tr '\t\n' '  ' | tr -s ' ')"
for setting in "${settings[@]}"; do
  if [[ "$post" != *"git config $setting"* ]]; then
    echo "Git settings check passed (postStartCommand lacks 'git config $setting', which the rule devcontainer/git-settings of nuc reports) [gitsettings/check:absent]"
    exit 0
  fi
done

together=0
while IFS= read -r command; do
  held=1
  for setting in "${settings[@]}"; do
    [[ "$command" == *"git config $setting"* ]] || held=0
  done
  ((held)) && together=1
done < <(grep -oE '"([^"\\]|\\.)*"' <<< "$post")
((together)) \
  || add_error "$CONFIG: postStartCommand splits the git settings across entries — the entries of an object run in parallel and race on the lock of .git/config, so a setting can stay unset; run them in one command [gitsettings/command:split]"

if ((${#errors[@]})); then
  echo "Git settings check FAILED:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
echo "Git settings check passed (the four git settings in one command of postStartCommand) [gitsettings/check:passed]"
exit 0
