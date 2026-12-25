#!/usr/bin/env bash
#
# Parity harness (TEST-parity-runs-as-declared-check). Verifies: Q-1 Q-2
#
# Runs the bash checks a repository of the corpus carries and nuc on the same tree, and fails on
# any difference in their findings or their exit status. The corpus is tests/parity/corpus.toml:
# each repository by URL and commit, fetched into an ignored cache under .scratch/parity/; a
# cache that cannot be filled fails the harness, never skips the repository (Q-1). A tree whose
# README names a template release before v0.14.2, or none, is refused and never compared, but for
# the one entry with the key 'hooks = true', the template at v0.11.1, on which the hook scenarios
# alone run: an entry with the key at another release fails, and so does a second one. An entry
# with the key 'last-runner' pins the template's commit whose runner a release without scripts/
# is cut from: its copy's README names that release before any comparison, and the pins of that
# release are read at the commit (TEST-parity-runs-as-declared-check); a second entry of the same
# release fails. Once the template has the release's tag, the harness fails unless the tag's commit
# merges the pin, its first parent, and a hand-off whose one parent is the release commit, whose one
# parent is the pin. The three trees are the variant without scripts/ of the pin: each file the
# release moves at its new path, nuc.toml's minimum and the Dev Container lock's entry of the
# Feature of nuc moved, and the README naming the release (release_tags). The last shard also
# builds that variant of each last runner and runs nuc gate there with git alone on the PATH,
# against the runner on the entry's tree, label by label (gate_without_scripts of
# scripts/lib/gate-parity.sh).
#
# Each tree is compared as pinned and on each variant of tests/parity/variants.tsv that is for it:
# an edit that makes a ported rule fire, applied to a copy in a directory of the harness's own,
# never to the cache. A variant is for the trees it names, or for every tree when it names none.
# Its edits are made in their order; one may create the branch main at the copy's HEAD, so that
# the variant's other edits are a change against the merge base with main.
# It fails on a tree it is for where its edit does not apply, or where bash reports no finding of
# its rule, since agreement on a rule that never fires decides nothing; so does one that names a
# tree the corpus lacks.
#
# The comparisons run in parallel, one job per processor or PARITY_JOBS, and their outputs follow
# in the order of the corpus and the variants, after what the preparation of the trees reports,
# such as a refused tree; so do the sensor scenarios, in the order of the trees and the rows. Every
# run computes every tree and variant anew. With --shard <k>/<n>, a run makes only its share of the
# comparisons: each tree as pinned and each variant for it is one, in the order of the corpus, each
# tree as pinned first and then its variants, and the n shards take contiguous slices of that
# sequence of about equal cost. A comparison costs the 'cost' of its tree in the corpus.
# WHOLE_COST, the seconds of the parts that read all the template's trees at once, the pins of the
# copied fixture tables, the releases a rule's check changed at, the sensor scenarios, the branch
# scenarios, the gate scenarios, the hook scenarios, and the replay of the take-ups, which run in
# the last shard alone, n/n, is appended at the end of the sequence.
# The deal reads the corpus and the variants alone, so that every shard deals the same, a tree it
# refuses or cannot fetch included. A slice that starts inside a tree also compares that tree as
# pinned, since its variants are measured against it, but reports that comparison only where it is
# its own; the n runs from 1/n to n/n report every comparison once, on as many machines, and a
# shard fails only on its own. A variant whose tree as pinned gave no whole bash output fails.
# Every shard fills and checks the whole cache, so that a malformed corpus, a tree it refuses or
# cannot fetch, a variant that names a tree the corpus lacks, and a gate scenario that names a tree
# the corpus has no template tree of are reported by and fail each.
# For each repository and each variant:
#   1. The bash scripts with a ported rule run in the tree, one after the other, with the
#      environment cleared to PATH, HOME, LC_ALL=C, and that of a pull request into main marked
#      ready (CI_ENV): scripts/check-docs.sh and scripts/check-traceability.sh (BASH_CHECKS),
#      whose findings are their '  - ' lines; scripts/check-hooks.sh,
#      scripts/check-devcontainer.sh, scripts/check-budget.sh, scripts/check-boundary.sh, and
#      scripts/host/github/check-github.sh where the tree has them, whose findings are their
#      '  - ' lines too; and scripts/check-shell.sh where it
#      has the rule shell/mode, whose findings are its lines that end in a key of shell/. Their
#      outputs are read as one, and bash fails when either fails; a tree that lacks one of them,
#      or a script that fails without a finding, fails the harness.
#   2. nuc runs 'check' on the tree, with a nuc.toml the harness writes beside it, ignored through
#      the cache's .git/info/exclude, that turns on every rule the table maps to. Where the tree
#      has a nuc.toml of its own, the harness's keeps its minimum and its hook/ rules, which
#      check-hooks.sh holds; the bash checks run after it is written, and read the same file.
#   3. The findings are normalized to (rule ID, file, line) by tests/parity/normalize.tsv and
#      compared as sets. A bash message no row matches is a difference; one a row maps to '-' is
#      a check not ported yet, left out. The exit status is compared for the ported rules: nuc
#      exits 1 exactly when bash reports a finding of a ported rule, and never 2.
#
# The bash check of a rule changes between the template's releases where tests/parity/releases.tsv
# says, and nowhere else: each function it names is compared, comment lines left out, across the
# trees of the corpus that are the template's, those that still carry TEMPLATE-SETUP.md, in the
# order of their releases. A change the table does not list, or one it lists that the trees do not
# show, fails the harness and names the rule; tests/releases.rs holds the rules to the table
# (API-releases-nuc-knows). A tree whose script lacks the function has no such check,
# and its body counts as empty, so the release a check comes or goes at is a change. A row of a
# sensor compares the libraries under scripts/lib/ its script sources as well, each whole, and a
# change of one the table does not list names the library. A release the table names that is
# later than every tree of the template is ahead of the corpus and not compared. Any other release
# it names that no tree of the template carries fails: the corpus must pin a tree of each release
# at which a check or sensor changed
# (API-releases-nuc-knows §8), as a later tree cannot
# tell the change of a release between two trees from that of another. A function no tree has
# fails, unless its row names a release ahead of the corpus. A sensor that moved names its paths,
# the first a tree has being its script there, and the move is a change. With fewer than two trees
# of the template there is nothing to compare. A helper the function calls is compared only where
# the row names it too, the functions separated by commas.
#
# Before the comparisons, each blob of tests/tables.blobs, the pins of the copies of the
# template's fixture tables under tests/tables/, is held to the blob the template's tag of its
# release has at scripts/fixtures/, or a host adapter's at its path under scripts/, fetched from
# the corpus's template into the cache
# (TEST-tables-copied-from-last-runner), and so is each blob of tests/passes.blobs, the pins of the
# copies
# under tests/passes/ of the tables of the scripts nuc gate passes without arguments
# (API-gate-runs-runner-lists). So is each blob of src/gate.blobs, the template's scripts
# that nuc gate runs in-process, to the blob its release's tag has at scripts/
# (API-gate-runs-runner-lists),
# with the libraries each sources and the scripts it runs by bash,
# and each blob of src/gate.host.blobs, the library of the host
# loop nuc gate reads, to the blob its release's tag has at scripts/lib/host.sh
# (API-gate-runs-runner-lists).
#
# Each comparison also runs the sensors nuc ports on the tree or variant, and the last shard runs
# the sensor scenarios on the template's trees, through scripts/lib/sensor-parity.sh
# (API-sensors-ported-to-the-list). The last shard also runs the branch scenarios through
# scripts/lib/branch-parity.sh (API-branch-commands-keep-remote-hooks): each subcommand of
# nuc branch and the script it ports on fixture repositories with a local bare remote, compared on
# the state each leaves.
#
# The last shard also runs the gate scenarios through scripts/lib/gate-parity.sh
# (API-gate-runs-runner-lists): each row of
# tests/parity/gates.tsv on a fixture repository of each template tree of the corpus, built from
# the tree's HEAD with its scripts stubbed but those nuc gate runs in-process and the libraries,
# run by the tree's scripts/check-all.sh and by nuc gate, and compared on the exit status and on
# each check's result, passed, failed, or skipped, a script of the runner's host loop by the label
# the loop gives it. A self-test nuc gate leaves to CI agrees where the runner's run of it passes
# or the runner skips it in changed mode. Wording, order, and timings are not compared, and a
# scenario whose runner does not fail the labels its row names, or skips nothing with --changed,
# fails.
#
# Then the hook scenarios run on the tree of the hooks' entry alone, the template at v0.11.1,
# through scripts/lib/hook-parity.sh (TEST-hook-scenarios-on-bash-hooks): each scenario of
# tests/parity/hook-scenarios.sh through git, with the tree's bash hook and with the reference shim
# and nuc, compared as that file says. A corpus without that entry has no tree for them and fails.
#
# Last, the last shard replays the take-ups of tests/parity/take-ups.tsv through
# scripts/lib/take-up-parity.sh (API-upgrade-across-the-cut): 'nuc upgrade' on the commit
# before each take-up, compared with the take-up a human committed. Every shard reads its tables
# before any comparison runs, so that a malformed table fails each. --take-ups runs the replay
# alone.
#
# Each part a run makes ends, where it passes, in a line that names its seconds, '(<n> s)' before
# its last period: the preparation, from the harness's start until the trees are ready, the pins
# of the blob lists, the rules on each tree and its variants, the releases a check changed at, the
# sensor scenarios, the branch scenarios, the gate scenarios, the hook scenarios, and the take-ups.
# A shard names those it runs, the comparisons only where it holds one, and the parts that read
# all the template's trees only in the last shard; the line that passes the run names its seconds.
# The sensors a comparison runs on its tree or variant are part of that comparison's seconds.
# After the comparisons, a line for each tree names the seconds of the jobs of its comparisons the
# run reports, added up, though up to PARITY_JOBS of them ran at once. The header of
# tests/parity/corpus.toml says how the cost of a tree comes from these lines.
#
# The tree of the corpus runs its own bash scripts: the corpus is pinned by commit, and a pull
# request that moves a pin is reviewed like code. nuc is built from the working tree by
# 'cargo build --locked'; the harness is a test of the build, as scripts/check-build.sh is
# (SEC-gates-run-a-released-nuc).
#
# Run as scripts/check-all.sh runs it, with no option but --root, and outside CI, the harness
# leaves the comparison out where the change against the merge base with main is documentation
# it does not read: each path that differs in the working tree, or that git does not track, is
# under docs/ or a file *.md at the top, but none is under docs/adr/, docs/GLOSSARY.md, AGENTS.md,
# or README.md. The sensor scenarios copy the first three into their trees. It says so and passes,
# as nothing it reads moved. Without a merge base, on main at its merge base, with no path
# changed, under CI, or with PARITY_ALWAYS set to any value, it runs.
#
# Pure bash + coreutils/git/awk, and cargo for the build. Usage:
#     scripts/check-parity.sh [--root <dir>] [--corpus <file>] [--cache <dir>] [--nuc <binary>]
#                             [--variants <file>] [--no-hooks] [--shard <k>/<n>]
#     scripts/check-parity.sh [--root <dir>] [--nuc <binary>] --hooks <template tree>...
#     scripts/check-parity.sh [--root <dir>] [--cache <dir>] [--nuc <binary>] --take-ups
#     scripts/check-parity.sh --compare <bash output> <bash exit> <nuc output> <nuc exit>
#     scripts/check-parity.sh --sense-compare <sensor> <release> <bash output> <bash exit>
#                             <nuc output> <nuc exit>
#     scripts/check-parity.sh --branch-compare <bash state> <nuc state>
#     scripts/check-parity.sh --branch-scenarios <nuc> <template tree>...
#     scripts/check-parity.sh --gate-compare <runner> <runner output> <runner exit> <gate output>
#                             <gate exit>
#     scripts/check-parity.sh --gate-scenarios <nuc> <template tree>...
# --root names the repository whose corpus, tables, and build it reads, this one by default; the
# harness changes into it, so a relative path given to an option or in PARITY_TABLE or
# PARITY_RELEASES is read from that root, not from the directory it was called in.
# --nuc runs the given binary instead of building one; --no-hooks leaves the hook scenarios out;
# --hooks runs them alone, on the trees given; --shard runs one of n shares of the comparisons;
# --compare compares one pair of outputs, --sense-compare one pair of a sensor's, and
# --branch-compare one pair of the states a subcommand of nuc branch and its script left, and
# --branch-scenarios runs the branch scenarios alone with the given nuc on the given trees, for
# scripts/test-check-parity.sh; --gate-compare compares the outputs of one run of a runner and of
# nuc gate, and --gate-scenarios runs the gate scenarios alone with the given nuc on the given
# trees, each named by its directory, PARITY_JOBS at once, for the same. PARITY_GATE_TABLE and
# PARITY_GATE_SCENARIOS name other files of the gate scenarios. PARITY_TABLE names
# another normalization table, PARITY_RELEASES another table of releases, PARITY_TABLE_BLOBS
# another list of the blobs of the copied fixture tables, PARITY_PASS_BLOBS another list of the
# blobs of the copied tables of the scripts nuc gate passes, PARITY_GATE_BLOBS another list of the
# blobs of the scripts nuc gate runs in-process, PARITY_GATE_HOST_BLOBS another list of the blobs
# of the library of the host loop, PARITY_JOBS the number of comparisons,
# and of sensor scenarios, that run at once, and PARITY_WHOLE_COST other seconds for the parts the
# last shard alone runs. PARITY_ALWAYS runs the comparison on a change that is documentation alone.
# Exit code 0 when every repository and variant agrees, or when a change that is documentation
# alone leaves the comparison out, 1 on a difference, a refused tree, a variant that fits no tree
# or does not fire, a cache that cannot be filled, a pin of a copied table or of a script nuc gate
# runs in-process that the template's tag does not bear out, or a take-up that differs or cannot
# be replayed, or a gate scenario that differs, does not reach its state, cannot be built, or names
# a tree the corpus has no template tree of, 2 on a missing or malformed list of pins, a malformed
# corpus, table, variants file, table of the gate scenarios, or table of the take-ups, a cost of a
# tree that is no number of seconds above 0, a PARITY_JOBS that is no number of jobs, a
# PARITY_WHOLE_COST that is none, a shard that is not <k>/<n> with 1 <= k
# <= n, a deal of the comparisons that does not come out whole, a root that does not exist, or an
# argument it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/bash.sh"

# The harness reads the bash output byte by byte, as the checks write it under LC_ALL=C: in a
# UTF-8 locale a byte that is no UTF-8 would keep a table row from matching its message.
export LC_ALL=C

# The libraries are this script's own, wherever --root points; enter_root changes the directory.
# Its own stand under scripts/lib/, the template's under .agents/lib/.
LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")/lib" && pwd)"
AGENTS_LIB="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib" && pwd)"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/root.sh
source "$AGENTS_LIB/root.sh"
# The usage is one line, as enter_root reads which options take a value from it.
usage="scripts/check-parity.sh [--root <dir>] [--corpus <file>] [--cache <dir>] [--nuc <binary>] [--variants <file>] [--no-hooks] [--shard <k>/<n>] [--hooks <template tree>...] [--take-ups] | --inputs | --compare <bash output> <bash exit> <nuc output> <nuc exit> | --sense-compare <sensor> <release> <bash output> <bash exit> <nuc output> <nuc exit> | --branch-compare <bash state> <nuc state> | --branch-scenarios <nuc> <template tree>... | --gate-compare <runner> <runner output> <runner exit> <gate output> <gate exit> | --gate-scenarios <nuc> <template tree>..."
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
set -- "${ARGS[@]}"
TABLE="${PARITY_TABLE:-$ROOT/tests/parity/normalize.tsv}"
TABLE_BLOBS="${PARITY_TABLE_BLOBS:-$ROOT/tests/tables.blobs}"
PASS_BLOBS="${PARITY_PASS_BLOBS:-$ROOT/tests/passes.blobs}"
GATE_BLOBS="${PARITY_GATE_BLOBS:-$ROOT/src/gate.blobs}"
GATE_HOST_BLOBS="${PARITY_GATE_HOST_BLOBS:-$ROOT/src/gate.host.blobs}"
RELEASES="${PARITY_RELEASES:-$ROOT/tests/parity/releases.tsv}"

# shellcheck source-path=SCRIPTDIR source=lib/check.sh
source "$LIB/check.sh"
# shellcheck source-path=SCRIPTDIR source=../.agents/lib/pin.sh
source "$AGENTS_LIB/pin.sh"
# shellcheck source-path=SCRIPTDIR source=lib/hook-parity.sh
source "$LIB/hook-parity.sh"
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

# load_table — read the normalization table, once the arguments are read: an argument the harness
# does not read is refused before it reads anything.
load_table() {
  patterns=() rules=() modes=() places=()
  while IFS=$'\t' read -r pattern rule mode place extra; do
    [[ -z "$pattern" || "$pattern" == \#* ]] && continue
    if ! [[ -n "$rule" && ( "$mode" == "line" || "$mode" == "-" ) && -z "${extra:-}" ]] \
      || ! [[ -z "${place:-}" || "$place" == =?* || "$place" == +?* || "$place" == "@adr" \
              || "$place" == "@word" ]]; then
      die "$TABLE: the row '$pattern' is not 'pattern<TAB>rule ID<TAB>line|-[<TAB>=path|+prefix|@adr|@word]'"
    fi
    patterns+=("$pattern") rules+=("$rule") modes+=("$mode") places+=("${place:-}")
  done < "$TABLE" || die "$TABLE: unreadable"
}

# mode_of <rule> — whether the comparison keeps the line of the rule's findings: line or '-'.
mode_of() {
  local i
  for i in "${!rules[@]}"; do [[ "${rules[i]}" == "$1" ]] && { echo "${modes[i]}"; return; }; done
  echo "unknown"
}

# key <rule> <file> <line> <text> — the normalized finding: its line kept only where the table
# says so, and its text, which nuc words as the bash does.
key() {
  local line="$3"
  [[ "$(mode_of "$1")" == "line" ]] || line=""
  printf '%s\t%s\t%s\t%s\n' "$1" "$2" "$line" "$(canonical "$4")"
}

# canonical <text> — the text without the bytes that are no UTF-8 and without U+FFFD: the bash
# prints such a byte as it is, nuc shows it as U+FFFD, and both name the same byte.
canonical() {
  local text
  text="$(printf '%s' "$1" | iconv -c -f UTF-8 -t UTF-8 2>/dev/null)"
  printf '%s' "${text//$'\xef\xbf\xbd'/}"
}

# The key that ends a bash message, '[<rule>:<reason>]', as nuc's lines end.
BASH_KEY_RE=' \[([a-z0-9]+/[a-z0-9-]+):([a-z]+)\]$'

# row_of <message> <key's rule> — the row of the table the message maps to, in 'row', or none: the
# first row whose pattern it matches and whose rule is the rule of its key, else the first row whose
# pattern it matches. A message two checks word alike maps to the rule its key names.
row_of() {
  local i
  row=""
  for i in "${!patterns[@]}"; do
    [[ "$1" =~ ${patterns[i]} ]] || continue
    [[ -z "$row" ]] && row="$i"
    if [[ -n "$2" && "${rules[i]}" == "$2" ]]; then
      row="$i"
      return
    fi
    [[ -z "$2" ]] && return
  done
}

# unkeyed <message> — the bash message without its key: the table matches the wording before it.
unkeyed() {
  local msg="$1"
  [[ "$msg" =~ $BASH_KEY_RE ]] && msg="${msg% \[*\]}"
  printf '%s' "$msg"
}

# compare <label> <bash output> <bash exit> <nuc output> <nuc exit> — print the differences of
# one pair and return 1 when there are any.
compare() {
  local label="$1" bash_out="$2" bash_rc="$3" nuc_out="$4" nuc_rc="$5"
  local -a diffs=() bash_keys=() nuc_keys=() nuc_files=()
  local line msg i f best rule file n text reason bash_any=0 k key_rule row
  # The reason of each finding nuc reports, by its key; and of each the bash reports with a key,
  # whose reason is compared with nuc's. The key's rule ID is not compared, since
  # it is the one of the bash's release; it only chooses among the rows of a message two checks
  # word alike (row_of).
  local -A nuc_reasons=() bash_reasons=()
  while IFS= read -r line; do
    # The location ends before the leftmost ': <rule ID>: ' of a rule the table knows, so that a
    # path holding ': ' stays whole and a message quoting such a pair keeps it; a line without
    # one is read as before, its location up to the first colon.
    rule="" file=""
    for i in "${!rules[@]}"; do
      f="${line%%": ${rules[i]}: "*}"
      if [[ "$f" != "$line" ]] && [[ -z "$rule" || ${#f} -lt ${#file} ]]; then
        rule="${rules[i]}" file="$f"
      fi
    done
    if [[ -z "$rule" && "$line" =~ ^([^:]+(:[0-9]+)?):\ ([a-z0-9]+/[a-z0-9-]+):\  ]]; then
      file="${BASH_REMATCH[1]}" rule="${BASH_REMATCH[3]}"
    fi
    if [[ -n "$rule" ]]; then
      n="" text="${line#"$file: $rule: "}"
      # The line ends in its key, '[<rule>:<reason>]' (API-command-line-and-exits), which
      # is no part of the text compared; a finding without it is a difference.
      reason=""
      if [[ "$text" =~ \ \["$rule":([a-z]+)\]$ ]]; then
        reason="${BASH_REMATCH[1]}"
        text="${text% \["$rule":*\]}"
      else
        diffs+=("nuc reports a finding of '$rule' without its key: $line")
      fi
      [[ "$(mode_of "$rule")" == "unknown" ]] && diffs+=("nuc reports '$rule', which the table maps no message to")
      if [[ "$file" =~ ^(.*):([0-9]+)$ ]]; then file="${BASH_REMATCH[1]}" n="${BASH_REMATCH[2]}"; fi
      nuc_files+=("$file")
      # Where the table places the message by its ADR, nuc's file is cut to that ADR's key, its
      # identifier '<CAT>-<slug>'.
      for i in "${!patterns[@]}"; do
        if [[ "${rules[i]}" == "$rule" && "${places[i]}" == "@adr" && "$text" =~ ${patterns[i]} ]]; then
          if [[ "$file" =~ ^docs/adr/([A-Za-z]+-[^/]+)\.md$ ]]; then
            file="docs/adr/${BASH_REMATCH[1]}"
          fi
          break
        fi
      done
      k="$(key "$rule" "$file" "$n" "$text")"
      nuc_keys+=("$k")
      nuc_reasons["$k"]="$reason"
    else
      diffs+=("nuc output not understood: $line")
    fi
  done < "$nuc_out"
  while IFS= read -r line; do
    case "$line" in
      "  - "*)
        bash_any=1 msg="$(unkeyed "${line#  - }")" rule="" reason="" key_rule=""
        [[ "$line" =~ $BASH_KEY_RE ]] && key_rule="${BASH_REMATCH[1]}" reason="${BASH_REMATCH[2]}"
        row_of "$msg" "$key_rule"
        [[ -n "$row" ]] && { i="$row"; rule="${rules[i]}"; }
        if [[ -z "$rule" ]]; then
          diffs+=("bash message the table does not know: $msg")
        elif [[ "$rule" != "-" ]]; then
          # The location is the longest file nuc names that the message opens with, so that a
          # path holding ': ' stays whole; else the message up to its first ': '.
          file="${msg%%: *}" text="${msg#*: }" n="" best=""
          for f in "${nuc_files[@]}"; do
            if [[ "$msg" == "$f: "* || "$msg" =~ ^"$f":[0-9]+:\  ]] && ((${#f} > ${#best})); then
              best="$f"
            fi
          done
          if [[ -n "$best" ]]; then
            text="${msg#"$best"}" file="$best"
            [[ "$text" =~ ^:([0-9]+):\  ]] && file="$best:${BASH_REMATCH[1]}"
            text="${text#*: }"
          fi
          if [[ "$file" =~ ^(.*):([0-9]+)$ ]]; then
            file="${BASH_REMATCH[1]}"
            [[ "${modes[i]}" == "line" ]] && n="${BASH_REMATCH[2]}"
          fi
          # The text is the message after its location, or the whole message where the table
          # places it at a path of its own.
          case "${places[i]}" in
            =*) file="${places[i]#=}" text="$msg" ;;
            +*) file="${places[i]#+}$file" ;;
            @adr) file="docs/adr/${msg%% *}" text="$msg" ;;
            @word) file="${msg%% *}" text="${msg#* }" ;;
          esac
          k="$(key "$rule" "$file" "$n" "$text")"
          bash_keys+=("$k")
          [[ -n "$reason" ]] && bash_reasons["$k"]="$reason"
        fi
        ;;
      "" | "Documentation checks FAILED:" | "Documentation checks passed." \
        | "Traceability check FAILED:" | "Traceability check passed ("*")." ) ;;
      *) [[ "$line" =~ ^[0-9]+\ problem\(s\)\ found\.$ ]] || diffs+=("bash output not understood: $line") ;;
    esac
  done < "$bash_out"

  local only_bash only_nuc
  only_bash="$(comm -23 <(printf '%s\n' "${bash_keys[@]}" | sort -u) <(printf '%s\n' "${nuc_keys[@]}" | sort -u))"
  only_nuc="$(comm -13 <(printf '%s\n' "${bash_keys[@]}" | sort -u) <(printf '%s\n' "${nuc_keys[@]}" | sort -u))"
  while IFS= read -r line; do [[ -n "$line" ]] && diffs+=("only bash reports: ${line//$'\t'/ }"); done <<< "$only_bash"
  while IFS= read -r line; do [[ -n "$line" ]] && diffs+=("only nuc reports: ${line//$'\t'/ }"); done <<< "$only_nuc"
  for k in "${!bash_reasons[@]}"; do
    [[ -v nuc_reasons["$k"] && "${nuc_reasons["$k"]}" != "${bash_reasons["$k"]}" ]] \
      && diffs+=("nuc gives the reason '${nuc_reasons["$k"]}' where bash gives '${bash_reasons["$k"]}': ${k//$'\t'/ }")
  done

  ((bash_any || bash_rc == 0)) || diffs+=("bash exited $bash_rc without a finding")
  local expected=0
  ((${#bash_keys[@]})) && expected=1
  if [[ "$nuc_rc" != 0 && "$nuc_rc" != 1 ]]; then
    diffs+=("nuc could not decide (exit $nuc_rc): $(head -c 300 "$nuc_out.err" 2>/dev/null)")
  elif ((nuc_rc != expected)); then
    diffs+=("nuc exited $nuc_rc where bash reports $((${#bash_keys[@]})) finding(s) of the ported rules")
  fi

  if ((${#diffs[@]})); then
    echo "Parity check: $label — ${#diffs[@]} difference(s):" >&2
    printf '  - %s\n' "${diffs[@]}" >&2
    return 1
  fi
  echo "Parity check: $label — ${#bash_keys[@]} finding(s) of the ported rules, the same from bash and nuc."
}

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

# The environment of a pull request into main marked ready, in which both run, so that a check
# that reads where a change lands (check 16) speaks as it does in CI.
CI_ENV=(GITHUB_BASE_REF=main PULL_REQUEST_DRAFT=false)

# tree_config <dir> — the nuc.toml of the harness for the tree: every rule the table maps to; and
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

# ported_rules — every rule the table maps to, quoted and separated by commas, for tree_config.
ported_rules() {
  printf '%s\n' "${rules[@]}" | grep -vx -- '-' | sort -u | sed 's/.*/"&"/' | paste -sd, -
}

if [[ "${1:-}" == "--gate-scenarios" ]]; then
  (($# >= 3)) || die "--gate-scenarios takes <nuc> <template tree>..."
  load_table
  ported="$(ported_rules)"
  load_gate_tables || exit 2
  gate_names=() rc=0
  for tree in "${@:3}"; do gate_names+=("$(basename "$tree")"); done
  gate_check_trees "${gate_names[@]}" || rc=1
  gate_work="$(mktemp -d)" || exit 2
  trap 'rm -rf "$gate_work"' EXIT
  GATE_JOBS="${PARITY_JOBS:-1}" gate_scenarios "$2" "$gate_work" "${@:3}" || rc=1
  exit "$rc"
fi

if [[ "${1:-}" == "--gate-compare" ]]; then
  (($# == 6)) || die "--gate-compare takes <runner> <runner output> <runner exit> <gate output> <gate exit>"
  gate_compare "pair" "$2" "$3" "$4" "$5" "$6"
  exit
fi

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

if [[ "${1:-}" == "--compare" ]]; then
  (($# == 5)) || die "--compare takes <bash output> <bash exit> <nuc output> <nuc exit>"
  load_table
  compare "pair" "$2" "$3" "$4" "$5"
  exit
fi

# docs_only — whether the change is documentation the comparison does not read: the paths that
# differ between the merge base of HEAD with origin/main, else main, and the working tree, and
# those git does not track and does not ignore, read as scripts/check-all.sh reads them for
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
# (OPS-toolchain-checks-declared-for-gate §11): the versions of bash and git, and a hash of each
# file the
# comparison reads from this repository by its blob, tracked or untracked and not ignored. A file is
# read unless docs_only would let it pass, and nothing under .scratch/ is. A tracked file gone from
# the working tree counts by the word 'gone', a directory, such as a submodule, by the word 'dir'.
# Fails where git fails, and on a path that holds a line feed, which the list cannot carry, so
# that the comparison runs.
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

# The run scripts/check-all.sh makes, the harness given no option but --root, outside CI: the
# comparison reads the nuc built from src/, the harness, its tables and pins under tests/, the
# corpus by URL and commit, and of this repository's documentation the ADRs, the glossary, and
# AGENTS.md alone. A change to other documentation cannot move its result, so the run leaves the
# comparison out, says so, and passes. Where CI is set, the run leaves the comparison to CI's
# shards, which give the option --shard. PARITY_ALWAYS set to any value runs it here in both cases.
if (($# == 0)) && [[ -n "${CI:-}" && -z "${PARITY_ALWAYS:-}" ]]; then
  echo "Parity: skipped — CI compares the corpus in shards, each a job of its own; PARITY_ALWAYS=1 compares it here"
  exit 0
fi
if (($# == 0)) && [[ -z "${CI:-}" && -z "${PARITY_ALWAYS:-}" ]] && docs_only; then
  echo "Parity: skipped — the change is documentation the comparison does not read, $DOCS_ONLY path(s) under docs/ or *.md at the top, none under docs/adr/, docs/GLOSSARY.md, AGENTS.md, or README.md; CI runs it, and so does PARITY_ALWAYS=1 here"
  exit 0
fi
# The stamp of the last full comparison that passed outside CI
# (OPS-toolchain-checks-declared-for-gate §11). A run without options outside CI whose inputs equal
# it
# leaves the comparison out, but with PARITY_ALWAYS. Every other such run removes it first, so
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
variants="$ROOT/tests/parity/variants.tsv"
# Whether the hook scenarios run, and the trees they run on alone under --hooks.
hooks=1 hooks_only=0
# Whether the replay of the take-ups runs alone.
take_ups_only=0
hook_trees=()
# The share of the comparisons this run makes, k of n; 1/1 is all of them.
shard=1/1
# The earliest template release a tree of the corpus may carry, and the release of the one entry
# that carries the key 'hooks = true', below it (TEST-parity-runs-as-declared-check).
FLOOR=v0.14.2
HOOKS_RELEASE=v0.11.1
while (($#)); do
  case "$1" in
    --corpus) corpus="${2:-}"; shift 2 || die "--corpus takes a file" ;;
    --cache) cache="${2:-}"; shift 2 || die "--cache takes a directory" ;;
    --nuc) nuc="${2:-}"; shift 2 || die "--nuc takes a binary" ;;
    --variants) [[ -n "${2:-}" ]] || die "--variants takes a file"; variants="$2"; shift 2 ;;
    --no-hooks) hooks=0; shift ;;
    --shard) shard="${2:-}"; shift 2 || die "--shard takes <k>/<n>" ;;
    --hooks) hooks_only=1; shift; while (($#)) && [[ "$1" != --* ]]; do hook_trees+=("$1"); shift; done ;;
    --take-ups) take_ups_only=1; shift ;;
    *) rest_args "${BASH_SOURCE[0]}" "$usage" 0 "$@" ;;
  esac
done
if ! [[ "$shard" =~ ^([1-9][0-9]*)/([1-9][0-9]*)$ ]] || ((BASH_REMATCH[1] > BASH_REMATCH[2])); then
  die "the shard is '$shard', not <k>/<n> with 1 <= k <= n"
fi
shard_k="${BASH_REMATCH[1]}" shard_n="${BASH_REMATCH[2]}"
# Whether this run makes the parts that read all the template's trees at once: the last shard.
whole=$((shard_k == shard_n))
load_table
load_sensor_tables || exit 2
load_branch_tables || exit 2
load_gate_tables || exit 2
# The tables of the take-ups, read before any comparison by every shard, so that a malformed table
# fails each, though only the last replays them.
take_up_load || exit 2

# The corpus, one 'name url commit' line per repository, and the cost of one comparison of each
# tree, its key 'cost' or '-' where it has none, and the release of its key 'last-runner' or '-'.
# The entry with the key 'hooks = true' is kept apart, in hooks_entry: the hook scenarios alone run
# on it.
mapfile -t entries < <(awk '
  /^[[:space:]]*(#|$)/ { next }
  /^\[\[repository\]\]$/ { if (n++) print name, url, commit, cost, hooks, last; name = url = commit = ""; cost = last = "-"; hooks = 0; costed = 0; hooked = 0; lasted = 0; next }
  match($0, /^(name|url|commit) = "[^"]*"$/) {
    value = $0; sub(/^[a-z]+ = "/, "", value); sub(/"$/, "", value)
    if ($1 == "name") name = value; else if ($1 == "url") url = value; else commit = value
    next
  }
  n && /^cost = [^ ]+$/ && !costed++ { cost = $3; next }
  n && /^hooks = true$/ && !hooked++ { hooks = 1; next }
  n && /^last-runner = "[^" ]+"$/ && !lasted++ { last = $3; gsub(/"/, "", last); next }
  { print "malformed: " $0; exit }
  END { if (n) print name, url, commit, cost, hooks, last }
' "$corpus" 2>/dev/null) || die "$corpus: unreadable"
seen_names=() costs=() repositories=() hooks_entry=""
# The release of each last runner the corpus pins, by its entry's name, and the commit it pins, by
# the release (TEST-parity-runs-as-declared-check).
declare -A last_runner_of=() last_runner_at=()
for entry in "${entries[@]}"; do
  read -r name url commit cost hooked last extra <<< "$entry"
  [[ "$hooked" == [01] ]] || extra="$hooked"
  [[ "$name" =~ ^[a-z0-9-]+$ && -n "$url" && "$commit" =~ ^[0-9a-f]{40}$ && -z "$extra" ]] \
    || die "$corpus: an entry needs a name of [a-z0-9-], a url, and a 40-hex commit: '$entry'"
  if [[ "$last" != - ]]; then
    [[ "$last" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]] \
      || die "$corpus: the repository '$name' has the last runner '$last', not a release v<major>.<minor>.<patch>"
    [[ "$hooked" == 0 ]] || die "$corpus: the repository '$name' carries both 'hooks = true' and 'last-runner'"
    [[ -z "${last_runner_at[$last]:-}" ]] \
      || die "$corpus: two entries carry 'last-runner = \"$last\"'; one entry alone may"
    last_runner_of["$name"]="$last" last_runner_at["$last"]="$commit"
  fi
  [[ "$cost" == - || ( "$cost" =~ ^[0-9]+(\.[0-9]+)?$ && "$cost" =~ [1-9] ) ]] \
    || die "$corpus: the repository '$name' has the cost '$cost', not a number of seconds above 0"
  # A name is the directory of its tree in the cache and the files of its comparisons.
  _contains "$name" "${seen_names[@]}" && die "$corpus: the repository '$name' is named twice"
  seen_names+=("$name")
  if [[ "$hooked" == 1 ]]; then
    [[ -z "$hooks_entry" ]] || die "$corpus: the repositories '${hooks_entry%% *}' and '$name' both carry the key 'hooks = true'; one entry alone may"
    hooks_entry="$name $url $commit"
  else
    repositories+=("$name $url $commit $cost") costs+=("$cost")
  fi
done
((${#repositories[@]})) || die "$corpus: no repository"
# A tree without a cost takes the largest cost of the corpus, or 1 where no tree has one: an
# unmeasured tree is dealt as the dearest, so that its shard is not overloaded.
default_cost="$(printf '%s\n' "${costs[@]}" | grep -vx -- - | sort -g | tail -n 1)"
default_cost="${default_cost:-1}"

# The number of comparisons that run at once: PARITY_JOBS, or one per processor.
jobs_max="${PARITY_JOBS:-$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 1)}"
[[ "$jobs_max" =~ ^[1-9][0-9]*$ ]] || die "PARITY_JOBS is '$jobs_max', not a number of jobs"
# The seconds the parts that read all the template's trees at once take, which the last shard
# alone runs, appended at the end of the sequence: PARITY_WHOLE_COST, or WHOLE_COST. Measured on
# 2026-12-20 on ubuntu-latest, the runner of CI, by the lines that name each part's seconds, the
# pins, the releases, the sensor, branch, gate, and hook scenarios, and the take-ups: 661 s in the
# run 50632180769, then with the trees of v0.11.0 to v0.14.2, whose shard ran its comparisons a
# tenth slower than their costs. The figure is that without the tenth, and is not measured again
# with the corpus of the floor v0.14.2, whose one template tree leaves these parts shorter.
WHOLE_COST=600
whole_cost="${PARITY_WHOLE_COST:-$WHOLE_COST}"
[[ "$whole_cost" =~ ^[0-9]+(\.[0-9]+)?$ ]] || die "PARITY_WHOLE_COST is '$whole_cost', not a number of seconds"

# The table of releases, one 'rule<TAB>script<TAB>function<TAB>releases' entry per row; the fields
# after them, the releases a reason covers and the reason, are tests/releases.rs's, not the
# harness's. A script that moved between releases names its paths separated by commas: each
# tree's is the first
# of them it has, and its body is compared with the last tree's at the same path, so that the move
# is a change (API-releases-nuc-knows §6).
release_rows=()
while IFS= read -r row || [[ -n "$row" ]]; do
  [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
  IFS=$'\t' read -r r_rule r_script r_function r_changed _ <<< "$row"
  [[ "$r_rule" =~ ^[a-z]+/[a-z0-9-]+$ && "$r_script" =~ ^scripts/[^,[:space:]]+\.sh(,scripts/[^,[:space:]]+\.sh)*$ \
    && "$r_function" =~ ^(-|[a-z_][a-z0-9_]*(,[a-z_][a-z0-9_]*)*)$ && "$r_changed" =~ ^(-|gone|v[0-9.]+(,v[0-9.]+)*)$ ]] \
    || die "$RELEASES: a row needs a rule ID, a script under scripts/ or its paths separated by commas, functions separated by commas or '-', and releases, '-', or 'gone': '$row'"
  [[ "$r_changed" != gone || "$r_function" != @(-|*,*) ]] \
    || die "$RELEASES: a row whose check is gone names its function, not '-' and not several: '$row'"
  release_rows+=("$r_rule $r_script $r_function $r_changed")
done < "$RELEASES" || die "$RELEASES: unreadable"

if [[ -z "$nuc" ]]; then
  (cd "$ROOT" && cargo build --locked -q) || { echo "Parity check: nuc could not be built" >&2; exit 1; }
  nuc="${CARGO_TARGET_DIR:-$ROOT/target}/debug/nuc"
fi

# The nuc.toml of the harness: every rule the table maps to, at the lowest minimum.
ported="$(ported_rules)"

work="$(mktemp -d)"
# kill_tree <pid> — stop the process and every process it started, the deepest first, so that no
# bash check or nuc of a comparison runs on after the harness: one left running would write into a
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

# --take-ups: the replay of the take-ups alone (API-upgrade-across-the-cut).
if ((take_ups_only)); then
  take_up_replays "$nuc" "$work" "$cache"
  rc=$?
  ((rc)) && echo "Parity check FAILED." >&2
  exit "$rc"
fi

# --hooks: the hook scenarios alone, on the template trees given.
if ((hooks_only)); then
  hook_parity "$nuc" "$work" "${hook_trees[@]}"
  rc=$?
  ((rc)) && echo "Parity check FAILED." >&2
  exit "$rc"
fi

# check_body <script> <function> — the function's lines, from its 'name() {' line to the first
# '}' alone on a line, or the whole script for '-', comment lines left out; fails when the script
# or the function is missing. The template may end the head in a comment that names its check,
# '# check 15' or '# docs/prose-width', which is left out with it.
check_body() {
  [[ -f "$1" ]] || return 1
  if [[ "$2" == - ]]; then
    grep -v '^[[:space:]]*#' "$1"
    return 0
  fi
  awk -v head="$2() {" '
    !on && ($0 == head || (index($0, head) == 1 && substr($0, length(head) + 1) ~ /^[ \t]+#/)) {
      on = 1
      print head
      next
    }
    on && !/^[[:space:]]*#/ { print }
    on && $0 == "}" { done = 1; exit }
    END { exit !done }
  ' "$1"
}

# sourced_libs <script> — the libraries under scripts/lib/ that the script sources, as its lines
# that are no comment name them with 'source' or '.', each once
# (API-sensors-ported-to-the-list: a
# change of a library a sensor sources counts); a host script's '../../lib/<file>' names
# scripts/lib/<file> too. What a library sources in turn is not followed: no
# sensor of the template sources a library that does.
sourced_libs() {
  [[ -f "$1" ]] || return 0
  grep -E '^[[:space:]]*(source|\.)[[:space:]]' "$1" | grep -oE 'lib/[A-Za-z0-9_.-]+\.sh' | sort -u
}

# at_least_floor <vX.Y.Z> — whether the release is FLOOR or later.
at_least_floor() {
  [[ -n "$1" ]] && [[ "$(printf '%s\n%s\n' "$FLOOR" "$1" | sort -V | head -1)" == "$FLOOR" ]]
}

# The bash scripts whose rules nuc ports, run in this order; check-hooks.sh,
# check-devcontainer.sh, check-budget.sh, check-boundary.sh, and the GitHub adapter's
# check-github.sh, each run where the tree has it; and check-shell.sh, run where it has the one
# rule of it nuc ports, whose finding lines end in a key of shell/.
BASH_CHECKS=(scripts/check-docs.sh scripts/check-traceability.sh)
HOOKS_CHECK=scripts/check-hooks.sh
DEVCONTAINER_CHECK=scripts/check-devcontainer.sh
BUDGET_CHECK=scripts/check-budget.sh
BOUNDARY_CHECK=scripts/check-boundary.sh
GITHUB_CHECK=scripts/host/github/check-github.sh
SHELL_CHECK=scripts/check-shell.sh
SHELL_FINDING_RE='^[^ ].* \[shell/[a-z-]+:[a-z]+\]$'

# run_pair <label> <tree> <output prefix> — run bash and nuc on the tree and compare them.
run_pair() {
  local label="$1" dir="$2" out="$3" bash_rc=0 rc script nuc_rc
  : > "$out.bash"
  for script in "${BASH_CHECKS[@]}"; do
    if [[ ! -f "$dir/$script" ]]; then
      echo "Parity check: $label — the tree has no $script" >&2
      return 1
    fi
    (cd "$dir" && env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}" bash "$script") > "$out.script" 2>&1
    rc=$?
    # Each script that fails names a finding: the joined output cannot tell which one failed.
    if ((rc)) && ! grep -q '^  - ' "$out.script"; then
      echo "Parity check: $label — bash: $script exited $rc without a finding" >&2
      return 1
    fi
    cat "$out.script" >> "$out.bash"
    ((bash_rc)) || bash_rc=$rc
  done
  # check-hooks.sh, check-devcontainer.sh, check-budget.sh, check-boundary.sh, and
  # check-github.sh, each where the tree has it: their findings are their '  - ' lines, as those
  # of check-docs.sh are, and each fails only with one.
  for script in "$HOOKS_CHECK" "$DEVCONTAINER_CHECK" "$BUDGET_CHECK" "$BOUNDARY_CHECK" "$GITHUB_CHECK"; do
    [[ -f "$dir/$script" ]] || continue
    (cd "$dir" && env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}" bash "$script") > "$out.script" 2>&1
    rc=$?
    if ((rc)) && ! grep -q '^  - ' "$out.script"; then
      echo "Parity check: $label — bash: $script exited $rc without a finding" >&2
      return 1
    fi
    grep '^  - ' "$out.script" >> "$out.bash"
    ((bash_rc)) || bash_rc=$rc
  done
  # check-shell.sh of a tree that has the rule shell/mode: its findings are the lines that end in
  # a key of shell/, read as findings of the other scripts are; the rest of its output,
  # ShellCheck's among it, and its exit, which a rule nuc leaves to the bash sets too, are not
  # compared (ARCH-rules-git-gate-runs-bash).
  if [[ -f "$dir/$SHELL_CHECK" ]] && grep -qE '\[shell/mode:exec\]' "$dir/$SHELL_CHECK"; then
    (cd "$dir" && env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}" bash "$SHELL_CHECK") > "$out.script" 2>&1
    if grep -E "$SHELL_FINDING_RE" "$out.script" | sed 's/^/  - /' >> "$out.bash"; then
      ((bash_rc)) || bash_rc=1
    fi
  fi
  # The bash output is whole: a variant may be measured against it.
  : > "$out.whole"
  env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" "${CI_ENV[@]}" "$nuc" check --repo "$dir" > "$out.nuc" 2> "$out.nuc.err"
  nuc_rc=$?
  compare "$label" "$out.bash" "$bash_rc" "$out.nuc" "$nuc_rc"
  rc=$?
  # The sensors on the same tree, each where its release has it.
  sensor_tree "$nuc" "$label" "$dir" "$out" || rc=1
  return "$rc"
}

# apply_variant <copy> <path> <sed|delete|write|chomp|chmod> <argument> — apply the edit to the
# copy of a tree. It fails when the edit does not apply: the file is missing, or for 'write'
# already there, resolves outside the copy, the sed expression fails or changes nothing, for
# 'chomp' the file does not end with a newline, or for 'chmod' git does not track the file or its
# mode in the index stays as it was. 'write' creates the file with the argument as its one line,
# its backslash escapes read as printf's %b reads them, as \x3a for a colon, in a directory the
# copy already has; 'chomp' takes the newline off the file's last line, which sed cannot; 'chmod'
# sets or clears the executable bit in the copy's index, +x or -x, where a rule reads the mode git
# keeps rather than the file's. 'main', of the path '.', creates the branch main at the copy's HEAD,
# so that the change against the merge base with main is the variant's other edits; it does not
# apply where the copy already has main or origin/main. sed runs sandboxed, so an expression runs
# no command and reads or writes no other file.
apply_variant() {
  local copy="$1" file="$1/$2"
  if [[ "$3" == main ]]; then
    local ref
    for ref in main origin/main; do
      cgit "$copy" rev-parse -q --verify "$ref^{commit}" > /dev/null && return 1
    done
    cgit "$copy" branch main HEAD 2>/dev/null || return 1
    return 0
  fi
  if [[ "$3" == write ]]; then
    [[ ! -e "$file" && ! -L "$file" && -d "$(dirname "$file")" ]] || return 1
    local parent
    parent="$(realpath "$(dirname "$file")")"
    [[ "$parent" == "$(realpath "$copy")" || "$parent" == "$(realpath "$copy")"/* ]] || return 1
    printf '%b\n' "$4" 2>/dev/null > "$file" || return 1
    return 0
  fi
  # A symbolic link is deleted itself, wherever it points, when its directory is in the copy.
  if [[ "$3" == delete && -L "$file" ]]; then
    local dir
    dir="$(realpath "$(dirname "$file")")"
    [[ "$dir" == "$(realpath "$copy")" || "$dir" == "$(realpath "$copy")"/* ]] || return 1
    rm -f "$file"
    return 0
  fi
  [[ -f "$file" ]] || return 1
  [[ "$(realpath -m "$file")" == "$(realpath "$copy")"/* ]] || return 1
  case "$3" in
    delete) rm -f "$file" ;;
    chomp)
      [[ "$(tail -c 1 "$file" | od -An -c | tr -d ' ')" == '\n' ]] || return 1
      truncate -s -1 "$file" || return 1
      ;;
    chmod)
      local before after
      before="$(cgit "$copy" ls-files -s -- ":(literal)$2")"
      [[ -n "$before" ]] || return 1
      cgit "$copy" update-index --chmod="$4" -- "$2" 2>/dev/null || return 1
      after="$(cgit "$copy" ls-files -s -- ":(literal)$2")"
      [[ "$after" != "$before" ]] || return 1
      ;;
    sed)
      sed --sandbox -E "$4" "$file" > "$file.after" 2>/dev/null || { rm -f "$file.after"; return 1; }
      if cmp -s "$file" "$file.after"; then rm -f "$file.after"; return 1; fi
      mv "$file.after" "$file"
      ;;
  esac
}

# rule_messages <bash output> <rule> — the bash messages the table maps to the rule, sorted.
rule_messages() {
  local line msg key_rule row
  while IFS= read -r line; do
    [[ "$line" == "  - "* ]] || continue
    msg="$(unkeyed "${line#  - }")" key_rule=""
    [[ "$line" =~ $BASH_KEY_RE ]] && key_rule="${BASH_REMATCH[1]}"
    row_of "$msg" "$key_rule"
    [[ -n "$row" && "${rules[row]}" == "$2" ]] && printf '%s\n' "$msg"
  done < "$1" | sort -u
}

# fires <tree's bash output> <variant's bash output> <rule> — whether bash reports a finding of
# the rule on the variant that it does not report on the tree itself.
fires() {
  [[ -n "$(comm -13 <(rule_messages "$1" "$3") <(rule_messages "$2" "$3"))" ]]
}

# The variants, one row each: name, rule, path in the tree, 'sed' with an extended expression,
# 'delete' with '-', 'write' with a line, 'chomp' with '-', 'chmod' with +x or -x, or 'main' of
# the path '.' with '-', and optionally the names of the corpus trees it is for, separated by
# commas, all separated by tabs. Without names it is for every tree. A row named '+' adds its edit
# to the variant of the row directly above, no blank or comment line between, made after that
# one's; its rule is '-' and it names no trees. The edits of a variant are kept one per line, in
# their order. The path stays inside the tree and out of its .git; every ported rule brings one at
# least.
variant_names=() variant_rules=() variant_paths=() variant_ops=() variant_args=() variant_trees=()
[[ -r "$variants" ]] || die "$variants: unreadable"
vline=0 vfollows=0
while IFS=$'\t' read -r vname vrule vpath vop varg vtrees extra || [[ -n "$vname" ]]; do
  vline=$((vline + 1))
  [[ -z "$vname" || "$vname" == \#* ]] && { vfollows=0; continue; }
  if ! [[ "$vname" =~ ^([a-z0-9-]+|\+)$ && -n "$vpath" && -z "${extra:-}" ]] \
    || ! [[ -z "${vtrees:-}" || "$vtrees" =~ ^[a-z0-9-]+(,[a-z0-9-]+)*$ ]] \
    || ! [[ ( "$vop" == sed && -n "$varg" ) || ( "$vop" =~ ^(delete|chomp)$ && "$varg" == - ) || ( "$vop" == write && -n "$varg" ) || ( "$vop" == chmod && "$varg" =~ ^[-+]x$ ) || ( "$vop" == main && "$varg" == - ) ]] \
    || ! [[ ( "$vop" == main && "$vpath" == . ) || ( "$vop" != main && "$vpath" != . ) ]]; then
    die "$variants: the row '$vname' is not 'name<TAB>rule<TAB>path<TAB>sed|delete|write|chomp|chmod|main<TAB>argument[<TAB>tree,…]'"
  fi
  if [[ "$vname" == + ]]; then
    ((vfollows)) || die "$variants:$vline: a row named '+' follows no variant row directly"
  fi
  # The repository's own .git is no part of the tree: an edit there could point git, and so both
  # tools, at another repository. A row named '+' is named by its variant.
  vlabel="$vname"
  [[ "$vname" == + ]] && vlabel="${variant_names[-1]}"
  [[ "$vpath" != /* && "/$vpath/" != */../* && "/$vpath/" != */.git/* ]] \
    || die "$variants: the variant '$vlabel' edits '$vpath', which is no path inside the tree"
  if [[ "$vname" == + ]]; then
    [[ "$vrule" == - && -z "${vtrees:-}" ]] \
      || die "$variants: a row named '+' of the variant '${variant_names[-1]}' names a rule or trees"
    variant_paths[-1]+=$'\n'"$vpath" variant_ops[-1]+=$'\n'"$vop" variant_args[-1]+=$'\n'"$varg"
    continue
  fi
  _contains "$vname" "${variant_names[@]}" && die "$variants: the variant '$vname' is named twice"
  [[ "$(mode_of "$vrule")" != unknown ]] \
    || die "$variants: the variant '$vname' names the rule '$vrule', which the table maps no message to"
  variant_names+=("$vname") variant_rules+=("$vrule") variant_paths+=("$vpath")
  variant_ops+=("$vop") variant_args+=("$varg") variant_trees+=("${vtrees:-}")
  vfollows=1
done < "$variants"
for rule in $(printf '%s\n' "${rules[@]}" | grep -vx -- '-' | sort -u); do
  _contains "$rule" "${variant_rules[@]}" \
    || die "$variants: the ported rule '$rule' brings no variant; a rule that never fires agrees on every clean tree"
done

failed=0
# A tree a variant names that the corpus lacks: a moved or renamed pin would drop the comparison.
corpus_names=()
for entry in "${repositories[@]}"; do corpus_names+=("${entry%% *}"); done
for i in "${!variant_names[@]}"; do
  IFS=, read -ra named <<< "${variant_trees[i]}"
  for tree in "${named[@]}"; do
    if ! _contains "$tree" "${corpus_names[@]}"; then
      echo "Parity check: variant ${variant_names[i]} — it names the tree '$tree', which the corpus lacks" >&2
      failed=1
    fi
  done
done
# The trees of the corpus, in its order, and those whose cache is filled and whose release is
# compared.
template_trees=() trees=() template_url=""
declare -A ready=()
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
for entry in "${repositories[@]}"; do
  read -r name url commit _ <<< "$entry"
  dir="$cache/$name"
  trees+=("$name $commit $dir")
  fill_cache "$name" "$url" "$commit" || { failed=1; continue; }
  if [[ -n "${last_runner_of[$name]:-}" ]] && ! name_release "$dir/README.md" "${last_runner_of[$name]}"; then
    echo "Parity check: $name — its README has no 'Template release' line to name ${last_runner_of[$name]} on" >&2
    failed=1
    continue
  fi
  release="$(release_of "$dir/README.md")"
  if ! at_least_floor "$release"; then
    echo "Parity check: $name — its tree carries template release '${release:-none}', not $FLOOR or later; the corpus holds none earlier but the hooks' entry" >&2
    failed=1
    continue
  fi
  [[ -f "$dir/TEMPLATE-SETUP.md" ]] && template_trees+=("$release $dir") template_url="$url"
  tree_config "$dir" > "$dir/nuc.toml.harness" && mv "$dir/nuc.toml.harness" "$dir/nuc.toml"
  grep -qx '/nuc.toml' "$dir/.git/info/exclude" 2>/dev/null || echo '/nuc.toml' >> "$dir/.git/info/exclude"

  ready["$name"]=1
done
# The hooks' entry, the template at v0.11.1: no comparison but the hook scenarios runs on it, and
# at another release it fails (TEST-parity-runs-as-declared-check).
hooks_dirs=()
if [[ -n "$hooks_entry" ]]; then
  read -r name url commit <<< "$hooks_entry"
  if fill_cache "$name" "$url" "$commit"; then
    release="$(release_of "$cache/$name/README.md")"
    if [[ "$release" == "$HOOKS_RELEASE" ]]; then
      hooks_dirs+=("$cache/$name")
    else
      echo "Parity check: $name — it carries the key 'hooks = true', but its tree carries template release '${release:-none}', not $HOOKS_RELEASE" >&2
      failed=1
    fi
  else
    failed=1
  fi
fi
# The preparation ends here: the tables read, nuc at hand, built where --nuc names none, and the
# trees of the corpus fetched and reset; the seconds count from the harness's start. As each part,
# it names them only where it passed: no tree failed, and no variant names a tree the corpus lacks.
((failed)) || echo "Parity check: the preparation — the tables read, nuc at hand, and the ${#trees[@]} trees of the corpus ready, ${#hooks_dirs[@]} for the hook scenarios alone ($SECONDS s)."
# A gate scenario that names a tree the corpus has no template tree of, reported by every shard.
template_names=()
for tree in "${template_trees[@]}"; do template_names+=("$(basename "${tree#* }")"); done
gate_check_trees "${template_names[@]}" || failed=1
# The newest template tree, whose bash sensors a tree or variant that names no release is compared
# with, as nuc sense reports there as the newest release it knows.
if ((${#template_trees[@]})); then
  SENSOR_NEWEST_TREE="$(printf '%s\n' "${template_trees[@]}" | sort -V -k1,1 | tail -n 1)"
  SENSOR_NEWEST_TREE="${SENSOR_NEWEST_TREE#* }"
  SENSOR_TEMPLATE_TREES=("${template_trees[@]}")
fi

# resolved <path> — the path with each '.' and each '<dir>/..' taken out, as a host script's
# '../../lib/<file>' from scripts/host/<host>/ names lib/<file>; a '..' above the start stays.
resolved() {
  local part out=()
  local -a parts
  IFS=/ read -r -a parts <<< "$1"
  for part in "${parts[@]}"; do
    if [[ "$part" == . ]]; then
      continue
    elif [[ "$part" == .. && ${#out[@]} -gt 0 && "${out[-1]}" != .. ]]; then
      unset 'out[-1]'
    else
      out+=("$part")
    fi
  done
  (IFS=/; printf '%s\n' "${out[*]}")
}

# check_blobs <list> <dir> [sources|tables] — the pins of a list of blobs of the template's
# files: each line '<release> <blob> <file>' of the list names the blob of <dir>/<file> at the
# release's tag of the template, which a repository of its own in the cache fetches from the
# corpus's template where it lacks the tag. A tag it cannot read fails, and so does a blob the tag
# does not hold; no tree of that release need be pinned. With sources, a file may be a library,
# 'lib/<name>', or a host adapter's script, 'host/<host>/<name>', and its line names after it the
# libraries the file at the tag sources, 'lib/<name>' each, in the order of its source lines, a path
# the source line names from the file's directory, as a host script's '../../lib/<name>', read as
# from scripts/; then the scripts the file runs by bash, each once in the order of the lines that
# run them, named so too (API-gate-runs-runner-lists §4): a library it sources or a script
# it runs that the line lacks fails, as does one the line names that it neither sources nor runs, a
# source line read otherwise than '$(dirname "${BASH_SOURCE[0]}")/<path>', and a line that runs bash
# otherwise than on such a path or on a variable a line of its own sets to one, as the rule-load
# sensor runs "$BINDING".
# A source line is any line but a comment with 'source' or '.' where a command starts: at the line's
# start, after ';', '&', '|', '(', '{', '`', '!', or after a keyword such as 'then', so also inside
# '$( )'. A line runs bash where 'bash', '$BASH', or '${BASH}' stands so, or after 'exec', or
# after 'env', 'time', 'nohup', 'nice', 'xargs', or 'timeout' and their options; a variable that
# names the script must be set by one line of its own, and by no other write the harness sees: a
# second assignment, '+=', 'read', 'mapfile', 'readarray', 'for', 'printf -v', 'unset', 'declare',
# 'typeset', 'local', 'export', 'readonly', or '${var:=…}'. It does not see a variable written
# through 'eval' or a name built at run time, nor whether the line that sets it runs before the
# line that runs bash, as a line in a function that is never called does not; the template's
# scripts write none so.
# TABLE_BLOBS pins the copies of the template's fixture tables under scripts/fixtures/, and with
# tables also a host adapter's, named 'host/<host>/fixtures/<file>' and read at scripts/<that path>
# (TEST-tables-copied-from-last-runner), PASS_BLOBS those of the tables of the scripts nuc gate
# passes,
# GATE_BLOBS, with sources, the template's scripts that nuc gate
# runs in-process under scripts/ and the libraries they source
# (API-gate-runs-runner-lists), and
# GATE_HOST_BLOBS, with sources, the library of the host loop, which sources none
# (API-gate-runs-runner-lists).
check_blobs() {
  local list="$1" dir="$2" sources="${3:-}" line release blob file extra at tags="$cache/.tables"
  local ref held pin
  local form='^[A-Za-z0-9._-]+$' libs='^$' text src got name rest left
  local sourced='(source|\.)[[:space:]]+"\$\(dirname "\$\{BASH_SOURCE\[0\]\}"\)/([A-Za-z0-9._-]+(/[A-Za-z0-9._-]+)*)"'
  local starts='(^[[:space:]]*|[;&|({`!][[:space:]]*|(^|[[:space:]])(then|do|else|if|elif|while|until|builtin|command)[[:space:]]+)(source|\.)[[:space:]]'
  local pre='(env|time|nohup|nice|xargs|timeout)([[:space:]]+(-[^[:space:]]*|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*|[0-9][0-9.]*[smhd]?))*[[:space:]]+'
  local runs='(^[[:space:]]*|[;&|({`!][[:space:]]*|(^|[[:space:]])(then|do|else|if|elif|while|until|builtin|command|exec)[[:space:]]+)('"$pre"')?(bash|"?\$\{?BASH\}?"?)([[:space:]]|$)'
  # shellcheck disable=SC2016 # a pattern of a line, not an expansion
  local ran_by='bash[[:space:]]+"(\$\(dirname "\$\{BASH_SOURCE\[0\]\}"\)/([A-Za-z0-9._-]+(/[A-Za-z0-9._-]+)*)|\$([A-Za-z_][A-Za-z0-9_]*)|\$\{([A-Za-z_][A-Za-z0-9_]*)\})"'
  local set_to='^[[:space:]]*([A-Za-z_][A-Za-z0-9_]*)="\$\(dirname "\$\{BASH_SOURCE\[0\]\}"\)/([A-Za-z0-9._-]+(/[A-Za-z0-9._-]+)*)"[[:space:]]*$'
  local ran var code write
  local -A paths=()
  local host='^$' where
  # A host adapter's table is named by its path under scripts/, in the list of TABLE_BLOBS alone.
  [[ "$sources" == tables ]] && sources="" host='^(host/[A-Za-z0-9_-]+/fixtures)/[A-Za-z0-9._-]+$'
  [[ -n "$sources" ]] && form='^(lib/|host/[A-Za-z0-9_-]+/)?[A-Za-z0-9._-]+$' libs='^((lib/)?[A-Za-z0-9._-]+( (lib/)?[A-Za-z0-9._-]+)*)?$'
  [[ -f "$list" ]] || { echo "Parity check: $list — not found" >&2; exit 2; }
  while IFS= read -r line || [[ -n "$line" ]]; do
    [[ -z "$line" || "$line" == "#"* ]] && continue
    read -r release blob file extra <<< "$line"
    if ! [[ "$release" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ && "$blob" =~ ^[0-9a-f]{40}$ \
      && ("$file" =~ $form || "$file" =~ $host) && "$extra" =~ $libs ]]; then
      if [[ -n "$sources" ]]; then
        echo "Parity check: $list — the line '$line' is not '<release> <blob> <file> [<library>...]'" >&2
      else
        echo "Parity check: $list — the line '$line' is not '<release> <blob> <file>'" >&2
      fi
      exit 2
    fi
    pins=$((pins + 1))
    where="$dir/$file"
    [[ "$file" =~ $host ]] && where="scripts/$file"
    if [[ -z "$template_url" ]]; then
      echo "Parity check: $list — no tree of the template in the corpus to read $release from" >&2
      failed=1
      return
    fi
    # A release whose last runner the corpus pins is read at that commit, in place of its tag
    # (TEST-tables-copied-from-last-runner §2).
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
      continue
    fi
    [[ -n "$sources" ]] || continue
    if ! text="$(cgit "$tags" cat-file blob "$at" 2> /dev/null)"; then
      echo "Parity check: $list — $dir/$file of $release cannot be read" >&2
      failed=1
      continue
    fi
    got=""
    while IFS= read -r src; do
      # Each readable source on the line names a library and gives way to ':'; a source left over
      # is one the harness cannot read, and fails, so that the list fails closed.
      rest="$src" left=""
      while [[ "$rest" =~ $sourced ]]; do
        name="${BASH_REMATCH[2]}"
        [[ "$file" == */* ]] && name="$(resolved "${file%/*}/$name")"
        got+="${got:+ }$name"
        left+="${rest%%"${BASH_REMATCH[0]}"*}:"
        rest="${rest#*"${BASH_REMATCH[0]}"}"
      done
      if [[ "$left$rest" =~ $starts ]]; then
        echo "Parity check: $list — $file of $release has a source line the harness cannot read: $src" >&2
        failed=1
        continue 2
      fi
    done < <(grep -Ev '^[[:space:]]*#' <<< "$text" | grep -E "$starts")
    # The variables a line of their own sets to a path from the file's directory, which a line
    # that runs bash may name; one written on another line too is no such variable.
    code="$(grep -Ev '^[[:space:]]*#' <<< "$text")" paths=()
    while IFS= read -r src; do
      [[ "$src" =~ $set_to ]] || continue
      var="${BASH_REMATCH[1]}"
      # Each line that writes the variable, the one that sets it among them.
      write="(^|[^A-Za-z0-9_])$var\+?=|\\{$var:?=|(^|[^A-Za-z0-9_])for[[:space:]]+$var([^A-Za-z0-9_]|$)"
      write+="|-v[[:space:]]+$var([^A-Za-z0-9_]|$)|(^|[^A-Za-z0-9_])(read|mapfile|readarray|unset|declare|typeset|local|export|readonly)[[:space:]](.*[^A-Za-z0-9_$])?$var([^A-Za-z0-9_]|$)"
      if (($(grep -cE "$write" <<< "$code") == 1)); then
        paths["$var"]="${BASH_REMATCH[2]}"
      fi
    done <<< "$code"
    ran=""
    while IFS= read -r src; do
      # As for a source: each readable run on the line names a script and gives way to ':'.
      rest="$src" left=""
      while [[ "$rest" =~ $ran_by ]]; do
        name="${BASH_REMATCH[2]}" var="${BASH_REMATCH[4]}${BASH_REMATCH[5]}"
        if [[ -n "$var" ]]; then
          [[ -v "paths[$var]" ]] || break
          name="${paths[$var]}"
        fi
        [[ "$file" == */* ]] && name="$(resolved "${file%/*}/$name")"
        [[ " $ran " == *" $name "* ]] || ran+="${ran:+ }$name"
        left+="${rest%%"${BASH_REMATCH[0]}"*}:"
        rest="${rest#*"${BASH_REMATCH[0]}"}"
      done
      if [[ "$left$rest" =~ $runs ]]; then
        echo "Parity check: $list — $file of $release has a line that runs bash the harness cannot read: $src" >&2
        failed=1
        continue 2
      fi
    done < <(grep -E "$runs" <<< "$code")
    got+="${got:+${ran:+ }}$ran"
    if [[ "$got" != "$extra" ]]; then
      echo "Parity check: $list — $file of $release sources or runs '${got:-none}', not the libraries its line names, '${extra:-none}'" >&2
      failed=1
    fi
  done < "$list"
}
# Each part below ends, where it passes, in a line that names its seconds; the failures of the
# parts before it are kept aside meanwhile, so that its own alone decide whether it passed.
if ((whole)); then
  start="$SECONDS" before="$failed" failed=0 pins=0
  check_blobs "$TABLE_BLOBS" scripts/fixtures tables
  check_blobs "$PASS_BLOBS" scripts/fixtures
  check_blobs "$GATE_BLOBS" scripts sources
  check_blobs "$GATE_HOST_BLOBS" scripts sources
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

# run_variant <name> <commit> <dir> <index> — bash and nuc on a copy of the tree with the variant
# applied, in a directory of its own, never on the cache; fails on a difference, on an edit that
# does not apply, and on a variant whose rule bash does not report beyond the tree's own.
run_variant() {
  local name="$1" commit="$2" dir="$3" i="$4" label vdir out rc=0 k paths ops args
  label="$name, variant ${variant_names[i]}"
  vdir="$work/variants/$name/${variant_names[i]}"
  if ! { mkdir -p "$(dirname "$vdir")" && cp -a "$dir" "$vdir"; }; then
    echo "Parity check: $label — the tree could not be copied" >&2
    return 1
  fi
  mapfile -t paths <<< "${variant_paths[i]}"
  mapfile -t ops <<< "${variant_ops[i]}"
  mapfile -t args <<< "${variant_args[i]}"
  for k in "${!paths[@]}"; do
    if ! apply_variant "$vdir" "${paths[k]}" "${ops[k]}" "${args[k]}"; then
      echo "Parity check: $label — its edit of ${paths[k]} does not apply to this tree" >&2
      rm -rf "$vdir"
      return 1
    fi
  done
  out="$work/$name.${variant_names[i]}"
  run_pair "$name at ${commit:0:12}, variant ${variant_names[i]}" "$vdir" "$out" || rc=1
  # A tree as pinned whose bash run ended early gives nothing to measure the variant against, and
  # the shard that does not report that comparison would pass the variant on it.
  if [[ ! -f "$work/$name.whole" ]]; then
    echo "Parity check: $label — the tree as pinned gave no whole bash output to measure the variant against" >&2
    rc=1
  elif ! fires "$work/$name.bash" "$out.bash" "${variant_rules[i]}"; then
    echo "Parity check: $label — bash reports no finding of ${variant_rules[i]} beyond the tree's own; the variant does not make its rule fire" >&2
    rc=1
  fi
  rm -rf "$vdir"
  return "$rc"
}

# First the trees as pinned that the shard needs, whose bash output their variants are measured
# against once it is whole, then the shard's own variants, each a job of its own, writing into
# files of its own.
# spawn <unit> <command...> — run the command as a job into the unit's files, its seconds among
# them, once a slot is free.
spawn() {
  local unit="$1"
  shift
  while (($(jobs -rp | wc -l) >= jobs_max)); do wait -n; done
  {
    begun="$SECONDS"
    "$@" > "$work/$unit.log" 2> "$work/$unit.err"
    echo "$?" > "$work/$unit.rc"
    echo "$((SECONDS - begun))" > "$work/$unit.seconds"
  } &
}
# report <unit> — replay the unit's output, and fail the harness where the unit failed.
report() {
  cat "$work/$1.log"
  cat "$work/$1.err" >&2
  [[ "$(cat "$work/$1.rc" 2>/dev/null)" == 0 ]] || failed=1
}
# The comparisons of one whole run, tree by tree in the order of the corpus: each tree as pinned,
# then each variant that is for it, in the order of the variants, each costing its tree's cost.
# The shards take contiguous slices of this sequence of about equal cost. The cost of the parts
# that read all the template's trees, which the last shard alone runs, is appended at the end of
# the sequence, so that it falls in the last slice: a comparison goes to the shard in whose share
# of the whole cost its middle falls. The deal reads the corpus and the variants alone,
# never what a fetch did, so that every shard deals the same. A shard keeps its own, '<tree> -'
# for a tree as pinned and '<tree> <variant index>' for a variant, of the trees that are ready.
sequence=()
for j in "${!trees[@]}"; do
  read -r name commit dir <<< "${trees[j]}"
  cost="${costs[j]/#-/$default_cost}"
  for i in - "${!variant_names[@]}"; do
    # A variant that names its trees is for those alone.
    [[ "$i" == - || -z "${variant_trees[i]}" || ",${variant_trees[i]}," == *",$name,"* ]] || continue
    sequence+=("$name $i $cost")
  done
done
count="${#sequence[@]}"
mapfile -t dealt < <(printf '%s\n' "${sequence[@]}" | awk -v n="$shard_n" -v whole="$whole_cost" '
  { cost[NR] = $3; total += $3 }
  END {
    total += whole
    for (u = 1; u <= NR; u++) {
      s = int((at + cost[u] / 2) * n / total) + 1
      print (s > n ? n : s)
      at += cost[u]
    }
  }')
# A deal that lost a comparison would leave a shard nothing to compare, and pass it.
((${#dealt[@]} == count)) || die "the deal of the comparisons failed"
for slice_of in "${dealt[@]}"; do
  if ! [[ "$slice_of" =~ ^[1-9][0-9]*$ ]] || ((slice_of > shard_n)); then
    die "the deal of the comparisons failed"
  fi
done
mine=()
declare -A needed=() at=()
for tree in "${trees[@]}"; do
  read -r name commit dir <<< "$tree"
  at["$name"]="$commit $dir"
done
for u in "${!sequence[@]}"; do
  read -r name i _ <<< "${sequence[u]}"
  if ((dealt[u] == shard_k)) && [[ -v ready["$name"] ]]; then
    mine+=("$name $i")
    needed["$name"]=1
  fi
done
# A variant is measured against its tree's own bash output, so the shard compares every tree as
# pinned that one of its variants is for; it reports that comparison only where it is its own, so
# that the shards together report each one once.
start="$SECONDS" before="$failed" failed=0
for tree in "${trees[@]}"; do
  read -r name commit dir <<< "$tree"
  [[ -v needed["$name"] ]] && spawn "unit-$name" run_pair "$name at ${commit:0:12}" "$dir" "$work/$name"
done
wait
units=()
for unit in "${mine[@]}"; do
  read -r name i <<< "$unit"
  if [[ "$i" == - ]]; then
    units+=("unit-$name")
    continue
  fi
  read -r commit dir <<< "${at["$name"]}"
  spawn "unit-$name.$i" run_variant "$name" "$commit" "$dir" "$i"
  units+=("unit-$name.$i")
done
wait
for unit in "${units[@]}"; do report "$unit"; done
# A shard that holds no comparison ran none, and names none.
if ((${#mine[@]} && !failed)); then
  echo "Parity check: the rules on each tree and its variants — ${#mine[@]} comparison(s), each the same from bash and nuc ($((SECONDS - start)) s)."
  # The seconds of each tree's jobs, which measure its cost.
  for tree in "${trees[@]}"; do
    read -r name _ <<< "$tree"
    compared=0 spent=0
    for k in "${!mine[@]}"; do
      [[ "${mine[k]%% *}" == "$name" ]] || continue
      compared=$((compared + 1)) spent=$((spent + $(<"$work/${units[k]}.seconds")))
    done
    ((compared == 0)) || echo "Parity check: the jobs of $name — $compared comparison(s), their seconds added up ($spent s)."
  done
fi
failed=$((failed | before))

# The releases at which each rule's bash check changed, across the template's trees in order.
if ((whole && ${#template_trees[@]} >= 2)); then
  start="$SECONDS" before="$failed" failed=0
  mapfile -t template_trees < <(printf '%s\n' "${template_trees[@]}" | sort -V -k1,1)
  template_releases=()
  for tree in "${template_trees[@]}"; do template_releases+=("${tree%% *}"); done
  for row in "${release_rows[@]}"; do
    read -r r_rule r_script r_function r_changed <<< "$row"
    changed=() first=1 present=0 why=()
    declare -A previous=() current=()
    for tree in "${template_trees[@]}"; do
      t_release="${tree%% *}" t_dir="${tree#* }"
      current=()
      # The tree's script is the first of the row's paths it has, else the first.
      IFS=, read -r -a r_paths <<< "$r_script"
      t_script="${r_paths[0]}"
      for path in "${r_paths[@]}"; do
        [[ -f "$t_dir/$path" ]] && { t_script="$path"; break; }
      done
      # A release whose script has no such function has no such check yet, or no longer: its body
      # is empty, so that the release it comes or goes at is a change.
      body="" whole_check=1
      IFS=, read -r -a r_functions <<< "$r_function"
      for name in "${r_functions[@]}"; do
        if part="$(check_body "$t_dir/$t_script" "$name")"; then body+="$part"$'\n'; else whole_check=0; fi
      done
      ((whole_check)) && present=1
      # Keyed by the path the tree has, so that a script that moved, its body left as it was, is a
      # change at the release it moved at.
      current["$t_script"]="$body"
      # A sensor's row holds the libraries its script sources too, each whole, comments left out.
      if [[ "$r_rule" == sense/* ]]; then
        while IFS= read -r lib; do
          current["scripts/$lib"]="$(check_body "$t_dir/scripts/$lib" - || true)"
        done < <(sourced_libs "$t_dir/$t_script")
      fi
      parts=()
      for part in "${!previous[@]}" "${!current[@]}"; do
        [[ " ${parts[*]} " == *" $part "* ]] || parts+=("$part")
      done
      moved=()
      for part in "${parts[@]}"; do
        [[ -v "previous[$part]" && -v "current[$part]" && "${previous[$part]}" == "${current[$part]}" ]] \
          || moved+=("$part")
      done
      if ((!first)) && ((${#moved[@]})); then
        changed+=("$t_release")
        mapfile -t moved < <(printf '%s\n' "${moved[@]}" | sort)
        printf -v joined '%s, ' "${moved[@]}"
        why+=("$t_release in ${joined%, }")
      fi
      previous=()
      for part in "${!current[@]}"; do previous["$part"]="${current[$part]}"; done
      first=0
    done
    # A release the row names that is later than every tree of the template in the corpus is ahead
    # of the corpus: it is not compared until a tree of it is pinned.
    newest="${template_trees[-1]%% *}" listed=() ahead=()
    IFS=, read -r -a releases_named <<< "${r_changed/#-/}"
    for t_release in "${releases_named[@]}"; do
      if [[ "$(printf '%s\n' "$newest" "$t_release" | sort -V | tail -n 1)" != "$newest" ]]; then
        ahead+=("$t_release")
      else
        listed+=("$t_release")
      fi
    done
    # A row marked 'gone' names a check the template dropped before the earliest tree of the
    # corpus: no tree may have its function, and nothing of it is compared.
    if [[ "$r_changed" == gone ]]; then
      if ((present)); then
        echo "Parity check: $r_rule — ${RELEASES#"$ROOT/"} marks its check gone, but a tree of the template in the corpus has $r_function in $r_script" >&2
        failed=1
      else
        echo "Parity check: $r_rule — its check is gone before the earliest tree of the corpus, and nothing of it is compared"
      fi
      continue
    fi
    # A function no tree has is compared nowhere: only a row whose check comes at a release ahead
    # of the corpus may name one, so that a mistyped function or script is no silent pass (Q-1).
    if ((!present)) && ((${#ahead[@]} == 0)); then
      echo "Parity check: $r_rule — no tree of the template in the corpus has $r_function in $r_script, and the row names no release ahead of the corpus" >&2
      failed=1
      continue
    fi
    ((present)) || echo "Parity check: $r_rule — its check comes at ${ahead[*]}, ahead of the corpus, and nothing of it is compared yet"
    r_changed="$(IFS=,; echo "${listed[*]:--}")"
    # A release the row names that no tree of the template carries, and that is not ahead of the
    # corpus, fails: a later tree would show its change together with that of the releases up to
    # it, so the corpus must pin a tree of it (API-releases-nuc-knows §8).
    unpinned=()
    for t_release in "${listed[@]}"; do
      _contains "$t_release" "${template_releases[@]}" || unpinned+=("$t_release")
    done
    if ((${#unpinned[@]})); then
      echo "Parity check: $r_rule — ${RELEASES#"$ROOT/"} says its check changed at ${unpinned[*]}, of which the corpus pins no tree of the template: pin one" >&2
      failed=1
      continue
    fi
    got="$(IFS=,; echo "${changed[*]:--}")"
    if [[ "$got" != "$r_changed" ]]; then
      parts_named=""
      for entry in "${why[@]}"; do
        [[ ",$r_changed," == *",${entry%% *},"* ]] || parts_named+="; at ${entry}"
      done
      echo "Parity check: $r_rule — its bash check changed at $got across the template's trees of the corpus, where ${RELEASES#"$ROOT/"} says $r_changed$parts_named" >&2
      failed=1
    fi
  done
  ((failed)) || echo "Parity check: the releases a check changed at — ${#release_rows[@]} row(s), each as ${RELEASES#"$ROOT/"} says ($((SECONDS - start)) s)."
  failed=$((failed | before))
fi

tree_dirs=()
for tree in "${template_trees[@]}"; do tree_dirs+=("${tree#* }"); done

# The sensor scenarios, on the template's trees of the corpus (API-sensors-ported-to-the-list).
if ((whole)); then
  SENSOR_JOBS="$jobs_max" sensor_scenarios "$nuc" "$work" "${tree_dirs[@]}" || failed=1
fi

# The branch scenarios, on the template's trees of the corpus
# (API-branch-commands-keep-remote-hooks).
if ((whole)); then
  BRANCH_JOBS="$jobs_max" branch_scenarios "$nuc" "$work" "${tree_dirs[@]}" || failed=1
fi

# The gate scenarios, on the template's trees of the corpus (API-gate-runs-runner-lists).
if ((whole)); then
  GATE_JOBS="$jobs_max" gate_scenarios "$nuc" "$work" "${tree_dirs[@]}" || failed=1
fi

# The variant without scripts/ of each last runner: nuc gate there against the runner on its tree,
# label by label (TEST-parity-runs-as-declared-check).
if ((whole)); then
  for name in "${!last_runner_of[@]}"; do
    gate_without_scripts "$nuc" "$work" "$name" "$cache/$name" "${last_runner_of[$name]}" || failed=1
  done
fi

# The hook scenarios, on the tree of the hooks' entry alone (TEST-hook-scenarios-on-bash-hooks,
# TEST-parity-runs-as-declared-check).
if ((hooks && whole)); then
  hook_parity "$nuc" "$work" "${hooks_dirs[@]}"
  case $? in 0) ;; 2) exit 2 ;; *) failed=1 ;; esac
fi

# The replay of the take-ups (API-upgrade-across-the-cut).
if ((whole)); then
  take_up_replays "$nuc" "$work" "$cache"
  case $? in 0) ;; 2) exit 2 ;; *) failed=1 ;; esac
fi

if ((failed)); then
  echo "Parity check FAILED." >&2
  exit 1
fi
slice=""
((shard_n > 1)) && slice=", shard $shard: ${#mine[@]} of the $count comparisons"
echo "Parity check passed (${#repositories[@]} repositories$slice, ${#variant_names[@]} variants, rules: ${ported:-none}; $SECONDS s)."
if ((stamping)) && [[ -n "$inputs" && "$(parity_inputs)" == "$inputs" ]]; then
  mkdir -p "${STAMP%/*}" && printf '%s\n' "$inputs" > "$STAMP"
fi
