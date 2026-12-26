#!/usr/bin/env bash
#
# Check that no script of the project waits on a process substitution.
#
# bash 5.2 now and then answers a wait for a process substitution that succeeded with -1, under
# load: the likely cause of a red run of the parity harness on main (621ee462). A script reads such
# a process's exit status from its output instead, the process printing it as its last record. The
# check reads every file git tracks or would track, ignored files left out, that ends in .sh, and
# fails on a 'wait' whose arguments hold '$!' or '${!}' where the last process the file started
# before it is a process substitution, '<(' or '>(', and not a job behind a single '&'. It reads a
# file's lines in order, each from left to right, its comment lines left out: it reads lines, not
# the language. So a 'wait' on a variable that holds '$!', or one in a function that a substitution
# elsewhere in the file runs before, is not told apart; the review is what holds those. A
# substitution inside a command substitution, which sets no '$!' of the script, still counts as the
# last process started.
#
# A file the template ships and the project carries unchanged is left out, by
# scripts/template.blobs as scripts/lib/template-blobs.sh reads it, and a list that names no
# release, or another release than the README names, fails.
#
# Pure bash + git. Usage:
#     scripts/check-wait-on-substitution.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-wait-on-substitution.sh passes fixtures.
# Exit code 0 when the check passes, 1 otherwise, and 2 on an argument it does not read or a root
# that is no directory.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/check.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/check.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"

# shellcheck source-path=SCRIPTDIR source=lib/template-blobs.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/template-blobs.sh"
usage="scripts/check-wait-on-substitution.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

# NUL-separated, so that a name beyond ASCII comes as it is, not quoted by core.quotePath.
if ! listed="$(git -C "$ROOT" ls-files -z --cached --others --exclude-standard -- '*.sh' \
                 | tr '\0' '\n'; exit "${PIPESTATUS[0]}")"; then
  echo "check-wait-on-substitution: git cannot list the files of $ROOT" >&2
  exit 2
fi
files=()
[[ -n "$listed" ]] && mapfile -t files <<< "$listed"

template_left_out "$ROOT" wait "${files[@]}"

# What sets '$!' and what reads it, leftmost first: a process substitution, a single '&', or a
# 'wait' with its arguments up to the end of its command. The operators that hold an '&' without
# starting a job ('&&', '|&', '>&', '<&', '&>', ';&') are blanked before.
event='(<\(|>\(|&|(^|[^[:alnum:]_-])wait([[:space:]][^;&|)]*)?)'

held=0 skipped=0
for rel in "${files[@]}"; do
  [[ -f "$ROOT/$rel" ]] || continue
  if [[ -v LEFT_OUT["$rel"] ]]; then
    skipped=$((skipped + 1))
    continue
  fi
  held=$((held + 1))
  # The line of the process that last set '$!', and whether it was a substitution.
  started=0 substituted=0
  n=0
  while IFS= read -r line || [[ -n "$line" ]]; do
    n=$((n + 1))
    rest="${line#"${line%%[![:space:]]*}"}"
    [[ "$rest" == '#'* ]] && continue
    rest="${rest//&&/  }" rest="${rest//|&/  }" rest="${rest//>&/  }" rest="${rest//<&/  }"
    rest="${rest//&>/  }" rest="${rest//;&/  }"
    while [[ "$rest" =~ $event ]]; do
      match="${BASH_REMATCH[0]}"
      case "$match" in
        '<(' | '>(') started=$n substituted=1 ;;
        '&') started=$n substituted=0 ;;
        *)
          # shellcheck disable=SC2016 # the text a script holds, not an expansion
          if ((substituted)) && [[ "$match" == *'$!'* || "$match" == *'${!}'* ]]; then
            add_error "$rel:$n: a wait for the process substitution of line $started — read its exit status from its output [wait/substitution:waited]"
          fi
          ;;
      esac
      rest="${rest#*"$match"}"
    done
  done < "$ROOT/$rel"
done

if ((${#errors[@]})); then
  echo "Wait-on-substitution check FAILED:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
echo "Wait-on-substitution check passed ($held files read, $skipped of the template left out) [wait/check:passed]"
exit 0
