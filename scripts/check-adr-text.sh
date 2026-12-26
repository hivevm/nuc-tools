#!/usr/bin/env bash
#
# Accepted ADR text check.
#
# An accepted ADR changes only in its Status and Date lines outside a normalization: the flip to
# accepted or superseded changes the header line only, and a change of an ADR's text is a
# normalization or a superseding ADR (NUC-decisions-are-proposed-then-accepted, clauses 4 and 5).
# The check reads each commit of the change, base to head, and fails where a commit changes a line
# of a project ADR other than those two lines, or deletes it, where the ADR was accepted at the
# commit's parent or the commit flips it to accepted: a flip changes the header line alone.
#
# Not held:
# - a commit whose message carries a line that reads 'ADR map:' alone: a normalization, or a
#   take-up that moves the citations of NUC- clauses by the release's map, as docs/CONVENTIONS.md
#   asks of both;
# - the NUC- ADRs, which a take-up of a template release replaces and docs/adr/NUC.blobs holds;
# - an ADR proposed at the commit's parent that the commit leaves proposed or rejects;
# - the working tree: only commits are read;
# - a merge commit, which a branch of this project carries none of, and a binary file, which has
#   no line to compare.
# An ADR added as accepted is held as a flip: an ADR is submitted proposed (clause 3).
#
# It fails too where a commit adds a line to a project ADR, accepted or not, whose sentence names
# another ADR by a status that still moves: 'proposed' or 'accepted' as a word of its own, in a
# sentence that holds the identifier of another ADR, a link to one, or a sibling called 'the
# proposed ADR' or 'the accepted ADRs'. An identifier is one whose category, the part before its
# first hyphen, an ADR of the commit's tree or of the head carries; 'UTF-8' is none. Once the ADR
# is accepted, the line changes only through a successor or a normalization (clause 6), so the
# check catches it in the commit that adds it.
# A sentence is read across the lines of its paragraph; the finding names the line of its status
# word, where the commit adds or changes any line of the sentence. Not held, besides what the part
# above holds not:
# - 'superseded' and 'rejected', which are final, and a status word inside an identifier;
# - the ADR's own Status line, and a sentence that names no other ADR;
# - four forms the record holds that name no status that moves: an acceptance on a date
#   ('accepted on 2026-10-31'), one in the past tense ('was accepted'), an ADR in general ('an
#   accepted project ADR', 'a proposed ADR', 'no two accepted ADRs'), and the ADR's own status
#   ('this ADR is accepted', 'this ADR stays proposed'; 'this ADR was' is in the past tense);
# - lines a commit leaves as they are: only the commits of the change are read.
#
# Pure bash + git. Usage:
#     scripts/check-adr-text.sh [--root <dir>] [base [head]]
# Without a base, the merge base of head with origin/main (else main) is used; CI passes the pull
# request's base. Without a main, there is nothing to compare, and the check passes.
# Exit code 0 when the check passes, 1 otherwise, and 2 on an argument it does not read or a base
# or head that is no commit.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/check.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/check.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/check-adr-text.sh [--root <dir>] [base [head]]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 2 "${ARGS[@]}"
set -- "${ARGS[@]}"

if ! resolve_change "Accepted ADR text check" "${1:-}" "${2:-}"; then
  echo "Accepted ADR text check passed (nothing to compare) [adr-text/check:passed]"
  exit 0
fi
base="$CHANGE_BASE" head="$CHANGE_HEAD"

# The lines of the header a flip changes: the status and the date of its last change.
FLIP_RE='^- \*\*(Status|Date):\*\*'

# accepted <rev> <path> — whether the ADR at the revision says it is accepted.
accepted() {
  local status
  status="$(git show "$1:$2" 2>/dev/null | grep -m1 -E '^- \*\*Status:\*\*')"
  [[ "$status" == *accepted* ]]
}

# held <path> — whether the path is a project ADR the check holds.
held() {
  [[ "$1" == docs/adr/*.md && "$1" != docs/adr/*/* ]] || return 1
  case "${1#docs/adr/}" in
    README.md | template.md | NUC-*) return 1 ;;
  esac
  return 0
}

# hunks_beyond_flip <commit> <path> — the line in the commit's file, or in the parent's where the
# commit adds none, of each hunk of the commit's change to the file that changes a line other than
# the Status and Date lines.
hunks_beyond_flip() {
  local line at="" beyond=0 in_hunk=0
  while IFS= read -r line; do
    if [[ "$line" =~ ^@@\ -([0-9]+)(,[0-9]+)?\ \+([0-9]+)(,([0-9]+))? ]]; then
      ((beyond)) && echo "$at"
      at="${BASH_REMATCH[3]}" beyond=0 in_hunk=1
      [[ "${BASH_REMATCH[5]:-1}" == 0 ]] && at="${BASH_REMATCH[1]}"
    elif ((in_hunk)) && [[ "$line" == [-+]* ]]; then
      # Inside a hunk a line of '---' or '+++' is a line of the file, a Markdown rule among them;
      # the headers of the file stand before the first hunk.
      [[ "${line:1}" =~ $FLIP_RE ]] || beyond=1
    fi
  done < <(git diff -U0 --no-color --no-ext-diff "$1^" "$1" -- "$2")
  ((beyond)) && echo "$at"
  return 0
}

# added_lines <commit> <path> — the numbers of the lines the commit adds to the file or changes in
# it, separated by spaces.
added_lines() {
  local line
  while IFS= read -r line; do
    [[ "$line" =~ ^@@\ -[0-9]+(,[0-9]+)?\ \+([0-9]+)(,([0-9]+))?\ @@ ]] || continue
    seq "${BASH_REMATCH[2]}" "$((BASH_REMATCH[2] + ${BASH_REMATCH[4]:-1} - 1))"
  done < <(git diff -U0 --no-color --no-ext-diff "$1^" "$1" -- "$2") | tr '\n' ' '
}

# The sentences of an ADR, read from its text on stdin: a paragraph ends at a blank line, and a
# heading, a list item, a table row, a fenced block, and the Status line stand apart. A sentence
# ends at '.', '!', or '?' before a space, after any closing '*', '_', ')', '"', or '`'. It prints
# the line of each status word that counts, of each sentence that names another ADR than 'own'
# and spans a line of 'added'. 'cats' holds the categories of identifiers, each between '|'.
# shellcheck disable=SC2016 # the program is awk's, read by awk
STATUS_AWK='
function flush(   n, k, e, s) {
  n = length(text); s = 1
  for (k = 1; k <= n; k++) {
    if (substr(text, k, 1) !~ /[.!?]/) continue
    for (e = k + 1; e <= n && substr(text, e, 1) ~ /[*_)"`]/; e++) ;
    if (e <= n && substr(text, e, 1) != " ") continue
    sentence(s, e - 1); s = e + 1; k = e
  }
  if (s <= n) sentence(s, n)
  text = ""; lines = 0
}
function line_at(pos,   i) {
  for (i = lines; i > 1 && start[i] > pos; i--) ;
  return i
}
function word_char(c) { return c ~ /[A-Za-z0-9_-]/ }
function names_other(str,   rest, at, id, before) {
  if (str ~ /(^|[^A-Za-z0-9_-])[Tt]he (proposed|accepted) (project )?ADR/) return 1
  rest = str; before = ""
  while (match(rest, /[A-Z][A-Z]+-[a-z0-9]+(-[a-z0-9]+)*/)) {
    id = substr(rest, RSTART, RLENGTH)
    at = RSTART > 1 ? substr(rest, RSTART - 1, 1) : substr(before, length(before), 1)
    if (!word_char(at) && !word_char(substr(rest, RSTART + RLENGTH, 1)) \
        && index(cats, "|" substr(id, 1, index(id, "-") - 1) "|") && id != own) return 1
    before = substr(rest, 1, RSTART); rest = substr(rest, RSTART + 1)
  }
  return 0
}
function counts(str, p,   before, after) {
  before = substr(str, 1, p - 1); after = substr(str, p + 8)
  if (word_char(substr(before, length(before), 1)) || word_char(substr(after, 1, 1))) return 0
  if (after ~ /^ on [0-9]/) return 0
  if (before ~ /(^|[^A-Za-z0-9_-])(was|were) $/) return 0
  if (before ~ /(^|[^A-Za-z0-9_-])([Aa]n?|[Aa]ny|[Ee]ach|[Ee]very|[Nn]o|[Tt]wo) $/ \
      && after ~ /^ (project )?ADR/) return 0
  if (before ~ /(^|[^A-Za-z0-9_-])[Tt]his ADR (is|stays|remains) $/) return 0
  return 1
}
function sentence(from, to,   str, p, q, first, last, i, touched, seen) {
  str = substr(text, from, to - from + 1)
  if (str !~ /[Pp]roposed|[Aa]ccepted/ || !names_other(str)) return
  first = line_at(from); last = line_at(to); touched = 0
  for (i = first; i <= last; i++) if (index(" " added " ", " " number[i] " ")) touched = 1
  if (!touched) return
  for (p = 1; p <= length(str) - 7; p++) {
    q = substr(str, p, 8)
    if (q != "proposed" && q != "Proposed" && q != "accepted" && q != "Accepted") continue
    if (!counts(str, p)) continue
    i = number[line_at(from + p - 1)]
    if (!(i in seen)) { seen[i] = 1; print i }
  }
}
function add(line) {
  sub(/^[ \t]+/, "", line)
  if (lines) text = text " "
  start[++lines] = length(text) + 1; number[lines] = NR; text = text line
}
/^[ \t]*(```|~~~)/ { flush(); fenced = !fenced; next }
fenced { next }
/^- \*\*Status:\*\*/ || /^[ \t]*$/ { flush(); next }
/^#/ || /^[ \t]*\|/ { flush(); add($0); flush(); next }
/^[ \t]*([-*+]|[0-9]+\.)[ \t]/ { flush() }
{ add($0) }
END { flush() }
'

# status_named <commit> <path> — the lines the commit adds to the ADR that name another ADR by a
# status that still moves, by STATUS_AWK.
status_named() {
  local added cats own="${2##*/}"
  added="$(added_lines "$1" "$2")"
  [[ -n "$added" ]] || return 0
  # The categories of the head too, so that a category only a later commit adds counts.
  cats="$({ git ls-tree --name-only "$1" docs/adr/; git ls-tree --name-only "$head" docs/adr/; } \
    | sed -nE 's|^docs/adr/([A-Z]{2,5})-.*\.md$|\1|p' | sort -u | tr '\n' '|')"
  git show "$1:$2" | LC_ALL=C awk -v own="${own%.md}" -v added="$added" -v cats="|$cats" \
    "$STATUS_AWK"
}

commits=0 held_changes=0
mapfile -t revs < <(git rev-list --reverse --no-merges "$base..$head")
for rev in "${revs[@]}"; do
  commits=$((commits + 1))
  grep -qx 'ADR map:' <<< "$(git log -1 --format=%B "$rev")" && continue
  short="$(git rev-parse --short "$rev")"
  # NUL-separated, so that a path beyond ASCII comes as it is, not quoted by core.quotePath.
  while IFS= read -r -d '' status && IFS= read -r -d '' path; do
    held "$path" || continue
    # A deletion adds no line, so status_named finds none in it.
    while read -r n; do
      add_error "$short: $path:$n: a line names the status of another ADR, which moves on while this text cannot once accepted — name the ADR without it [adr-text/status:named]"
    done < <(status_named "$rev" "$path")
    accepted "$rev^" "$path" || accepted "$rev" "$path" || continue
    held_changes=$((held_changes + 1))
    if [[ "$status" == D ]]; then
      add_error "$short: $path: an accepted ADR deleted outside a normalization [adr-text/accepted:deleted]"
      continue
    fi
    while read -r n; do
      add_error "$short: $path:$n: a line of an accepted ADR changed outside its Status and Date — supersede it, or leave it to a normalization [adr-text/accepted:changed]"
    done < <(hunks_beyond_flip "$rev" "$path")
  done < <(git diff-tree -z --no-commit-id --no-renames -r --name-status "$rev")
done

if ((${#errors[@]})); then
  echo "Accepted ADR text check FAILED:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
echo "Accepted ADR text check passed ($commits commits, $held_changes changes of accepted ADRs, each a flip; no added line names the status of another ADR) [adr-text/check:passed]"
exit 0
