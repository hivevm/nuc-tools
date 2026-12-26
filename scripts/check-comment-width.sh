#!/usr/bin/env bash
#
# Comment width check for the project's own code.
#
# A comment line is at most 100 columns, as a line of Markdown prose is under the rule
# docs/prose-width of nuc check, so that a diff shows the sentence that changed. Code
# lines are left to the formatters. The check reads every file git tracks or would track, ignored
# files left out, that ends in .rs, .sh, .yml, or .yaml, and fails on a comment line longer than
# 100 columns: a line whose first character after its indentation is '//' in a .rs file, or '#'
# in the others, the shebang of line 1 excepted. Characters are counted, not bytes, so an em dash
# is one column. A line whose text after its marker is one word, such as a link, cannot break and
# passes, and so does the '# Inputs:' line of a self-test, one line as the runner read it and as nuc
# gate reads it for a self-test of its list. The check reads lines, not the language: a line of a
# heredoc or of a string literal that starts with the marker counts as a comment.
#
# A file the template ships and the project carries unchanged is left out, by
# scripts/template.blobs as scripts/lib/template-blobs.sh reads it: a rewrap there is merge work at
# every take-up of a release, and its long lines are a finding about the template.
#
# Pure bash + git. Usage:
#     scripts/check-comment-width.sh [--root <dir>]
# The root defaults to this repository; scripts/test-check-comment-width.sh passes fixtures.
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
usage="scripts/check-comment-width.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

# columns <text> — sets COLUMNS_OF to the characters of the text: its bytes less the UTF-8
# continuation bytes, as nuc check counts them.
columns() {
  local LC_ALL=C cont
  cont="${1//[!$'\x80'-$'\xbf']/}"
  COLUMNS_OF=$((${#1} - ${#cont}))
}

# NUL-separated, so that a name beyond ASCII comes as it is, not quoted by core.quotePath.
if ! listed="$(git -C "$ROOT" ls-files -z --cached --others --exclude-standard \
                 -- '*.rs' '*.sh' '*.yml' '*.yaml' | tr '\0' '\n'; exit "${PIPESTATUS[0]}")"; then
  echo "check-comment-width: git cannot list the files of $ROOT" >&2
  exit 2
fi
files=()
[[ -n "$listed" ]] && mapfile -t files <<< "$listed"

template_left_out "$ROOT" width "${files[@]}"

held=0 skipped=0
for rel in "${files[@]}"; do
  [[ -f "$ROOT/$rel" ]] || continue
  if [[ -v LEFT_OUT["$rel"] ]]; then
    skipped=$((skipped + 1))
    continue
  fi
  held=$((held + 1))
  marker='#'
  [[ "$rel" == *.rs ]] && marker='//'
  n=0
  while IFS= read -r line || [[ -n "$line" ]]; do
    n=$((n + 1))
    ((${#line} > 100)) || continue
    text="${line#"${line%%[![:space:]]*}"}"
    [[ "$text" == "$marker"* ]] || continue
    [[ $n -eq 1 && "$text" == '#!'* ]] && continue
    # nuc gate reads the Inputs of a self-test of its list from its first such line alone.
    [[ "$rel" == *.sh && "$line" == '# Inputs:'* ]] && continue
    columns "$line"
    ((COLUMNS_OF > 100)) || continue
    # The text after the marker, its repeats, and a '!' of a doc comment: one word cannot break.
    body="${text#"${text%%[!/#!]*}"}"
    body="${body#"${body%%[![:space:]]*}"}"
    [[ "$body" == *[[:space:]]* ]] || continue
    add_error "$rel:$n: $COLUMNS_OF columns — wrap the comment at 100 [width/comment:wide]"
  done < "$ROOT/$rel"
done

if ((${#errors[@]})); then
  echo "Comment width check FAILED:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
echo "Comment width check passed ($held files held to 100 columns, $skipped of the template left out) [width/check:passed]"
exit 0
