#!/usr/bin/env bash
#
# Parity harness (TEST-parity-runs-as-declared-check, API-releases-from-v0-15-0 §8).
# Verifies: Q-1 Q-2
#
# Holds nuc to the last runner of template release v0.15.0, the one tree the corpus keeps
# (API-releases-from-v0-15-0 §8). The corpus is tests/parity/corpus.toml: the entry of that last
# runner by URL and commit, with the key 'last-runner = "v0.15.0"', fetched into an ignored cache
# under .scratch/parity/; a cache that cannot be filled fails the harness, never skips the tree
# (Q-1). Every other entry is refused and never compared, and so is a corpus without that entry; a
# second entry of the same release exits 2. The copy's README names v0.15.0 before any part reads
# it. The tree has the runner, scripts/check-all.sh, which nuc refuses
# (API-releases-from-v0-15-0 §1), so no check of nuc runs on the tree itself; the parts below run
# nuc on the variant without scripts/ of the tree, or on fixtures built from its bash.
#
# The parts, each in the last shard alone:
#   1. The pins of the blob lists: each blob of tests/tables.blobs, the pins of the copies of the
#      template's fixture tables under tests/tables/, is held to the blob the commit of the last
#      runner, or the template's tag of its release, has at scripts/fixtures/, or a host adapter's
#      at its path under scripts/ (TEST-tables-copied-from-last-runner); and so is each blob of
#      tests/passes.blobs, the pins of the copies under tests/passes/ of the tables of the scripts
#      nuc gate passes without arguments (API-gate-runs-runner-lists).
#   2. The tag of v0.15.0, once the template has it: the tag's commit merges the pin, its first
#      parent, and a hand-off, whose one parent is the release commit, whose one parent is the
#      pin. The three trees are the variant without scripts/ of the pin: each file the release
#      moves at its new path, nuc.toml's minimum and the Dev Container lock's entry of the Feature
#      of nuc moved, and the README naming the release (release_tags).
#   3. The sensor scenarios, through scripts/lib/sensor-parity.sh
#      (API-sensors-ported-to-the-list): each row of tests/parity/sensors.tsv on a fixture built
#      by tests/parity/sensor-scenarios.sh, the tree's bash sensor against nuc sense.
#   4. The branch scenarios, through scripts/lib/branch-parity.sh
#      (API-branch-commands-keep-remote-hooks): each subcommand of nuc branch and the script of the
#      tree it ports, on fixture repositories with a local bare remote, compared on the state each
#      leaves.
#   5. nuc gate on the variant without scripts/ of the tree, with git alone on the PATH, against
#      the runner on the tree, label by label (gate_without_scripts of scripts/lib/gate-parity.sh).
#   6. The replay of the take-ups of tests/parity/take-ups.tsv through
#      scripts/lib/take-up-parity.sh (API-upgrade-from-v0-15-0): 'nuc upgrade' on the commit
#      before each take-up, compared with the take-up a human committed. --take-ups runs it alone.
# Every shard reads the tables, the corpus, and the release table, and fills and checks the cache,
# so that a malformed table or corpus, a refused entry, and a tree it cannot fetch fail each; with
# --shard <k>/<n>, only n/n runs the parts. Each part ends, where it passes, in a line that names
# its seconds, '(<n> s)' before its last period, and so does the preparation, from the harness's
# start until the tree is ready; the line that passes the run names its seconds.
#
# Both sides run with the environment cleared to PATH, HOME, LC_ALL=C, and, for the runner and
# nuc gate, that of a pull request into main marked ready (CI_ENV). Each runs with a nuc.toml the
# harness writes, which turns on every rule of tests/parity/releases.tsv that is no sensor's and not
# gone, and keeps the tree's minimum and hook/ rules (tree_config).
#
# The tree runs its own bash scripts: the corpus is pinned by commit, and a pull request that
# moves the pin is reviewed like code. nuc is built from the working tree by
# 'cargo build --locked'; the harness is a test of the build, as scripts/check-build.sh is
# (SEC-gates-run-a-released-nuc).
#
# Run as nuc gate runs its declared check, with no option but --root, and outside CI, the harness
# leaves the comparison out where the change against the merge base with main is documentation
# it does not read: each path that differs in the working tree, or that git does not track, is
# under docs/ or a file *.md at the top, but none is under docs/adr/, docs/GLOSSARY.md, AGENTS.md,
# or README.md. The sensor scenarios copy the first three into their fixtures. It says so and
# passes, as nothing it reads moved. Without a merge base, on main at its merge base, with no path
# changed, under CI, or with PARITY_ALWAYS set to any value, it runs.
#
# Pure bash + coreutils/git/awk, and cargo for the build. Usage:
#     scripts/check-parity.sh [--root <dir>] [--corpus <file>] [--cache <dir>] [--nuc <binary>]
#                             [--shard <k>/<n>] [--take-ups]
#     scripts/check-parity.sh --inputs
#     scripts/check-parity.sh --sense-compare <sensor> <release> <bash output> <bash exit>
#                             <nuc output> <nuc exit>
#     scripts/check-parity.sh --branch-compare <bash state> <nuc state>
#     scripts/check-parity.sh --branch-scenarios <nuc> <template tree>...
# --root names the repository whose corpus, tables, and build it reads, this one by default; the
# harness changes into it, so a relative path given to an option or in PARITY_RELEASES is read
# from that root, not from the directory it was called in. --nuc runs the given binary instead of
# building one; --shard runs one of n shards, of which n/n runs the parts; --take-ups runs the
# replay alone; --inputs names the inputs the stamp holds; --sense-compare compares one pair of a
# sensor's outputs, --branch-compare one pair of the states a subcommand of nuc branch and its
# script left, and --branch-scenarios runs the branch scenarios alone with the given nuc on the
# given trees, for scripts/test-check-parity.sh. PARITY_RELEASES names another table of releases,
# PARITY_TABLE_BLOBS another list of the blobs of the copied fixture tables, PARITY_PASS_BLOBS
# another list of the blobs of the copied tables of the scripts nuc gate passes, PARITY_LAST_RUNNER
# another release whose last runner the corpus keeps, for scripts/test-check-parity.sh, and
# PARITY_JOBS the number of scenarios that run at once. PARITY_ALWAYS runs the comparison on a
# change that is documentation alone.
# Exit code 0 when every part agrees, or when a change that is documentation alone leaves the
# comparison out; 1 on a difference, a refused entry, a corpus without the last runner, a cache
# that cannot be filled, a pin of a copied table that the template does not bear out, a tag of the
# release of another form, or a take-up that differs or cannot be replayed; 2 on a missing or
# malformed list of pins, a malformed corpus, release table, table of the sensors, of the branch
# subcommands, or of the take-ups, a second entry of the same last runner, a PARITY_JOBS that is no
# number of jobs, a shard that is not <k>/<n> with 1 <= k <= n, a root that does not exist, or an
# argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# The harness reads the bash output byte by byte, as the scripts write it under LC_ALL=C.
export LC_ALL=C

# The libraries are this script's own, wherever --root points; enter_root changes the directory.
# Its own stand under scripts/lib/, the template's under .agents/lib/.
LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")/lib" && pwd)"
AGENTS_LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib" && pwd)"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$AGENTS_LIB/root.sh"
# The usage is one line, as enter_root reads which options take a value from it.
usage="scripts/check-parity.sh [--root <dir>] [--corpus <file>] [--cache <dir>] [--nuc <binary>] [--shard <k>/<n>] [--take-ups] | --inputs | --sense-compare <sensor> <release> <bash output> <bash exit> <nuc output> <nuc exit> | --branch-compare <bash state> <nuc state> | --branch-scenarios <nuc> <template tree>..."
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
TABLE_BLOBS="${PARITY_TABLE_BLOBS:-$ROOT/tests/tables.blobs}"
PASS_BLOBS="${PARITY_PASS_BLOBS:-$ROOT/tests/passes.blobs}"
RELEASES="${PARITY_RELEASES:-$ROOT/tests/parity/releases.tsv}"
# The one release whose last runner the corpus keeps (API-releases-from-v0-15-0 §8).
LAST_RUNNER="${PARITY_LAST_RUNNER:-v0.15.0}"

# shellcheck source-path=SCRIPTDIR source=lib/check.sh
source "$LIB/check.sh"
# shellcheck source-path=SCRIPTDIR source=lib/take-up-parity.sh
source "$LIB/take-up-parity.sh"
# shellcheck source-path=SCRIPTDIR source=lib/sensor-parity.sh
source "$LIB/sensor-parity.sh"
# shellcheck source-path=SCRIPTDIR source=lib/branch-parity.sh
source "$LIB/branch-parity.sh"
# shellcheck source-path=SCRIPTDIR source=lib/gate-parity.sh
source "$LIB/gate-parity.sh"
# shellcheck source-path=SCRIPTDIR source=lib/git.sh
source "$LIB/git.sh"

# Git hands a hook its repository through variables that would bind the cache's git commands to
# this repository; they are not the harness's (scripts/lib/selftest.sh does the same).
# shellcheck disable=SC2046 # one variable name per word
unset $(git rev-parse --local-env-vars)
# Every git the harness and the bash it compares start runs without git's background work: a
# maintenance or a gc that a fetch or a commit starts runs on in the background and rewrites what a
# copy or the next fetch reads. The unset above drops a GIT_CONFIG_COUNT the caller set, with the
# settings it counts, as scripts/lib/selftest.sh says. Each side runs under 'env -i' with GIT_ENV,
# which carries the settings, and a trace git writes for the self-test. Two kinds of git do not
# read them: nuc's own, which clears these variables, and the git a push starts in the repository
# it pushes into, for which git clears them. A fixture in which either runs sets maintenance.auto
# and gc.auto in its repository as well. scripts/test-check-parity.sh reads this block, from its
# first line to the export, as the harness's.
GIT_ENV=(GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=maintenance.auto GIT_CONFIG_VALUE_0=false
  GIT_CONFIG_KEY_1=gc.auto GIT_CONFIG_VALUE_1=0)
[[ -z "${GIT_TRACE2:-}" ]] || GIT_ENV+=("GIT_TRACE2=$GIT_TRACE2")
export "${GIT_ENV[@]}"

die() { echo "Parity check: $1" >&2; exit 2; }

# release_of <README> — the release its first Template release line names, read as check 14 of
# check-docs.sh reads it: a vX.Y.Z at the start of the value, after one opening bracket or
# backquote at most, followed by the end, a space, a punctuation mark, or a full stop that ends
# the sentence; nothing for 'unreleased', a pre-release, or any other value.
release_of() {
  local line value num='(0|[1-9][0-9]*)'
  line="$(grep -m1 -E '^[[:space:]]*([-*] )?\*\*Template release:\*\*' "$1" 2>/dev/null)" || return 0
  value="${line#*\*\*Template release:\*\*}"
  value="${value#"${value%%[![:space:]]*}"}"
  case "$value" in '['* | '`'*) value="${value:1}" ;; esac
  # shellcheck disable=SC2016 # the backquote is Markdown to match, not a command substitution
  local re='^(v'"$num"'\.'"$num"'\.'"$num"')($|[][:space:],;:)`]|\.([[:space:]]|$))'
  [[ "$value" =~ $re ]] && echo "${BASH_REMATCH[1]}"
}

# name_release <README> <release> — the README's first 'Template release' line, its release the
# one given, as the copy of a last runner's tree names the release it serves
# (TEST-parity-runs-as-declared-check); 1 where it has none that release_of reads.
name_release() {
  local old
  old="$(release_of "$1")"
  [[ -n "$old" ]] || return 1
  awk -v old="$old" -v new="$2" '
    !done && /^[[:space:]]*([-*] )?\*\*Template release:\*\*/ { i = index($0, old); if (i) { $0 = substr($0, 1, i - 1) new substr($0, i + length(old)); done = 1 } }
    { print }
  ' "$1" > "$1.named" && mv "$1.named" "$1" || return 1
  [[ "$(release_of "$1")" == "$2" ]]
}

# drop_layout_entry <file> — the file without the entry of scripts/ in a Project Layout: its line
# 'scripts/ … # …' and the comment lines that continue it, which the release commit of a release
# without scripts/ drops with the directory (TEST-parity-runs-as-declared-check).
drop_layout_entry() {
  awk 'dropping && /^[[:space:]]+#/ { next } { dropping = 0 } /^scripts\/[[:space:]]+#/ { dropping = 1; next } { print }' \
    "$1" > "$1.dropped" && mv "$1.dropped" "$1"
}

# The environment of a pull request into main marked ready, in which the runner and nuc gate run,
# so that a check that reads where a change lands speaks as it does in CI.
CI_ENV=(GITHUB_BASE_REF=main PULL_REQUEST_DRAFT=false)

# tree_config <dir> — the nuc.toml of the harness for the tree: every rule load_rules reads; and
# where the tree has a nuc.toml of its own, its minimum in place of the lowest and its hook/ rules
# after them, read as scripts/check-hooks.sh reads them, so that the check of the file's clause 3
# (NUC-hooks-run-nuc §3) decides the tree's own minimum and hook/ rules on both sides.
tree_config() {
  local minimum="0.0.0" hooks=""
  if [[ -f "$1/nuc.toml" ]]; then
    local own
    own="$(sed -nE 's/^[[:space:]]*minimum[[:space:]]*=[[:space:]]*"([0-9]+\.[0-9]+\.[0-9]+)".*/\1/p' "$1/nuc.toml" | head -n 1)"
    [[ -n "$own" ]] && minimum="$own"
    hooks="$(awk '
      {
        line = ""; quoted = 0
        for (i = 1; i <= length($0); i++) {
          c = substr($0, i, 1)
          if (c == "\"") quoted = !quoted
          else if (c == "#" && !quoted) break
          line = line c
        }
      }
      !open && line ~ /^[[:space:]]*rules[[:space:]]*=/ { open = 1; sub(/^[^=]*=/, "", line) }
      open { text = text " " line; if (index(line, "]")) open = 0 }
      END { print text }' "$1/nuc.toml" | grep -oE '"hook/[^"]*"' | paste -sd, -)"
  fi
  printf 'minimum = "%s"\nrules = [%s%s]\n' "$minimum" "$ported" "${hooks:+,$hooks}"
}

# load_rules — the rules of the release table that are no sensor's and not gone, in 'ported',
# quoted and separated by commas, for tree_config; read once the arguments are read, so that an
# argument the harness does not read is refused before it reads anything. A row needs a rule ID, a
# script under scripts/ or its paths separated by commas, functions separated by commas or '-', and
# releases, '-', or 'gone'; the fields after them, the releases a reason covers and the reason,
# are tests/releases.rs's.
load_rules() {
  local row r_rule r_script r_function r_changed
  local -a ids=()
  [[ -r "$RELEASES" ]] || die "$RELEASES: unreadable"
  while IFS= read -r row || [[ -n "$row" ]]; do
    [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r r_rule r_script r_function r_changed _ <<< "$row"
    [[ "$r_rule" =~ ^[a-z]+/[a-z0-9-]+$ && "$r_script" =~ ^scripts/[^,[:space:]]+\.sh(,scripts/[^,[:space:]]+\.sh)*$ \
      && "$r_function" =~ ^(-|[a-z_][a-z0-9_]*(,[a-z_][a-z0-9_]*)*)$ && "$r_changed" =~ ^(-|gone|v[0-9.]+(,v[0-9.]+)*)$ ]] \
      || die "$RELEASES: a row needs a rule ID, a script under scripts/ or its paths separated by commas, functions separated by commas or '-', and releases, '-', or 'gone': '$row'"
    [[ "$r_rule" == sense/* || "$r_changed" == gone ]] || ids+=("$r_rule")
  done < "$RELEASES" || die "$RELEASES: unreadable"
  ported="$( ((${#ids[@]})) && printf '%s\n' "${ids[@]}" | sort -u | sed 's/.*/"&"/' | paste -sd, -)"
}

if [[ "${1:-}" == "--branch-scenarios" ]]; then
  (($# >= 3)) || die "--branch-scenarios takes <nuc> <template tree>..."
  load_branch_tables || exit 2
  branch_work="$(mktemp -d)" || exit 2
  trap 'rm -rf "$branch_work"' EXIT
  branch_scenarios "$2" "$branch_work" "${@:3}"
  exit
fi

if [[ "${1:-}" == "--branch-compare" ]]; then
  (($# == 3)) || die "--branch-compare takes <bash state> <nuc state>"
  branch_compare "pair" "$2" "$3"
  exit
fi

if [[ "${1:-}" == "--sense-compare" ]]; then
  (($# == 7)) || die "--sense-compare takes <sensor> <release> <bash output> <bash exit> <nuc output> <nuc exit>"
  load_sensor_tables || exit 2
  sensor_compare "pair" "$2" "$3" "$4" "$5" "$6" "$7"
  exit
fi

# docs_only — whether the change is documentation the comparison does not read: the paths that
# differ between the merge base of HEAD with origin/main, else main, and the working tree, and
# those git does not track and does not ignore, read as nuc gate reads them for
# --changed, are at least one, and each is under docs/ or a file *.md at the top, but none is one
# the harness reads from this repository. Sets DOCS_ONLY to their number. Fails without a merge
# base, where git fails, and on main at its merge base, so that the comparison runs: there the
# commits of main itself, which origin/main may lack where there is no remote, are no part of the
# change. On a main ahead of origin/main the change is read as on a branch.
# scripts/test-check-parity.sh fails where a read of the harness written '$ROOT/<path>' or
# '${ROOT}/<path>' is a path this function lets pass; a read written otherwise it does not see.
docs_only() {
  local base path
  local -a paths
  base="$(main_merge_base HEAD)" || return 1
  if [[ "$(git symbolic-ref --short -q HEAD 2>/dev/null)" == main \
    && "$base" == "$(git rev-parse -q --verify HEAD)" ]]; then
    return 1
  fi
  # NUL-separated, as a path with a special character is quoted on lines. Each git's exit status is
  # the last record read: bash 5.2 now and then answers a wait for a process substitution that
  # succeeded with a failure, which ran the comparison on a change to documentation alone.
  mapfile -d '' -t paths < <(git diff -z --name-only --no-renames "$base" --; printf '%s\0' "$?")
  ((${#paths[@]})) && [[ "${paths[-1]}" == 0 ]] || return 1
  unset 'paths[-1]'
  mapfile -d '' -t -O "${#paths[@]}" paths < <(git ls-files -z --others --exclude-standard; printf '%s\0' "$?")
  ((${#paths[@]})) && [[ "${paths[-1]}" == 0 ]] || return 1
  unset 'paths[-1]'
  ((${#paths[@]})) || return 1
  for path in "${paths[@]}"; do
    case "$path" in
      # tests/parity/sensor-scenarios.sh copies them into the scenarios of plain-rules and
      # binding-adrs, where bash and nuc read them.
      docs/adr/* | docs/GLOSSARY.md | AGENTS.md) return 1 ;;
      docs/*) ;;
      README.md | */*) return 1 ;;
      *.md) ;;
      *) return 1 ;;
    esac
  done
  DOCS_ONLY="${#paths[@]}"
}

# parity_inputs — the inputs of the comparison as its stamp names them, on the standard output
# (OPS-toolchain-checks-held-for-gate §11): the versions of bash and git, and a hash of each
# file the comparison reads from this repository by its blob, tracked or untracked and not ignored.
# A file is read unless docs_only would let it pass, and nothing under .scratch/ is. A tracked file
# gone from the working tree counts by the word 'gone', a directory, such as a submodule, by the
# word 'dir'. Fails where git fails, and on a path that holds a line feed, which the list cannot
# carry, so that the comparison runs.
parity_inputs() {
  local path list
  local -a paths kept=() files=()
  mapfile -d '' -t paths < <(git ls-files -z -co --exclude-standard; printf '%s\0' "$?")
  ((${#paths[@]})) && [[ "${paths[-1]}" == 0 ]] || return 1
  unset 'paths[-1]'
  for path in "${paths[@]}"; do
    [[ "$path" != *$'\n'* ]] || return 1
    case "$path" in
      .scratch/*) continue ;;
      docs/adr/* | docs/GLOSSARY.md | AGENTS.md | README.md) ;;
      docs/*) continue ;;
      */*) ;;
      *.md) continue ;;
    esac
    kept+=("$path")
    [[ -f "$path" ]] && files+=("$path")
  done
  list="$(
    paste -d ' ' \
      <(((${#files[@]})) && printf '%s\n' "${files[@]}" | git hash-object --no-filters --stdin-paths) \
      <(((${#files[@]})) && printf '%s\n' "${files[@]}")
    for path in "${kept[@]}"; do
      [[ -f "$path" ]] && continue
      [[ -d "$path" ]] && echo "dir $path" || echo "gone $path"
    done
  )" || return 1
  echo "bash $BASH_VERSION"
  git --version || return 1
  echo "files ${#kept[@]} $(printf '%s\n' "$list" | LC_ALL=C sort | git hash-object --stdin)" || return 1
}

if [[ "${1:-}" == "--inputs" ]]; then
  (($# == 1)) || die "--inputs takes no argument"
  parity_inputs || die "the inputs of the comparison cannot be listed"
  exit 0
fi

# The run nuc gate makes, the harness given no option but --root, outside CI: the
# comparison reads the nuc built from src/, the harness, its tables and pins under tests/, the
# corpus by URL and commit, and of this repository's documentation the ADRs, the glossary, and
# AGENTS.md alone. A change to other documentation cannot move its result, so the run leaves the
# comparison out, says so, and passes. Where CI is set, the run leaves the comparison to CI's
# job, which gives the option --shard. PARITY_ALWAYS set to any value runs it here in both cases.
if (($# == 0)) && [[ -n "${CI:-}" && -z "${PARITY_ALWAYS:-}" ]]; then
  echo "Parity: skipped — CI compares the last runner in a job of its own; PARITY_ALWAYS=1 compares it here"
  exit 0
fi
if (($# == 0)) && [[ -z "${CI:-}" && -z "${PARITY_ALWAYS:-}" ]] && docs_only; then
  echo "Parity: skipped — the change is documentation the comparison does not read, $DOCS_ONLY path(s) under docs/ or *.md at the top, none under docs/adr/, docs/GLOSSARY.md, AGENTS.md, or README.md; CI runs it, and so does PARITY_ALWAYS=1 here"
  exit 0
fi
# The stamp of the last full comparison that passed outside CI
# (OPS-toolchain-checks-held-for-gate §11). A run without options outside CI whose inputs equal
# it leaves the comparison out, but with PARITY_ALWAYS. Every other such run removes it first, so
# that one that fails or stops leaves none, and writes it anew where it passes and its inputs did
# not move while it ran. A run with an option, a shard among them, or under CI neither reads nor
# writes it.
STAMP="$ROOT/.scratch/parity.stamp"
stamping=0 inputs=""
if (($# == 0)) && [[ -z "${CI:-}" ]]; then
  stamping=1
  inputs="$(parity_inputs)" || inputs=""
  if [[ -n "$inputs" && -z "${PARITY_ALWAYS:-}" && -f "$STAMP" && "$(cat "$STAMP")" == "$inputs" ]]; then
    echo "Parity: skipped — its inputs are those of the last full comparison that passed here, as ${STAMP#"$ROOT/"} names them; CI runs it, and so does PARITY_ALWAYS=1 here"
    exit 0
  fi
  rm -f "$STAMP"
fi

corpus="$ROOT/tests/parity/corpus.toml" cache="$ROOT/.scratch/parity" nuc=""
# Whether the replay of the take-ups runs alone.
take_ups_only=0
# The share of the run this one makes, k of n; 1/1 is all of it.
shard=1/1
while (($#)); do
  case "$1" in
    --corpus) corpus="${2:-}"; shift 2 || die "--corpus takes a file" ;;
    --cache) cache="${2:-}"; shift 2 || die "--cache takes a directory" ;;
    --nuc) nuc="${2:-}"; shift 2 || die "--nuc takes a binary" ;;
    --shard) shard="${2:-}"; shift 2 || die "--shard takes <k>/<n>" ;;
    --take-ups) take_ups_only=1; shift ;;
    *) rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@" ;;
  esac
done
if ! [[ "$shard" =~ ^([1-9][0-9]*)/([1-9][0-9]*)$ ]] || ((BASH_REMATCH[1] > BASH_REMATCH[2])); then
  die "the shard is '$shard', not <k>/<n> with 1 <= k <= n"
fi
# Whether this run makes the parts: the last shard.
whole=$((BASH_REMATCH[1] == BASH_REMATCH[2]))
load_rules
load_sensor_tables || exit 2
load_branch_tables || exit 2
# The tables of the take-ups, read before any part by every shard, so that a malformed table fails
# each, though only the last replays them.
take_up_load || exit 2

# The corpus, one 'name url commit last' line per entry, the release of its key 'last-runner' or
# '-'. A key the corpus does not have is malformed.
mapfile -t entries < <(awk '
  /^[[:space:]]*(#|$)/ { next }
  /^\[\[repository\]\]$/ { if (n++) print name, url, commit, last; name = url = commit = ""; last = "-"; lasted = 0; next }
  match($0, /^(name|url|commit) = "[^"]*"$/) {
    value = $0; sub(/^[a-z]+ = "/, "", value); sub(/"$/, "", value)
    if ($1 == "name") name = value; else if ($1 == "url") url = value; else commit = value
    next
  }
  n && /^last-runner = "[^" ]+"$/ && !lasted++ { last = $3; gsub(/"/, "", last); next }
  { print "malformed: " $0; exit }
  END { if (n) print name, url, commit, last }
' "$corpus" 2>/dev/null) || die "$corpus: unreadable"
((${#entries[@]})) || die "$corpus: no repository"
failed=0 seen_names=() kept_entry=""
# The commit the corpus pins for the last runner of a release, by the release
# (TEST-parity-runs-as-declared-check): the kept one's alone.
declare -A last_runner_at=()
for entry in "${entries[@]}"; do
  read -r name url commit last extra <<< "$entry"
  [[ "$name" =~ ^[a-z0-9-]+$ && -n "$url" && "$commit" =~ ^[0-9a-f]{40}$ && -n "$last" && -z "$extra" ]] \
    || die "$corpus: an entry needs a name of [a-z0-9-], a url, and a 40-hex commit: '$entry'"
  [[ "$last" == - || "$last" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] \
    || die "$corpus: the repository '$name' has the last runner '$last', not a release v<major>.<minor>.<patch>"
  # A name is the directory of its tree in the cache.
  _contains "$name" "${seen_names[@]}" && die "$corpus: the repository '$name' is named twice"
  seen_names+=("$name")
  if [[ "$last" == "$LAST_RUNNER" ]]; then
    [[ -z "$kept_entry" ]] || die "$corpus: two entries carry 'last-runner = \"$last\"'; one entry alone may"
    kept_entry="$name $url $commit" last_runner_at["$last"]="$commit"
  else
    echo "Parity check: $name — the corpus keeps the tree of the last runner of $LAST_RUNNER alone (API-releases-from-v0-15-0 §8); this entry is refused, never compared" >&2
    failed=1
  fi
done
if [[ -z "$kept_entry" ]]; then
  echo "Parity check: $corpus — no entry carries 'last-runner = \"$LAST_RUNNER\"', the one tree the corpus keeps" >&2
  failed=1
fi

# The number of scenarios that run at once: PARITY_JOBS, or one per processor.
jobs_max="${PARITY_JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)}"
[[ "$jobs_max" =~ ^[1-9][0-9]*$ ]] || die "PARITY_JOBS is '$jobs_max', not a number of jobs"

if [[ -z "$nuc" ]]; then
  (cd "$ROOT" && cargo build --locked -q) || { echo "Parity check: nuc could not be built" >&2; exit 1; }
  nuc="${CARGO_TARGET_DIR:-$ROOT/target}/debug/nuc"
fi

work="$(mktemp -d)"
# kill_tree <pid> — stop the process and every process it started, the deepest first, so that no
# bash script or nuc of a part runs on after the harness: one left running would write into a
# cached tree or into $work after the trap removed it.
kill_tree() {
  local child
  for child in $(pgrep -P "$1" 2>/dev/null); do kill_tree "$child"; done
  kill "$1" 2>/dev/null
}
# stop_jobs — stop every comparison still running, with what it started, and wait for them.
stop_jobs() {
  local job
  for job in $(jobs -p); do kill_tree "$job"; done
  wait
}
# A run stopped stops its comparisons and what they started.
trap 'stop_jobs; rm -rf "$work"' EXIT
# cgit <dir> <argument>... — git on a repository of the harness's own. No maintenance starts after a
# fetch (GIT_ENV, above): it would run on in the background and could rewrite the shallow file,
# which can fail the next fetch.
cgit() { git -c core.hooksPath=/dev/null -c core.fsmonitor=false -C "$@"; }

# --take-ups: the replay of the take-ups alone (API-upgrade-from-v0-15-0).
if ((take_ups_only)); then
  take_up_replays "$nuc" "$work" "$cache"
  rc=$?
  ((rc)) && echo "Parity check FAILED." >&2
  exit "$rc"
fi

# The tree of the kept entry, in the cache, and the URL of the template it is read from.
tree_dir="" template_url=""
# fill_cache <name> <url> <commit> — the tree of the entry in the cache, fetched where the cache
# lacks it and reset to the commit; fails and names why where it cannot be.
fill_cache() {
  local dir="$cache/$1"
  if [[ "$(cgit "$dir" rev-parse -q --verify HEAD 2>/dev/null)" != "$3" ]]; then
    if ! { rm -rf "$dir" && mkdir -p "$dir" && cgit "$dir" init -q \
      && cgit "$dir" fetch -q --depth 1 "$2" "$3" \
      && cgit "$dir" checkout -q --detach FETCH_HEAD; }; then
      echo "Parity check: $1 — the cache could not be filled from $2 at $3" >&2
      return 1
    fi
  fi
  if ! { cgit "$dir" reset -q --hard "$3" && cgit "$dir" clean -q -fdx; }; then
    echo "Parity check: $1 — the cache could not be reset to $3" >&2
    return 1
  fi
}
# check_blobs <list> [tables] — the pins of a list of blobs of the template's fixture tables: each
# line '<release> <blob> <file>' of the list names the blob of scripts/fixtures/<file> at the
# release's tag of the template, which a repository of its own in the cache fetches from the
# corpus's template where it lacks the tag. A release whose last runner the corpus pins is read at
# that commit, in place of its tag (TEST-tables-copied-from-last-runner §2). A tag it cannot read
# fails, and so does a blob the tag does not hold; no tree of that release need be pinned. With
# tables, a file may also be a host adapter's table, named 'host/<host>/fixtures/<file>' and read
# at scripts/<that path>. TABLE_BLOBS pins the copies under tests/tables/, with tables, and
# PASS_BLOBS those under tests/passes/ of the tables of the scripts nuc gate passes
# (API-gate-runs-runner-lists). A malformed or missing list exits 2.
check_blobs() {
  local list="$1" line release blob file extra at tags="$cache/.tables" ref held pin where
  local form='^[A-Za-z0-9._-]+$' host='^$'
  [[ "${2:-}" == tables ]] && host='^(host/[A-Za-z0-9_-]+/fixtures)/[A-Za-z0-9._-]+$'
  [[ -f "$list" ]] || { echo "Parity check: $list — not found" >&2; exit 2; }
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" || "$line" == "#"* ]] && continue
    read -r release blob file extra <<< "$line"
    if ! [[ "$release" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ && "$blob" =~ ^[0-9a-f]{40}$ \
      && ("$file" =~ $form || "$file" =~ $host) && -z "$extra" ]]; then
      echo "Parity check: $list — the line '$line' is not '<release> <blob> <file>'" >&2
      exit 2
    fi
    pins=$((pins + 1))
    where="scripts/fixtures/$file"
    [[ "$file" =~ $host ]] && where="scripts/$file"
    if [[ -z "$template_url" ]]; then
      echo "Parity check: $list — no tree of the template in the corpus to read $release from" >&2
      failed=1
      return
    fi
    ref="refs/tags/$release" held="the tag $release" pin="${last_runner_at[$release]:-}"
    [[ -n "$pin" ]] && ref="refs/last-runner/$release" held="the last runner of $release, $pin,"
    at="$(cgit "$tags" rev-parse -q --verify "$ref^{commit}" 2> /dev/null)"
    if [[ -z "$at" || ( -n "$pin" && "$at" != "$pin" ) ]]; then
      if ! { { [[ -d "$tags/.git" ]] || { mkdir -p "$tags" && cgit "$tags" init -q; }; } \
        && cgit "$tags" fetch -q --depth 1 "$template_url" "+${pin:-$ref}:$ref"; } 2> /dev/null; then
        echo "Parity check: $list — $held cannot be read from $template_url" >&2
        failed=1
        continue
      fi
    fi
    at="$(cgit "$tags" rev-parse -q --verify "$ref:$where" 2> /dev/null)"
    if [[ "$at" != "$blob" ]]; then
      if [[ -n "$pin" ]]; then
        echo "Parity check: $list — $file is not the blob the last runner of $release, $pin, holds at $where (${at:-none there})" >&2
      else
        echo "Parity check: $list — $file is not the blob $release holds at $where (${at:-none there})" >&2
      fi
      failed=1
    fi
  done < "$list"
}
if [[ -n "$kept_entry" ]]; then
  read -r name url commit <<< "$kept_entry"
  if ! fill_cache "$name" "$url" "$commit"; then
    failed=1
  elif ! name_release "$cache/$name/README.md" "$LAST_RUNNER"; then
    echo "Parity check: $name — its README has no 'Template release' line to name $LAST_RUNNER on" >&2
    failed=1
  else
    tree_dir="$cache/$name" template_url="$url"
  fi
fi
# The preparation ends here: the tables read, nuc at hand, built where --nuc names none, and the
# tree fetched and reset; the seconds count from the harness's start. As each part, it names them
# only where it passed.
((failed)) || echo "Parity check: the preparation — the tables read, nuc at hand, and the last runner of $LAST_RUNNER ready ($SECONDS s)."

# Each part below ends, where it passes, in a line that names its seconds; the failures of the
# parts before it are kept aside meanwhile, so that its own alone decide whether it passed.
if ((whole)); then
  start="$SECONDS" before="$failed" failed=0 pins=0
  check_blobs "$TABLE_BLOBS" tables
  check_blobs "$PASS_BLOBS"
  ((failed)) || echo "Parity check: the pins of the blob lists — $pins pin(s), each the blob the tag of its release, or the commit of its last runner, holds ($((SECONDS - start)) s)."
  failed=$((failed | before))
fi

# The files a release without scripts/ moves, '<release> <old path> <new path>' each: the variant
# without scripts/ of its last runner has each at its new path
# (TEST-parity-runs-as-declared-check). PARITY_MOVES names others, for
# scripts/test-check-parity.sh.
read -r -a LAST_RUNNER_MOVES <<< "${PARITY_MOVES:-v0.15.0 scripts/budget.txt docs/budget.txt}"

# The minimum nuc a release without scripts/ names in its nuc.toml, '<release> <minimum>' each:
# the first release of nuc that carries its list. The variant of the tag's check names it
# (TEST-parity-runs-as-declared-check). PARITY_MINIMUM names others, for
# scripts/test-check-parity.sh.
read -r -a LAST_RUNNER_MINIMUM <<< "${PARITY_MINIMUM-v0.15.0 0.12.0}"

# The Feature of nuc a release without scripts/ pins in its Dev Container lock, '<release>
# <version> <digest>' each: the Feature of the first nuc that carries its list, as hivevm/features
# published it. The variant of the tag's check names it in the entry of LOCK_ENTRY
# (TEST-parity-runs-as-declared-check). PARITY_LOCK names others, for scripts/test-check-parity.sh.
read -r -a LAST_RUNNER_LOCK <<< "${PARITY_LOCK-v0.15.0 0.12.0 sha256:843237263e02687be8911e8ef846b934d3151a634156c4cf35982f74273bee16}"
LOCK_FILE=.devcontainer/devcontainer-lock.json
LOCK_ENTRY=ghcr.io/hivevm/features/nuc:0

# move_lock <file> <version> <digest> — the entry LOCK_ENTRY of the Dev Container lock in the file
# names the version, and the digest in its 'resolved' and 'integrity'; every other line stays. The
# entry opens on a line of its own and ends at the next line with a '}'. It fails where the entry
# is missing, stands on one line, or lacks one of its three values or holds one twice.
move_lock() {
  awk -v key="\"$LOCK_ENTRY\": {" -v version="$2" -v digest="$3" -v image="${LOCK_ENTRY%:*}" '
    index($0, key) { found++; inside = 1; if (index(substr($0, index($0, key) + length(key)), "}")) odd = 1; print; next }
    inside && /"version": "[^"]*"/ { sub(/"version": "[^"]*"/, "\"version\": \"" version "\""); v++ }
    inside && /"resolved": "[^"]*"/ { sub(/"resolved": "[^"]*"/, "\"resolved\": \"" image "@" digest "\""); r++ }
    inside && /"integrity": "[^"]*"/ { sub(/"integrity": "[^"]*"/, "\"integrity\": \"" digest "\""); i++ }
    inside && /}/ { inside = 0 }
    { print }
    END { exit !(found == 1 && !odd && v == 1 && r == 1 && i == 1) }
  ' "$1" > "$1.moved" && mv "$1.moved" "$1"
}

# without_scripts <repo> <release> <commit> — the tree object of the variant without scripts/ of
# the commit, the last runner of the release, written into the repository: its tree without
# scripts/, each file the release moves at its new path, CONTRIBUTING.md without the layout entry
# of scripts/, nuc.toml's minimum the one the release names, the Dev Container lock's entry of the
# Feature of nuc at the one it names, and the README's 'Template release' line naming the release;
# nothing where one of them cannot be made.
without_scripts() {
  local repo="$1" release="$2" commit="$3" index readme layout config lock mode blob i tree=""
  index="$(mktemp)" readme="$(mktemp)" layout="$(mktemp)" config="$(mktemp)" lock="$(mktemp)"
  # shellcheck disable=SC2329 # run below
  made() {
    local at
    GIT_INDEX_FILE="$index" cgit "$repo" read-tree "$commit^{tree}" || return 1
    GIT_INDEX_FILE="$index" cgit "$repo" rm -q -r --cached --ignore-unmatch -- scripts || return 1
    for ((i = 0; i + 2 < ${#LAST_RUNNER_MOVES[@]}; i += 3)); do
      [[ "${LAST_RUNNER_MOVES[i]}" == "$release" ]] || continue
      at="$(cgit "$repo" ls-tree "$commit" -- "${LAST_RUNNER_MOVES[i + 1]}")" || return 1
      [[ -n "$at" ]] || continue
      read -r mode _ blob _ <<< "$at"
      GIT_INDEX_FILE="$index" cgit "$repo" update-index --add \
        --cacheinfo "$mode,$blob,${LAST_RUNNER_MOVES[i + 2]}" || return 1
    done
    mode="" blob=""
    read -r mode _ blob _ < <(cgit "$repo" ls-tree "$commit" -- CONTRIBUTING.md)
    if [[ -n "$blob" ]]; then
      cgit "$repo" cat-file blob "$blob" > "$layout" && drop_layout_entry "$layout" || return 1
      blob="$(cgit "$repo" hash-object -w -- "$layout")" || return 1
      GIT_INDEX_FILE="$index" cgit "$repo" update-index --cacheinfo "$mode,$blob,CONTRIBUTING.md" || return 1
    fi
    for ((i = 0; i + 1 < ${#LAST_RUNNER_MINIMUM[@]}; i += 2)); do
      [[ "${LAST_RUNNER_MINIMUM[i]}" == "$release" ]] || continue
      mode="" blob=""
      read -r mode _ blob _ < <(cgit "$repo" ls-tree "$commit" -- nuc.toml)
      [[ -n "$blob" ]] && cgit "$repo" cat-file blob "$blob" > "$config" || return 1
      grep -qE '^minimum = "[^"]*"' "$config" || return 1
      awk -v to="minimum = \"${LAST_RUNNER_MINIMUM[i + 1]}\"" \
        '!done && /^minimum = "[^"]*"/ { sub(/^minimum = "[^"]*"/, to); done = 1 } { print }' \
        "$config" > "$config.raised" \
        && mv "$config.raised" "$config" || return 1
      blob="$(cgit "$repo" hash-object -w -- "$config")" || return 1
      GIT_INDEX_FILE="$index" cgit "$repo" update-index --cacheinfo "$mode,$blob,nuc.toml" || return 1
    done
    for ((i = 0; i + 2 < ${#LAST_RUNNER_LOCK[@]}; i += 3)); do
      [[ "${LAST_RUNNER_LOCK[i]}" == "$release" ]] || continue
      mode="" blob=""
      read -r mode _ blob _ < <(cgit "$repo" ls-tree "$commit" -- "$LOCK_FILE")
      [[ -n "$blob" ]] && cgit "$repo" cat-file blob "$blob" > "$lock" || return 1
      move_lock "$lock" "${LAST_RUNNER_LOCK[i + 1]}" "${LAST_RUNNER_LOCK[i + 2]}" || return 1
      blob="$(cgit "$repo" hash-object -w -- "$lock")" || return 1
      GIT_INDEX_FILE="$index" cgit "$repo" update-index --cacheinfo "$mode,$blob,$LOCK_FILE" || return 1
    done
    mode="" blob=""
    read -r mode _ blob _ < <(cgit "$repo" ls-tree "$commit" -- README.md)
    [[ -n "${blob:-}" ]] && cgit "$repo" cat-file blob "$blob" > "$readme" || return 1
    name_release "$readme" "$release" || return 1
    blob="$(cgit "$repo" hash-object -w -- "$readme")" || return 1
    GIT_INDEX_FILE="$index" cgit "$repo" update-index --cacheinfo "$mode,$blob,README.md" || return 1
    tree="$(GIT_INDEX_FILE="$index" cgit "$repo" write-tree)"
  }
  made > /dev/null 2>&1 || tree=""
  rm -f "$index" "$readme" "$readme.named" "$layout" "$layout.dropped" "$config" "$config.raised" \
    "$lock" "$lock.moved"
  [[ -n "$tree" ]] && echo "$tree"
}

# release_tags — for each release whose last runner the corpus pins, its tag, once the template
# has it: the tag's commit merges the pin, its first parent, and a hand-off, whose one parent is
# the release commit, whose one parent is the pin. The tree of each of the three is the variant
# without scripts/ of the pin, so the hand-off's diff is empty (TEST-parity-runs-as-declared-check).
# A release without its tag yet passes. The tag and the pin are read into the repository of the
# copies of the tables in the cache (TEST-parity-runs-as-declared-check).
release_tags() {
  local release pin tags="$cache/.tables" listed parents first second extra inner want got
  local commit tree name release_commit
  for release in "${!last_runner_at[@]}"; do
    pin="${last_runner_at[$release]}" tagged=$((tagged + 1))
    if [[ -z "$template_url" ]]; then
      echo "Parity check: the tag $release — no tree of the template in the corpus to read it from" >&2
      failed=1
      continue
    fi
    if ! { { [[ -d "$tags/.git" ]] || { mkdir -p "$tags" && cgit "$tags" init -q; }; } \
      && listed="$(cgit "$tags" ls-remote --tags "$template_url" "refs/tags/$release")"; } 2> /dev/null; then
      echo "Parity check: the tag $release — the tags of $template_url cannot be read" >&2
      failed=1
      continue
    fi
    [[ -z "$listed" ]] && continue
    if ! { cgit "$tags" fetch -q --depth 4 "$template_url" "+refs/tags/$release:refs/release-tag/$release" \
      && cgit "$tags" fetch -q --depth 1 "$template_url" "+$pin:refs/last-runner/$release"; } 2> /dev/null; then
      echo "Parity check: the tag $release — it, or the last runner $pin, cannot be read from $template_url" >&2
      failed=1
      continue
    fi
    parents="$(cgit "$tags" rev-list --parents -n 1 "refs/release-tag/$release^{commit}" 2> /dev/null)"
    first="" second="" extra=""
    read -r _ first second extra <<< "$parents"
    if [[ "$first" != "$pin" || -z "$second" || -n "$extra" ]]; then
      echo "Parity check: the tag $release — its commit has the parent(s) '${parents#* }', not a merge of the last runner $pin and a hand-off on its release commit" >&2
      failed=1
      continue
    fi
    release_commit="" extra=""
    read -r _ release_commit extra < <(cgit "$tags" rev-list --parents -n 1 "$second" 2> /dev/null)
    if [[ -z "$release_commit" || -n "$extra" ]]; then
      echo "Parity check: the tag $release — its second parent $second has the parent(s) '$release_commit${extra:+ $extra}', not one release commit" >&2
      failed=1
      continue
    fi
    inner="" extra=""
    read -r _ inner extra < <(cgit "$tags" rev-list --parents -n 1 "$release_commit" 2> /dev/null)
    if [[ "$inner" != "$pin" || -n "$extra" ]]; then
      echo "Parity check: the tag $release — its release commit $release_commit has the parent(s) '$inner${extra:+ $extra}', not the last runner $pin alone" >&2
      failed=1
      continue
    fi
    want="$(without_scripts "$tags" "$release" "$pin")"
    got="$(cgit "$tags" rev-parse -q --verify "refs/release-tag/$release^{tree}" 2> /dev/null)"
    if [[ -z "$want" ]]; then
      echo "Parity check: the tag $release — the variant without scripts/ of $pin cannot be made" >&2
      failed=1
    else
      for commit in "refs/release-tag/$release" "$second" "$release_commit"; do
        case "$commit" in
          refs/*) name="its tree" ;;
          "$second") name="the tree of its hand-off $second" ;;
          *) name="the tree of its release commit $release_commit" ;;
        esac
        tree="$(cgit "$tags" rev-parse -q --verify "$commit^{tree}" 2> /dev/null)"
        [[ "$tree" == "$want" ]] && continue
        echo "Parity check: the tag $release — $name is not the variant without scripts/ of $pin; it differs at: $(cgit "$tags" diff-tree -r --name-only "$want" "$tree" | paste -sd ' ')" >&2
        failed=1
        break
      done
    fi
  done
}
if ((whole)); then
  start="$SECONDS" before="$failed" failed=0 tagged=0
  release_tags
  ((failed)) || echo "Parity check: the tags of the releases without scripts/ — $tagged release(s), each without its tag yet, or its tag a merge of its last runner and the variant without scripts/ on it with its hand-off ($((SECONDS - start)) s)."
  failed=$((failed | before))
fi

# The parts on the tree of the last runner: the sensor scenarios (API-sensors-ported-to-the-list),
# the branch scenarios (API-branch-commands-keep-remote-hooks), and nuc gate on its variant without
# scripts/ against the runner on the tree (TEST-parity-runs-as-declared-check). Without the tree,
# its failure is named above.
if ((whole)) && [[ -n "$tree_dir" ]]; then
  SENSOR_JOBS="$jobs_max" sensor_scenarios "$nuc" "$work" "$tree_dir" || failed=1
  BRANCH_JOBS="$jobs_max" branch_scenarios "$nuc" "$work" "$tree_dir" || failed=1
  start="$SECONDS"
  if gate_without_scripts "$nuc" "$work" "${kept_entry%% *}" "$tree_dir" "$LAST_RUNNER"; then
    echo "Parity check: the gate without scripts/ — nuc gate on the variant without scripts/ agrees with the runner ($((SECONDS - start)) s)."
  else
    failed=1
  fi
fi

# The replay of the take-ups (API-upgrade-from-v0-15-0).
if ((whole)); then
  take_up_replays "$nuc" "$work" "$cache"
  case $? in 0) ;; 2) exit 2 ;; *) failed=1 ;; esac
fi

if ((failed)); then
  echo "Parity check FAILED." >&2
  exit 1
fi
slice=""
((whole)) || slice=", shard $shard, which runs no part"
echo "Parity check passed (the last runner of $LAST_RUNNER at ${kept_entry##* }$slice, rules: ${ported:-none}; $SECONDS s)."
if ((stamping)) && [[ -n "$inputs" && "$(parity_inputs)" == "$inputs" ]]; then
  mkdir -p "${STAMP%/*}" && printf '%s\n' "$inputs" > "$STAMP"
fi
