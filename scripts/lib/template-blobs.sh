# shellcheck shell=bash
# The files the template ships and the project carries unchanged, by scripts/template.blobs, for
# the checks that leave them out: scripts/check-comment-width.sh and
# scripts/check-wait-on-substitution.sh. A change there is merge work at every take-up of a release,
# and what such a check finds in one is a finding about the template.
#
# The list names those files, one '<blob> <path>' a line, under a first line '# Template release
# <version>'; a file is left out while its blob is the one the list names for its path, and held
# once the project changes it. A list whose first line is not that one fails. The version must be
# the one the README's 'Template release' line names, so that a take-up writes the list anew, from
# a clone that carries the template's tags:
#
#     git -C <clone> ls-tree -r <tag> | awk '{print $3, $4}' | grep -E '\.(rs|sh|ya?ml)$'
#
# Without the list, every file is held. Sourced after scripts/lib/check.sh, whose add_error it
# calls.

# template_left_out <root> <rule> <path>... — sets LEFT_OUT[<path>] for each path, relative to the
# root, that is a file the list names with the blob it has. With a rule, such as 'width', it records
# a list that names no release, or another release than the README, as a finding of that rule; with
# '-', it records none, for a check that runs beside the one that does.
template_left_out() {
  local root="$1" rule="$2" list="scripts/template.blobs" line first=1 release="" readme rel i
  shift 2
  # shellcheck disable=SC2034 # read by the check that calls it
  declare -gA LEFT_OUT=()
  local -A template=() blob=()
  local -a named=() hashes=()
  [[ -f "$root/$list" ]] || return 0
  while IFS= read -r line || [[ -n "$line" ]]; do
    if ((first)); then
      first=0
      if [[ "$line" =~ ^#\ Template\ release\ (v[0-9]+\.[0-9]+\.[0-9]+)$ ]]; then
        release="${BASH_REMATCH[1]}"
      elif [[ "$rule" != - ]]; then
        add_error "$list: the first line is not '# Template release <version>', so the list names no release [$rule/blobs:header]"
      fi
    elif [[ "$line" =~ ^([0-9a-f]{40,64})\ (.+)$ ]]; then
      template["${BASH_REMATCH[2]}"]="${BASH_REMATCH[1]}"
    fi
  done < "$root/$list"
  # The first version on the README's first line that labels the Template release, in any form
  # docs/template-release reads: plain, in backticks, or as the text of a link.
  readme="$(grep -m1 -E 'Template release[:*]' "$root/README.md" 2>/dev/null \
    | grep -m1 -oE 'v[0-9]+\.[0-9]+\.[0-9]+' | head -n 1)"
  if [[ "$rule" != - && -n "$release" && "$release" != "$readme" ]]; then
    add_error "$list: the list is of the template release ${release:-none}, the README names ${readme:-none} — write it anew from the release taken up [$rule/blobs:release]"
  fi
  # The blob of each file that the list names, in one call.
  for rel in "$@"; do
    [[ -v template["$rel"] && -f "$root/$rel" ]] && named+=("$rel")
  done
  ((${#named[@]})) || return 0
  mapfile -t hashes < <(cd "$root" && printf '%s\n' "${named[@]}" | git hash-object --stdin-paths)
  for i in "${!named[@]}"; do blob["${named[i]}"]="${hashes[i]}"; done
  for rel in "${named[@]}"; do
    # shellcheck disable=SC2034 # read by the check that calls it
    [[ "${blob[$rel]:-}" == "${template[$rel]}" ]] && LEFT_OUT["$rel"]=1
  done
  return 0
}
