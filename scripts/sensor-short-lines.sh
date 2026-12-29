#!/usr/bin/env bash
#
# Sensor: short lines (OPS-short-lines-sensor-in-toml).
#
# Names each line a change adds that ends too short: the line after it continues the same paragraph
# or comment block, and its first word, after one space, would fit on it within 100 columns. In a
# Markdown file it reads the lines of prose and of list items. In any other file it reads the
# comment lines of '//', '///', '//!', or '#' followed by a space or nothing, a shebang and a
# 'Verifies:' marker left out; the next line continues it where it has the same prefix and
# indentation and text. The text of a comment is read as Markdown, as a file of Markdown is: a line
# in a fenced block, a heading, a table row, or a quote is left out, and the next line continues it
# only where it is not blank and starts no list item, heading, table row, quote, or fence. A line
# that ends in a hard break, and a line whose next word is a Markdown link, are no such line. It
# reports and never fails on what it names: the session that wrote the change judges each line.
#
# The change is the diff from a base to the working tree, in the files git tracks. Without a base,
# the merge base of HEAD with origin/main (else main) is used; nuc.toml passes none. A base of
# zeros, which a push event reports for a new branch, counts as none. The copies under
# tests/runners/, tests/shims/, and tests/tables/ are left out.
#
# Bash + git + awk. Usage:
#     scripts/sensor-short-lines.sh [--root <dir>] [base]
# It reads the repository it lives in, as the checks do; --root names another, as its self-test does
# with each fixture. Exit code 0 whatever it names, and 2, with the cause and nothing reported,
# where the change cannot be read to its end, a base does not resolve, or an argument is not read
# (Q-1).
#
# Self-test: scripts/test-sensor-short-lines.sh

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/git.sh"

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/root.sh"
usage="scripts/sensor-short-lines.sh [--root <dir>] [base]"
name="Short lines sensor"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
rest_args "${BASH_SOURCE[0]}" "$usage" 1 "$@"
resolve_change "$name" "${1:-}" || exit 0
base="$CHANGE_BASE"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# undecided <what> — end with exit 2, naming the cause the step wrote to $tmp/errors.
undecided() {
  echo "$name: $1, so no line is decided:" >&2
  sed 's/^/    /' "$tmp/errors" >&2
  exit 2
}

copies=(':!tests/runners/' ':!tests/shims/' ':!tests/tables/')

# added_lines — the lines the change adds to the files git tracks, as '<path>:<line>'. Fails where
# any part of it could not be read. The prefixes and --text leave nothing to the user's
# configuration or the repository's attributes; the counts of a hunk's header tell its lines from a
# file's header.
added_lines() {
  git -c core.quotePath=false diff -U0 --text --no-color --no-ext-diff --no-textconv \
    --src-prefix=a/ --dst-prefix=b/ "$base" -- . "${copies[@]}" > "$tmp/change.diff" || return 1
  awk '
    added > 0 && /^\+/  { print file ":" line; line++; added--; next }
    removed > 0 && /^-/ { removed--; next }
    /^\+\+\+ "/ {
      print substr($0, 5) ": a name git quotes, which this sensor does not read" | "cat >&2"
      failed = 1
      exit
    }
    /^\+\+\+ / { file = substr($0, 7); sub(/\t$/, "", file); next }
    /^@@/ {
      removed = split(substr($2, 2), from, ",") > 1 ? from[2] : 1
      added = split(substr($3, 2), to, ",") > 1 ? to[2] : 1
      line = to[1]
    }
    END { exit failed }
  ' "$tmp/change.diff" || return 1
}
{ added_lines > "$tmp/lines" && sort -t: -k1,1 -k2,2n -u "$tmp/lines" > "$tmp/added"; } \
  2> "$tmp/errors" || undecided "the change could not be read"
short_base="$(git rev-parse --short "$base")"

# short <file> — the added lines of the file that end too short, as '<path>:<line>', the added line
# numbers read from $tmp/added. Columns count characters: the bytes that continue a UTF-8 character
# are left out of the count, so that awk counts alike under any locale.
short() {
  FILE="$1" MARKDOWN="$([[ "$1" == *.md ]] && echo 1 || echo 0)" LC_ALL=C awk -F: '
    function cols(s,   t) { t = s; gsub(/[\200-\277]/, "", t); return length(t) }
    function rtrim(s) { sub(/[ \t]+$/, "", s); return s }
    # The first word of a text: up to the first blank, a code span kept whole; "" for a link.
    function first(s,   w, i) {
      sub(/^[ \t]+/, "", s)
      if (s ~ /^!?\(?\[/) return ""
      if (substr(s, 1, 1) == "`") {
        i = index(substr(s, 2), "`")
        if (i > 0) { w = substr(s, 1, i + 1); s = substr(s, i + 2); sub(/[ \t].*/, "", s); return w s }
      }
      w = s; sub(/[ \t].*/, "", w); return w
    }
    function opens(s) { return s ~ /^[ \t]*([-*+]|[0-9]+[.)])[ \t]/ }
    function block(s) { return s ~ /^[ \t]*(#|\||>|```|~~~)/ }
    FNR == NR { if ($1 == ENVIRON["FILE"]) want[$2] = 1; next }
    { text[FNR] = $0; n = FNR }
    END {
      md = ENVIRON["MARKDOWN"] == 1
      fence = 0
      for (i = 1; i <= n; i++) {
        line = text[i]; next_line = (i < n) ? text[i + 1] : ""
        # A comment holds Markdown too: a fence in it opens or closes a block, which a line of
        # anything else than a comment ends.
        if (!md) {
          if (!match(line, /^[ \t]*(\/\/[\/!]?|#)( +|$)/)) { fence = 0; continue }
          prefix = substr(line, 1, RLENGTH)
          rest = substr(line, RLENGTH + 1)
        } else rest = line
        if (rest ~ /^[ \t]*(```|~~~)/) { fence = !fence; continue }
        if (!want[i] || i == n || fence) continue
        if (line ~ /(  |\\)$/) continue
        if (rest ~ /^[ \t]*$/ || block(rest)) continue
        if (md) more = next_line
        else {
          if (rest ~ /^Verifies:/ || substr(next_line, 1, length(prefix)) != prefix) continue
          more = substr(next_line, length(prefix) + 1)
          if (more ~ /^[ \t]/ || more ~ /^Verifies:/) continue
        }
        if (more ~ /^[ \t]*$/ || block(more) || opens(more)) continue
        word = first(more)
        if (word != "" && cols(rtrim(line)) + 1 + cols(word) <= 100) print ENVIRON["FILE"] ":" i
      }
    }
  ' "$tmp/added" "$1"
}

# scan — the lines of every file of the change that end too short, into $tmp/named. A file the
# change deletes has no added line; a link to nothing or a directory has none either.
scan() {
  local file
  : > "$tmp/named" && cut -d: -f1 "$tmp/added" | uniq > "$tmp/files" || return 1
  while IFS= read -r file; do
    [[ -f "$file" ]] || continue
    short "$file" >> "$tmp/named" || return 1
  done < "$tmp/files"
}
scan 2> "$tmp/errors" || undecided "the files of the change could not be read"

mapfile -t named < "$tmp/named"
if ((${#named[@]} == 0)); then
  echo "$name ($short_base..working tree): no line the change adds ends before a word that fits."
  exit 0
fi
echo "$name ($short_base..working tree): ${#named[@]} line(s) the change adds end before a word that would fit, for the session to judge:"
printf '  - %s\n' "${named[@]}"
exit 0
