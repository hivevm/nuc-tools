#!/usr/bin/env bash
#
# Self-test of scripts/check-parity.sh.
# Verifies: TEST-parity-runs-as-declared-check API-releases-from-v0-15-0 Q-1 Q-2
# Verifies: API-sensors-ported-to-the-list
# Verifies: API-branch-commands-keep-remote-hooks
# Verifies: API-gate-runs-runner-lists OPS-toolchain-checks-held-for-gate
#
# The local cases run the harness as nuc gate runs it, on a fixture branch off main:
# outside CI, a change under docs/ and to a *.md at the top, a path with a space and a byte that is
# no ASCII among them, committed or not, on a branch or on a main ahead of origin/main, leaves the
# comparison out, names why, and passes; under CI, with PARITY_ALWAYS, with an option, on main at
# its merge base, without a merge base, with no path changed, and with a change to src/,
# tests/parity/, tests/tables.blobs, the harness, its libraries, the Cargo files, README.md, a *.md
# below the top outside docs/, docs/adr/, docs/GLOSSARY.md, AGENTS.md, each path the harness reads
# from this repository as '$ROOT/<path>', or a file removed under src/, the run goes on to read its
# release table. The guard of those reads fails on a read under docs/ the run would leave out. A
# stamp of the inputs as they stand leaves the comparison out, an edit of documentation it does not
# read too; a new or edited input, another bash or git, and PARITY_ALWAYS run it and remove the
# stamp; an option runs it and leaves the stamp; under CI no stamp is read.
#
# The sensor cases compare a sensor's report byte for byte, fail an exit that differs where
# tests/parity/sensor-exits.tsv lists no row for the sensor, and pass one it lists; the scenarios
# run SENSOR_JOBS at once and report in the order of the trees and the rows, fail on a row that
# differs or a fixture that cannot be built, run on a tree whose host adapter holds the sensor,
# and run both sides in the fixture. The branch cases compare the states a subcommand of nuc branch
# and its script leave line by line, and run the scenarios on a tree that has the script, built
# once and copied for both sides, with a nuc that runs the script itself, which passes, and one
# that does nothing, which differs; a tree without the script runs none, and a state that is no
# scenario exits 2. No scenario starts a maintenance.
#
# The corpus cases build the last runner of a release from a fixture repository, fetched through
# file://, its runner a stub that passes two lines and a host loop, and run the harness with a
# stand-in for nuc and PARITY_LAST_RUNNER naming that release: the entry of the last runner passes
# with its README naming the release, and leaves the cache as pinned; an entry without the key, or
# with the key of another release, is refused and never fetched, and so is the entry of the
# release once PARITY_LAST_RUNNER is the default v0.15.0; a corpus without the entry fails, a
# second entry of the release exits 2, and so do a key the corpus does not have, a commit that is
# no full SHA, and a cache that cannot be filled fails. The pin cases pass a pin of a copied
# fixture table, a host's among them, that the tag of its release or the commit of the last
# runner bears out, and fail one they do not, one whose tag cannot be read, and one without the
# tree of the template, and exit 2 on a malformed or missing list of pins. The tag cases pass a
# release without its tag and a tag that merges the last runner and a hand-off on its release
# commit, each the variant without scripts/, and fail each other form. The cases of the variant
# without scripts/ pass where nuc gate agrees with the runner label by label, an entry cut from a
# runner's line and an entry of nuc's own included, and fail where an entry differs, nuc gate
# shows a label the list lacks, shows none, or cannot decide. The shard cases run the parts in the
# last shard alone and exit 2 on a shard that is not <k>/<n> with 1 <= k <= n, and on a number of
# jobs that is none. The take-up cases replay a take-up with stand-ins of nuc upgrade, and fail
# each way a path differs or the replay cannot be set up. Each part names its seconds where it
# passes. No network and no build.
#
# Inputs: scripts/check-parity.sh tests/parity/ scripts/lib/ .agents/lib/
#
# Usage:
#     scripts/test-check-parity.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
HARNESS="$ROOT/scripts/check-parity.sh"
# A run over a corpus replays no take-up of this repository's: the tables are empty, and the cases
# of the replay name their own (API-upgrade-from-v0-15-0).
echo '# None.' > "$work/take-ups-empty.tsv"
export PARITY_TAKE_UPS="$work/take-ups-empty.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-ups-empty.tsv"

# expect <pass|fail> <name> <needle> <command...> — run it; for a failure, its output contains the
# needle.
expect() {
  local want="$1" name="$2" needle="$3" out rc
  shift 3
  out="$("$@" 2>&1)"; rc=$?
  if [[ ( "$want" == pass && $rc -eq 0 ) || ( "$want" == fail && $rc -ne 0 && "$out" == *"$needle"* ) ]]; then
    passed=$((passed + 1))
    return
  fi
  failed=$((failed + 1))
  echo "FAIL: $name (expected $want${needle:+ with \"$needle\"}, exit $rc)" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
}

# shellcheck disable=SC2317,SC2329 # run through expect
compare() { bash "$HARNESS" --compare "$@"; }

# --- cases: the arguments ----------------------------------------------------------------

# A root given as a first argument is refused with exit 2, not read as a corpus or a tree
# (NUC-checks-are-bash §9); expect reads only that the harness failed, so the exit is asked here.
out="$(bash "$HARNESS" "$work" 2>&1)"; rc=$?
if ((rc == 2)) && [[ "$out" == *"unknown argument '$work'"* ]]; then
  passed=$((passed + 1))
else
  failed=$((failed + 1))
  echo "FAIL: a root given as a first argument (expected exit 2 naming it, exit $rc)" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
fi

# --- cases: the run of nuc gate on a change that is documentation alone ---------------------

# local_repo <name> — a repository whose main holds docs/a.md, src/lib.rs, and README.md, on a
# branch 'work' off main, printed as its path.
local_repo() {
  local dir="$work/local-$1"
  mkdir -p "$dir/docs" "$dir/src"
  echo a > "$dir/docs/a.md"; echo b > "$dir/src/lib.rs"; echo r > "$dir/README.md"
  git -C "$dir" init -q -b main
  git -C "$dir" add -A
  git -C "$dir" -c user.name=F -c user.email=f@example.invalid -c core.hooksPath=/dev/null commit -q -m base
  git -C "$dir" switch -q -c work
  echo "$dir"
}
# local_run <dir> [args...] — the harness on the repository, as nuc gate runs it
# outside CI, with the assignments of WITH, such as CI=true, in its environment.
# shellcheck disable=SC2086,SC2317,SC2329 # WITH holds one assignment per word; run through check
local_run() { local dir="$1"; shift; env -u CI -u PARITY_ALWAYS ${WITH:-} bash "$HARNESS" --root "$dir" "$@"; }
# skips <paths> <dir> [args...] — the run passes and names the comparison left out, its paths
# counted, and who runs it.
# shellcheck disable=SC2317,SC2329 # run through check
skips() {
  local n="$1" out; shift
  out="$(local_run "$@" 2>&1)" \
    && [[ "$out" == "Parity: skipped — the change is documentation the comparison does not read, $n path(s) under docs/ or *.md at the top, none under docs/adr/, docs/GLOSSARY.md, AGENTS.md, or README.md; CI runs it"* ]]
}
# compares <dir> [args...] — the run goes on to the comparison: it reads its release table, which
# the repository lacks, or holds as the line 'changed' where a case changed it, and fails on it.
# shellcheck disable=SC2317,SC2329 # run through check
compares() {
  local out rc
  out="$(local_run "$@" 2>&1)"; rc=$?
  ((rc != 0)) && [[ "$out" != *skipped* ]] && [[ "$out" == *"/tests/parity/releases.tsv: unreadable"* \
    || "$out" == *"/tests/parity/releases.tsv: a row needs "*"'changed'"* ]]
}

d="$(local_repo docs)"
echo changed >> "$d/docs/a.md"
mkdir -p "$d/docs/new dir"; echo n > "$d/docs/new dir/ä b.md"; echo n > "$d/NOTES.md"
check "a change to docs/ and a *.md at the top leaves the comparison out, outside CI" skips 3 "$d"
git -C "$d" add -A
git -C "$d" -c user.name=F -c user.email=f@example.invalid -c core.hooksPath=/dev/null commit -q -m docs
check "a committed change to docs/ leaves the comparison out" skips 3 "$d"
# bash 5.2 now and then answers a wait for a process substitution that succeeded with a failure, the
# likely cause of the red case in CI's run 50523858349: with a wait that always fails, the run still
# reads the change.
# shellcheck disable=SC2317,SC2329 # run through check
skips_without_wait() { (wait() { return 255; }; export -f wait; skips "$@"); }
check "a wait that fails leaves the comparison out of a change to docs/ all the same" \
  skips_without_wait 3 "$d"
# A git that fails to list the change runs the comparison: a stand-in that fails on one command. The
# change holds a tracked and an untracked path, so that the other command still lists one.
# shellcheck disable=SC2317,SC2329 # run through check
compares_with_failing_git() {
  local failing="$1" real; shift
  real="$(command -v git)"
  mkdir -p "$work/git-fails-$failing"
  # shellcheck disable=SC2016 # the script is the stand-in's
  printf '%s\n' '#!/usr/bin/env bash' "[[ \"\$1\" == $failing ]] && exit 1" \
    "exec $(printf %q "$real") \"\$@\"" > "$work/git-fails-$failing/git"
  chmod +x "$work/git-fails-$failing/git"
  WITH="PATH=$work/git-fails-$failing:$PATH" compares "$@"
}
half="$(local_repo half)"
echo changed >> "$half/docs/a.md"; echo n > "$half/docs/new.md"
check "a tracked and an untracked change to docs/ leave the comparison out" skips 2 "$half"
for failing in diff ls-files; do
  check "a 'git $failing' that fails runs the comparison on a change to docs/ alone" \
    compares_with_failing_git "$failing" "$half"
done
# shellcheck disable=SC2317,SC2329 # run through check
leaves_to_shards() { [[ "$(local_run "$@" 2>&1)" == "Parity: skipped — CI compares the last runner in a job of its own"* ]]; }
WITH=CI=true check "under CI, the run without options leaves the comparison to its job" leaves_to_shards "$d"
WITH="CI=true PARITY_ALWAYS=1" check "under CI, PARITY_ALWAYS runs the comparison" compares "$d"
WITH=CI=true check "under CI, an option runs the comparison" compares "$d" --shard 1/1
WITH=PARITY_ALWAYS=1 check "PARITY_ALWAYS runs the comparison on a change to docs/ alone" compares "$d"
check "an option, as CI's --shard, runs the comparison on a change to docs/ alone" compares "$d" --shard 1/1
git -C "$d" switch -q main
echo changed >> "$d/docs/a.md"
check "on main at its merge base, a change to docs/ alone runs the comparison" compares "$d"
# A main ahead of origin/main by a commit to docs/ alone, and a change to docs/ beside it.
git -C "$d" update-ref refs/remotes/origin/main main
git -C "$d" -c user.name=F -c user.email=f@example.invalid -c core.hooksPath=/dev/null commit -q -am docs
echo again >> "$d/docs/a.md"
check "on main ahead of origin/main, a change to docs/ alone leaves the comparison out" skips 1 "$d"

# --- cases: the stamp of the last full comparison (OPS-toolchain-checks-held-for-gate) ---

# stamp <dir> — the stamp of the repository's inputs as they stand, as a run that passed writes it.
stamp() { mkdir -p "$1/.scratch" && local_run "$1" --inputs > "$1/.scratch/parity.stamp"; }
# stamp_skips <dir> [args...] — the run passes and names the stamp as why it left the comparison
# out.
# shellcheck disable=SC2317,SC2329 # run through check
stamp_skips() {
  local out
  out="$(local_run "$@" 2>&1)" \
    && [[ "$out" == "Parity: skipped — its inputs are those of the last full comparison that passed here, as .scratch/parity.stamp names them; CI runs it"* ]]
}
# compares_unstamped <dir> — the run goes on to the comparison, and the stamp is gone after it.
# shellcheck disable=SC2317,SC2329 # run through check
compares_unstamped() { compares "$@" && [[ ! -e "$1/.scratch/parity.stamp" ]]; }
# compares_stamped <dir> [args...] — the run goes on to the comparison, and the stamp stays.
# shellcheck disable=SC2317,SC2329 # run through check
compares_stamped() { compares "$@" && [[ -s "$1/.scratch/parity.stamp" ]]; }

st="$(local_repo stamp)"
echo changed >> "$st/src/lib.rs"
stamp "$st"
check "a stamp of the inputs as they stand leaves the comparison out" stamp_skips "$st"
echo changed >> "$st/docs/a.md"; echo n > "$st/NOTES.md"
check "an edit of documentation the comparison does not read leaves it out by the stamp" \
  stamp_skips "$st"
echo n > "$st/src/new.rs"
check "a new untracked input runs the comparison and removes the stamp" compares_unstamped "$st"
stamp "$st"; echo again >> "$st/src/lib.rs"
check "an edit of a tracked input runs the comparison and removes the stamp" compares_unstamped "$st"
stamp "$st"
{ echo 'bash 0.0(1)-release'; tail -n +2 "$st/.scratch/parity.stamp"; } > "$st/.scratch/stamp.tmp" \
  && cat "$st/.scratch/stamp.tmp" > "$st/.scratch/parity.stamp" && rm "$st/.scratch/stamp.tmp"
check "a stamp of another version of bash runs the comparison" compares_unstamped "$st"
mkdir -p "$work/git-version"
# shellcheck disable=SC2016 # the script is the stand-in's
printf '%s\n' '#!/usr/bin/env bash' '[[ "$1" == --version ]] && { echo "git version 0.0"; exit 0; }' \
  "exec $(printf %q "$(command -v git)") \"\$@\"" > "$work/git-version/git"
chmod +x "$work/git-version/git"
stamp "$st"
WITH="PATH=$work/git-version:$PATH" check "another version of git runs the comparison" \
  compares_unstamped "$st"
stamp "$st"
WITH=PARITY_ALWAYS=1 check "PARITY_ALWAYS runs the comparison whatever the stamp says" \
  compares_unstamped "$st"
stamp "$st"
check "a run with an option, as a shard, neither reads nor removes the stamp" \
  compares_stamped "$st" --shard 1/1
WITH=CI=true check "under CI, the run reads no stamp and leaves the comparison to its job" \
  leaves_to_shards "$st"

for path in src/lib.rs src/new.rs tests/parity/corpus.toml tests/tables.blobs \
  scripts/check-parity.sh scripts/lib/git.sh Cargo.toml Cargo.lock README.md tests/parity/x.md \
  docs.md/x docs/adr/X.md docs/adr/README.md docs/GLOSSARY.md AGENTS.md; do
  d="$(local_repo "path-${path//[\/.]/-}")"
  echo changed >> "$d/docs/a.md"
  mkdir -p "$d/$(dirname "$path")"; echo changed >> "$d/$path"
  check "a change to $path beside docs/ runs the comparison" compares "$d"
done
# Each path the harness, its libraries, or its scenarios read from this repository as
# '$ROOT/<path>' or '${ROOT}/<path>', in scripts/check-parity.sh, scripts/lib/*.sh, and
# tests/parity/*.sh, runs the comparison where it changes: a scenario that reads another document
# of this repository so fails here until docs_only of the harness runs the comparison on it. A
# read written otherwise, such as '$PWD/<path>' or a path relative to the root, is not seen.
#
# root_reads — the paths the standard input reads as '$ROOT/<path>' or '${ROOT}/<path>', outside
# comment lines, each once: a '*' read as 'x', and a path that ends in '/', where a variable, a
# glob, or a brace follows, as a file 'x' in it.
root_reads() {
  grep -v '^[[:space:]]*#' | grep -oE '\$\{?ROOT\}?"?/[A-Za-z0-9_.*/-]+' \
    | sed -E 's|^[^/]*/||; s|\*|x|g; s|/$|/x|' | sort -u
}
# guard_case <path> — a change that writes the path in a fixture beside main runs the comparison;
# a write that fails, or that leaves the fixture unchanged, fails the case.
# shellcheck disable=SC2317,SC2329 # run through check
guard_case() {
  local d
  d="$(local_repo "read-${1//[\/.]/-}")"
  { mkdir -p "$d/$(dirname "$1")" && echo changed >> "$d/$1"; } 2> /dev/null \
    || { echo "guard: '$1' cannot be written in a fixture" >&2; return 1; }
  [[ -n "$(git -C "$d" status --porcelain --untracked-files=all)" ]] \
    || { echo "guard: writing '$1' changes nothing in a fixture" >&2; return 1; }
  compares "$d"
}
# shellcheck disable=SC2317,SC2329 # run through check
guard_catches() { ! guard_case "$1" 2> /dev/null; }
# shellcheck disable=SC2016 # the sample is shell text to read, not to run
sample="$(printf '%s\n' 'cp "$ROOT"/docs/guide/$name x' 'cp "${ROOT}/CHANGELOG.md" y' \
  '  # cp "$ROOT/docs/skip.md" z' | root_reads)"
check "the guard reads a path before a variable as a file in its directory, and \${ROOT}" \
  test "$sample" == $'CHANGELOG.md\ndocs/guide/x'
check "the guard fails on a read under docs/ that the run leaves out" guard_catches docs/guide/x
mapfile -t reads < <(cat "$ROOT/scripts/check-parity.sh" "$ROOT"/scripts/lib/*.sh "$ROOT"/tests/parity/*.sh \
  | root_reads)
# read_found <path>... — whether the guard found each path among the reads.
# shellcheck disable=SC2317,SC2329 # run through check
read_found() { local p; for p; do [[ " ${reads[*]} " == *" $p "* ]] || return 1; done; }
check "the guard finds the reads of docs/adr/*.md, AGENTS.md, and docs/GLOSSARY.md" \
  read_found docs/adr/x.md AGENTS.md docs/GLOSSARY.md
for path in "${reads[@]}"; do
  check "a change to $path, which the harness reads, runs the comparison" guard_case "$path"
done
d="$(local_repo removed)"
git -C "$d" rm -q src/lib.rs
check "a file removed under src/ runs the comparison" compares "$d"
d="$(local_repo none)"
check "a branch that changes nothing runs the comparison" compares "$d"
d="$(local_repo unrelated)"
git -C "$d" switch -q --orphan lone
mkdir -p "$d/docs"; echo n > "$d/docs/b.md"
check "a branch without a merge base with main runs the comparison" compares "$d"

# The sensors (API-sensors-ported-to-the-list): the standard output byte for byte, and an exit
# that differs only where tests/parity/sensor-exits.tsv lists it.
# shellcheck disable=SC2317,SC2329 # run through expect
sense() { bash "$HARNESS" --sense-compare "$@"; }
printf 'Design revision sensor: 1 of 2 changes outside docs/ since the first commit — not yet due.\n' > "$work/sense.a"
cp "$work/sense.a" "$work/sense.same"
sed 's/1 of 2/1 of 3/' "$work/sense.a" > "$work/sense.byte"
: > "$work/sense.empty"
expect pass "a sensor's report the same from both, exits alike, passes" "" \
  sense revision-due v0.15.0 "$work/sense.a" 0 "$work/sense.same" 0
expect fail "a sensor's report that differs in one byte is a difference" "the standard output differs" \
  sense revision-due v0.15.0 "$work/sense.a" 0 "$work/sense.byte" 0
expect fail "a sensor's exit that differs where no row lists it is a difference" "which no row of" \
  sense revision-due v0.15.0 "$work/sense.a" 0 "$work/sense.same" 2
expect pass "a sensor's exit that differs where a row lists it passes" "" \
  sense revision-due v0.15.0 "$work/sense.empty" 1 "$work/sense.empty" 2
expect fail "a listed exit of one sensor does not hold for another" "which no row of" \
  sense backlog v0.15.0 "$work/sense.empty" 1 "$work/sense.empty" 2

# The branch subcommands (API-branch-commands-keep-remote-hooks): the states compared line by
# line, and the scenarios built once, copied, and run on both sides.
# shellcheck disable=SC2317,SC2329 # run through expect
branch_pair() { bash "$HARNESS" --branch-compare "$@"; }
printf '== HEAD\nrefs/heads/main\n' > "$work/branch.a"
cp "$work/branch.a" "$work/branch.same"
printf '== HEAD\nrefs/heads/feat/work\n' > "$work/branch.other"
expect pass "a branch state the same from both passes" "" \
  branch_pair "$work/branch.a" "$work/branch.same"
expect fail "a branch state that differs in one line is a difference" "the state differs" \
  branch_pair "$work/branch.a" "$work/branch.other"
# The last runner's script of v0.15.0, which the release no longer ships, from its copy under
# tests/parity/, beside the libraries it sources.
mkdir -p "$work/bt-tree/scripts/lib"
cp "$ROOT/.agents/lib/bash.sh" "$ROOT/.agents/lib/root.sh" "$work/bt-tree/scripts/lib/"
cp "$ROOT/tests/parity/drop-merged-branch.v0-15-0" "$work/bt-tree/scripts/drop-merged-branch.sh"
printf '# Tree\n\n- **Template release:** v0.15.0\n' > "$work/bt-tree/README.md"
printf 'drop\tdrop_merged\t-\ndrop\tdrop_dirty\t-\ndrop\tdrop_merged\t--bogus\n' > "$work/bt-table.tsv"
# A nuc that runs the script itself, and one that does nothing.
# shellcheck disable=SC2016 # the script is written for the stub, which expands it
printf '#!/bin/sh\ndir="$4"\nshift 4\nexec bash "%s/bt-tree/scripts/drop-merged-branch.sh" --root "$dir" "$@"\n' \
  "$work" > "$work/bt-nuc-bash"
printf '#!/bin/sh\nexit 0\n' > "$work/bt-nuc-idle"
chmod +x "$work/bt-nuc-bash" "$work/bt-nuc-idle"
# unmaintained <trace directory> — whether no git that wrote its trace into the directory, through
# GIT_TRACE2, one file a process, ran as a maintenance or a gc. Each that did is named by the
# repository it ran in, which is its scenario's. A directory without a trace fails, so that a run
# that traced nothing does not pass.
# shellcheck disable=SC2317,SC2329 # run through check
unmaintained() {
  local f name where found=0
  compgen -G "$1/*" > /dev/null || { echo "no git wrote a trace into $1" >&2; return 1; }
  for f in "$1"/*; do
    name="$(grep -m1 -oE ' cmd_name (maintenance|gc)( |$)' "$f")" || continue
    name="${name# cmd_name }"
    where="$(grep -m1 -E '^[^ ]+ [^ ]+ +worktree ' "$f" | sed -E 's/.* worktree //')"
    echo "a git ${name% } ran in ${where:-a bare repository}" >&2
    found=1
  done
  ((!found))
}
# traced <trace directory> <command>... — the command, each git it starts tracing into the
# directory.
# shellcheck disable=SC2317,SC2329,SC2030 # run through expect, the trace the subshell's alone
traced() { (mkdir -p "$1" && export GIT_TRACE2="$1" && shift && "$@"); }

# shellcheck disable=SC2317,SC2329 # run through expect
branch_runs() { PARITY_BRANCH_TABLE="$work/bt-table.tsv" bash "$HARNESS" --branch-scenarios "$@"; }
expect pass "a subcommand that leaves the state its script leaves passes" "" \
  traced "$work/branch-runs.trace2" branch_runs "$work/bt-nuc-bash" "$work/bt-tree"
check "no comparison of a branch subcommand starts a maintenance" \
  unmaintained "$work/branch-runs.trace2"
expect fail "a subcommand that leaves another state is a difference" "branch drop, state drop_merged — the state differs" \
  branch_runs "$work/bt-nuc-idle" "$work/bt-tree"
out="$(branch_runs "$work/bt-nuc-bash" "$work/bt-tree" 2>&1)"
check "the scenarios run on the tree that has the script" grep -qF "3 run(s), the same state" <<< "$out"

# No state starts a maintenance: it runs on in the background, and the lock it takes away while the
# fixture is copied fails the copy. The trace shows the commits and the pushes, so that a state that
# was not built does not pass.
bt_trace="$work/branch.trace"
mkdir -p "$work/branch.trace2"
# shellcheck disable=SC2317,SC2329 # run through check
bt_build() (
  # shellcheck disable=SC2031 # this subshell's own trace
  export GIT_TRACE="$bt_trace" GIT_TRACE2="$work/branch.trace2" BRANCH_RELEASE=v0.15.0 BRANCH_TREE="$ROOT"
  # shellcheck source=/dev/null # the scenarios of the repository
  source "$ROOT/tests/parity/branch-scenarios.sh"
  while IFS= read -r state; do
    mkdir -p "$work/bt-built/$state"
    if ! "$state" "$work/bt-built/$state" > /dev/null 2>&1; then
      echo "the state $state was not built" >&2
      exit 1
    fi
  done < <(grep -vE '^[[:space:]]*(#|$)' "$ROOT/tests/parity/branches.tsv" | cut -f2 | sort -u)
)
check "every state of the branch subcommands is built" bt_build
check "the trace of the states shows their commits" grep -q "built-in: git commit" "$bt_trace"
check "the trace of the states shows what a push runs in its remote" \
  grep -qE "git[ -]receive-pack" "$bt_trace"
check "no state of the branch subcommands starts a maintenance" unmaintained "$work/branch.trace2"

out="$(branch_runs "$work/bt-nuc-bash" "$work" 2>&1)"
check "a tree without the script runs none" grep -qF "0 run(s)" <<< "$out"
printf 'drop\tno_such_state\t-\n' > "$work/bt-bad.tsv"
out="$(PARITY_BRANCH_TABLE="$work/bt-bad.tsv" bash "$HARNESS" --branch-scenarios "$work/bt-nuc-bash" "$work/bt-tree" 2>&1)"; rc=$?
check "a state that is no scenario exits 2" test "$rc" -eq 2
check "it names the state" grep -qF "the state 'no_such_state' is no function" <<< "$out"


# The scenarios of the sensors: a tree whose sensor x writes a report, and a stand-in nuc whose
# report is the newest tree's.
# sensor_stub <dir> <report> — a tree whose sensor x writes the report.
sensor_stub() {
  mkdir -p "$1/scripts"
  printf '#!/usr/bin/env bash\necho %s\n' "$2" > "$1/scripts/sensor-x.sh"
}
sensor_stub "$work/st-old" old
sensor_stub "$work/st-newest" new
printf '# T\n\n- **Template release:** v0.6.2\n' > "$work/st-old/README.md"
printf '# T\n\n- **Template release:** v0.15.0\n' > "$work/st-newest/README.md"
printf '#!/usr/bin/env bash\necho new\n' > "$work/st-nuc" && chmod +x "$work/st-nuc"
# A tree whose host adapter holds the sensor, as scripts/host/github/ holds the action references
# sensor.
mkdir -p "$work/st-host/scripts/host/github"
printf '#!/usr/bin/env bash\necho new\n' > "$work/st-host/scripts/host/github/sensor-x.sh"
printf '# T\n\n- **Template release:** v0.15.0\n' > "$work/st-host/README.md"

# The rows of other states run SENSOR_JOBS at once, and report in the order of the trees and the
# rows, whatever order they end in: the first row sleeps, so that with eight jobs it ends last.
printf '%s\n' 'st_slow() { sleep 0.5; }' 'st_built() { :; }' 'st_broken() { return 1; }' \
  > "$work/st-scen.sh"
# scenarios_run <name> <jobs> <table> <tree>... — the rows of the table on the trees, with the
# jobs; the output and the exit into st-scen-<name>.out.
# shellcheck disable=SC2317,SC2329 # run through check
scenarios_run() {
  local name="$1" jobs="$2" table="$3"
  shift 3
  (
    eval "$(sed -n '/^release_of() {/,/^}/p' "$HARNESS")"
    # The settings of git the harness hands each side, and a trace where the case asks for one.
    # shellcheck disable=SC2016 # the pattern's '$' is the harness's text
    eval "$(sed -n '/^GIT_ENV=(/,/^export "\${GIT_ENV/p' "$HARNESS")"
    ((${#GIT_ENV[@]} > 1)) || { echo "the harness's GIT_ENV block was not read" >&2; exit 2; }
    # shellcheck source=/dev/null # the library, read as the harness reads it
    source "$ROOT/scripts/lib/sensor-parity.sh"
    # The library's own names of its tables, set after it read the defaults.
    # shellcheck disable=SC2034 # read by load_sensor_tables of the library
    SENSOR_TABLE="$table" SENSOR_SCENARIOS="$work/st-scen.sh"
    load_sensor_tables || exit 2
    mkdir -p "$work/st-scen-work-$name"
    SENSOR_JOBS="$jobs" sensor_scenarios "$work/st-nuc" "$work/st-scen-work-$name" "$@"
  ) > "$work/st-scen-$name.out" 2>&1
  echo "exit $?" >> "$work/st-scen-$name.out"
}
# Two rows that differ on the old tree, and one whose fixture cannot be built, on both trees.
printf 'x\tst_slow\t-\nx\tst_broken\t-\nx\tst_built\t-\n' > "$work/st-scen-mixed.tsv"
scenarios_run mixed-1 1 "$work/st-scen-mixed.tsv" "$work/st-old" "$work/st-newest"
traced "$work/sensor.trace2" \
  scenarios_run mixed-8 8 "$work/st-scen-mixed.tsv" "$work/st-old" "$work/st-newest"
check "no sensor scenario starts a maintenance" unmaintained "$work/sensor.trace2"
check "one scenario job and eight report the same, in the same order" \
  cmp -s "$work/st-scen-mixed-1.out" "$work/st-scen-mixed-8.out"
check "the scenarios fail where one differs or cannot be built" \
  grep -qx 'exit 1' "$work/st-scen-mixed-8.out"
# scenarios_ordered — whether, with eight jobs, the old tree's slow row comes before its last row,
# and both before the newest tree's broken state.
# shellcheck disable=SC2317,SC2329 # run through check
scenarios_ordered() {
  local out="$work/st-scen-mixed-8.out" a b c
  a="$(grep -n 'v0.6.2, state st_slow' "$out" | head -n 1 | cut -d: -f1)"
  b="$(grep -n 'v0.6.2, state st_built' "$out" | head -n 1 | cut -d: -f1)"
  c="$(grep -n 'v0.15.0, sensor x — the state st_broken could not be built' "$out" | cut -d: -f1)"
  [[ -n "$a" && -n "$b" && -n "$c" ]] && ((a < b && b < c))
}
check "the scenarios report in the order of the trees and the rows" scenarios_ordered
check "the scenarios leave no fixture behind" \
  bash -c "[[ -z \"\$(ls -A \"$work/st-scen-work-mixed-8/sensor-scenarios\")\" ]]"
# A fixture that cannot be built fails the run by itself, beside a row that agrees.
printf 'x\tst_built\t-\nx\tst_broken\t-\n' > "$work/st-scen-broken.tsv"
scenarios_run broken 8 "$work/st-scen-broken.tsv" "$work/st-newest"
check "a fixture that cannot be built fails the scenarios by itself" \
  grep -qx 'exit 1' "$work/st-scen-broken.out"
check "the run names the state that could not be built" \
  grep -q 'the state st_broken could not be built' "$work/st-scen-broken.out"
# Rows that agree pass, and the run counts them.
printf 'x\tst_slow\t-\nx\tst_built\t-\n' > "$work/st-scen-agree.tsv"
scenarios_run agree 8 "$work/st-scen-agree.tsv" "$work/st-newest"
check "scenarios that agree pass" grep -qx 'exit 0' "$work/st-scen-agree.out"
# The scenarios run on a tree whose host adapter holds the sensor.
scenarios_run host 8 "$work/st-scen-agree.tsv" "$work/st-host"
check "the scenarios run on a tree whose host adapter holds the sensor" \
  grep -qxE 'Parity check: the sensor scenarios — 2 run\(s\), the same from bash and nuc \([0-9]+ s\)\.' \
  "$work/st-scen-host.out"
check "the run counts the scenarios it compared" \
  grep -qxE 'Parity check: the sensor scenarios — 2 run\(s\), the same from bash and nuc \([0-9]+ s\)\.' \
  "$work/st-scen-agree.out"
# Both sides run in the fixture, so that a path an argument names from where the sensor runs, as
# --hand-off's, names the same file there: the bash sensor and nuc print where they run.
mkdir -p "$work/st-cwd/scripts"
printf '# T\n\n- **Template release:** v0.15.0\n' > "$work/st-cwd/README.md"
printf '#!/usr/bin/env bash\npwd\n' > "$work/st-cwd/scripts/sensor-x.sh"
printf '#!/usr/bin/env bash\npwd\n' > "$work/st-nuc-cwd" && chmod +x "$work/st-nuc-cwd"
printf '#!/usr/bin/env bash\necho /\n' > "$work/st-nuc-root" && chmod +x "$work/st-nuc-root"
printf 'x\tst_built\t-\n' > "$work/st-scen-one.tsv"
# shellcheck disable=SC2317,SC2329 # run through check
cwd_run() { cp "$1" "$work/st-nuc" && scenarios_run "$2" 1 "$work/st-scen-one.tsv" "$work/st-cwd"; }
cwd_run "$work/st-nuc-cwd" cwd
check "both sides of a sensor scenario run in its fixture" grep -qx 'exit 0' "$work/st-scen-cwd.out"
cwd_run "$work/st-nuc-root" cwd-root
check "a nuc that runs elsewhere than the bash sensor differs" grep -qx 'exit 1' "$work/st-scen-cwd-root.out"

# --- cases: a run over the corpus ---------------------------------------------------------

# The release whose last runner the fixtures' corpora keep, in place of v0.15.0, through
# PARITY_LAST_RUNNER; and no pin of a copied table but where a case gives one.
LAST=v9.9.7
: > "$work/no-blobs"
export PARITY_TABLE_BLOBS="$work/no-blobs" PARITY_PASS_BLOBS="$work/no-blobs"

# The template's tree of a last runner: TEMPLATE-SETUP.md, a fixture table, a host's table, a
# Project Layout whose entry of scripts/ the variant without scripts/ drops, a nuc.toml whose
# minimum the release commit raises, a Dev Container lock whose entry of the Feature of nuc it
# moves, and a runner whose list is two lines and a host loop, each of which it prints as passed;
# its tag v9.9.9, which the harness fetches through file://. Its README names v0.14.2.
src="$work/src-tables"
mkdir -p "$src/scripts/fixtures" "$src/scripts/lib" "$src/scripts/host/gh/fixtures" "$src/.devcontainer"
git -C "$src" init -q
git -C "$src" config uploadpack.allowAnySHA1InWant true
printf '# Fixture\n\n- **Template release:** v0.14.2\n' > "$src/README.md"
echo "# Template setup" > "$src/TEMPLATE-SETUP.md"
echo "a case" > "$src/scripts/fixtures/t.txt"
echo 'a host table' > "$src/scripts/host/gh/fixtures/h.txt"
echo '#!/usr/bin/env bash' > "$src/scripts/host/gh/check-x.sh"
printf '%s\n' '# Contributing' '' '```text' 'docs/      # the docs' \
  'scripts/   # the runner and its checks;' '           # they leave with the release' \
  'nuc.toml   # the rules' '```' > "$src/CONTRIBUTING.md"
printf '%s\n' 'minimum = "0.3.0"' 'rules = []' > "$src/nuc.toml"
printf '%s\n' '{' '  "features": {' '    "ghcr.io/hivevm/features/nuc:0": {' '      "version": "0.3.0",' \
  '      "resolved": "ghcr.io/hivevm/features/nuc@sha256:old",' '      "integrity": "sha256:old"' \
  '    }' '  }' '}' > "$src/.devcontainer/devcontainer-lock.json"
# shellcheck disable=SC2016 # the library is the fixture's
printf '%s\n' 'host_scripts() { echo scripts/host/gh/check-x.sh; }' > "$src/scripts/lib/host.sh"
# shellcheck disable=SC2016 # the runner is the fixture's
printf '%s\n' '#!/usr/bin/env bash' 'ROOT="$(cd "$(dirname "$0")/.." && pwd)"' \
  'source "$(dirname "$0")/lib/host.sh"' 'run() { echo "ok: $1 (0 s) — fine"; }' \
  'run "Docs" scripts/check-docs.sh' 'run "Shell lint" scripts/check-shell.sh' \
  'while IFS= read -r script; do' '  host="${script#scripts/host/}"' \
  '  run "${host%%/*}: ${script##*/}" "$script"' 'done < <(host_scripts "$ROOT")' \
  > "$src/scripts/check-all.sh"
git -C "$src" add -A
git -C "$src" -c user.name=F -c user.email=f@example.invalid -c core.hooksPath=/dev/null commit -q -m tables
git -C "$src" tag v9.9.9
pin="$(git -C "$src" rev-parse HEAD)"

# entry <name> <url> <commit> [<release>] — one entry of a corpus, the last runner of the release
# where one is given.
entry() {
  printf '[[repository]]\nname = "%s"\nurl = "%s"\ncommit = "%s"\n' "$1" "$2" "$3"
  [[ -z "${4:-}" ]] || printf 'last-runner = "%s"\n' "$4"
}
# corpus <file> <entry lines> — the corpus file, printed as its path.
corpus() { printf '%s' "$2" > "$1"; echo "$1"; }
last="$(corpus "$work/last.toml" "$(entry tables "file://$src" "$pin" "$LAST")")"
unkeyed="$(corpus "$work/unkeyed.toml" "$(entry tables "file://$src" "$pin")")"

# What the gate of the stand-in prints, and its exit, for the variant without scripts/.
GATE_AGREES=$'ok: Docs (0 s) — fine\nok: gh: check-x.sh (0 s) — fine'
says() { printf '%s\n' "$1" > "$work/gate-says"; echo "${2:-0}" > "$work/gate-exit"; }
says "$GATE_AGREES"
# The stand-in nuc: its gate prints the lines of gate-says and exits with gate-exit, but fails Docs
# on a tree whose README does not name v9.9.7 or whose CONTRIBUTING.md keeps a layout line of
# scripts/. Its first line names bash by its path, since the harness runs the gate with git alone
# on the PATH, and it reads the files with builtins alone.
nuc_of() {
  local f="$work/nuc-stand-in"
  # shellcheck disable=SC2016 # the script is the stand-in's
  printf '%s\n' "#!$(command -v bash)" \
    '[[ "$1" == gate ]] || exit 0' \
    'named=0; while IFS= read -r l; do [[ "$l" == "- **Template release:** v9.9.7" ]] && named=1; done < README.md' \
    '((named)) || { printf "FAILED:\n  - Docs\n"; exit 1; }' \
    '[[ -f CONTRIBUTING.md ]] && while IFS= read -r l; do [[ "$l" == scripts/* ]] && { printf "FAILED:\n  - Docs\n"; exit 1; }; done < CONTRIBUTING.md' \
    "while IFS= read -r l; do printf '%s\\n' \"\$l\"; done < $(printf %q "$work/gate-says")" \
    "exit \"\$(< $(printf %q "$work/gate-exit"))\"" > "$f"
  chmod +x "$f"
  echo "$f"
}
NUC="$(nuc_of)"

# run <corpus> [args...] — the harness on the corpus, with the stand-in nuc.
# shellcheck disable=SC2317,SC2329 # run through expect
run() {
  local c="$1"; shift
  env PARITY_LAST_RUNNER="$LAST" bash "$HARNESS" --corpus "$c" --cache "$work/cache" --nuc "$NUC" "$@"
}
# exits_two <command...> — whether the command exits 2, as a malformed input does.
# shellcheck disable=SC2317,SC2329 # run through check
exits_two() { "$@" > /dev/null 2>&1; (($? == 2)); }

expect pass "the entry of the last runner, its README naming the release" "" \
  traced "$work/corpus.trace2" run "$last"
check "no run over the corpus starts a maintenance" unmaintained "$work/corpus.trace2"
expect pass "the filled cache is used again, the tree reset" "" run "$last"
check "the run leaves the cached tree as pinned but for its README" \
  bash -c "test \"\$(git -C \"$work/cache/tables\" status --porcelain --untracked-files=all)\" == ' M README.md'"
expect fail "an entry without the key 'last-runner' is refused" \
  "tables — the corpus keeps the tree of the last runner of $LAST alone" run "$unkeyed"
expect fail "a corpus without the entry of the last runner fails" \
  "no entry carries 'last-runner = \"$LAST\"'" run "$unkeyed"
other="$(corpus "$work/other.toml" "$(entry tables "file://$src" "$pin" v9.9.6)")"
expect fail "an entry of the last runner of another release is refused" \
  "tables — the corpus keeps the tree of the last runner of $LAST alone" run "$other"
expect fail "the entry of a release once the default keeps v0.15.0 is refused" \
  "no entry carries 'last-runner = \"v0.15.0\"'" \
  bash "$HARNESS" --corpus "$last" --cache "$work/cache" --nuc "$NUC"
beside="$(corpus "$work/beside.toml" "$(entry tables "file://$src" "$pin" "$LAST")
$(entry gone "file://$work/no-such-repository" "$pin")")"
out="$(run "$beside" 2>&1)"; rc=$?
check "an entry beside the last runner fails the run" test "$rc" -eq 1
check "it is named as refused" grep -qF "gone — the corpus keeps the tree of the last runner" <<< "$out"
check "it is never fetched" bash -c "! grep -qF 'gone — the cache could not be filled' <<< \"\$1\"" _ "$out"
check "the last runner beside it is compared all the same" \
  grep -qF "nuc gate agrees with the runner on each of its 2 entries" <<< "$out"
twice="$(corpus "$work/twice.toml" "$(entry tables "file://$src" "$pin" "$LAST")
$(entry late "file://$src" "$pin" "$LAST")")"
check "a second entry with 'last-runner' of the same release exits 2" exits_two run "$twice"
expect fail "a second entry with 'last-runner' of the same release is named" \
  "two entries carry 'last-runner = \"$LAST\"'" run "$twice"
gone="$(corpus "$work/gone.toml" "$(entry gone "file://$work/no-such-repository" "$pin" "$LAST")")"
expect fail "a cache that cannot be filled fails" "the cache could not be filled" run "$gone"
short="$(corpus "$work/short.toml" "$(entry tables "file:///x" abc "$LAST")")"
expect fail "a commit that is no full SHA is refused" "a 40-hex commit" run "$short"
for key in 'cost = 8.65' 'hooks = true' 'branch = "main"'; do
  printf '%s\n%s\n' "$(entry tables "file://$src" "$pin" "$LAST")" "$key" > "$work/key.toml"
  check "a key the corpus does not have, '$key', exits 2" exits_two run "$work/key.toml"
done
printf '# Fixture\n' > "$work/no-line.md"
src_none="$work/src-none"
git clone -q "$src" "$src_none" && git -C "$src_none" config uploadpack.allowAnySHA1InWant true
cp "$work/no-line.md" "$src_none/README.md"
git -C "$src_none" -c user.name=F -c user.email=f@example.invalid -c core.hooksPath=/dev/null commit -q -am "no line"
none="$(corpus "$work/none.toml" "$(entry tables-none "file://$src_none" "$(git -C "$src_none" rev-parse HEAD)" "$LAST")")"
expect fail "a last runner whose README has no release line fails" \
  "its README has no 'Template release' line to name $LAST on" run "$none"

# The pins of the copied fixture tables (TEST-tables-copied-from-last-runner): read at the tag
# v9.9.9 of the template, or at the commit of the last runner for its release.
printf 'v9.9.9 %s t.txt\n' "$(git -C "$src" rev-parse v9.9.9:scripts/fixtures/t.txt)" > "$work/blobs-good"
printf 'v9.9.9 %s t.txt\n' "$(printf 'other\n' | git hash-object --stdin)" > "$work/blobs-other"
sed 's/^v9.9.9/v9.9.8/' "$work/blobs-good" > "$work/blobs-no-tag"
# pinned <blobs> <corpus> [args...] — the harness on the corpus, the pins those of the file.
# shellcheck disable=SC2317,SC2329 # run through expect
pinned() { local b="$1"; shift; PARITY_TABLE_BLOBS="$b" run "$@"; }
expect pass "a pin the template's tag bears out" "" pinned "$work/blobs-good" "$last"
expect fail "a pin the template's tag does not bear out" "t.txt is not the blob v9.9.9 holds at scripts/fixtures/t.txt" \
  pinned "$work/blobs-other" "$last"
expect fail "a pin whose tag cannot be read" "the tag v9.9.8 cannot be read" pinned "$work/blobs-no-tag" "$last"
expect fail "a pin without the tree of the template in the corpus" "no tree of the template in the corpus" \
  pinned "$work/blobs-good" "$unkeyed"
sed 's/^v9.9.9/v9.9.7/' "$work/blobs-good" > "$work/blobs-last"
sed 's/^v9.9.9/v9.9.7/' "$work/blobs-other" > "$work/blobs-last-other"
expect pass "a pin of a release without scripts/ that the commit of its last runner bears out" "" \
  pinned "$work/blobs-last" "$last"
expect fail "a pin of a release without scripts/ that the commit of its last runner does not bear out" \
  "t.txt is not the blob the last runner of v9.9.7, $pin, holds at scripts/fixtures/t.txt" \
  pinned "$work/blobs-last-other" "$last"
# A pin that moves after a run: the cache holds the last runner's ref at another commit.
git -C "$work/cache/.tables" update-ref refs/last-runner/v9.9.7 \
  "$(git -C "$work/cache/.tables" commit-tree "$(git -C "$work/cache/.tables" mktree < /dev/null)" -m other)"
expect pass "a pin of a release without scripts/ moved since the cache read its last runner" "" \
  pinned "$work/blobs-last" "$last"
# A host adapter's table is pinned by its path under scripts/, in the list of the copied tables
# alone.
printf 'v9.9.9 %s host/gh/fixtures/h.txt\n' "$(git -C "$src" rev-parse v9.9.9:scripts/host/gh/fixtures/h.txt)" > "$work/blobs-host"
printf 'v9.9.9 %s host/gh/fixtures/h.txt\n' "$(printf 'other\n' | git hash-object --stdin)" > "$work/blobs-host-other"
printf 'v9.9.9 %s host/gh/check-x.sh\n' "$(git -C "$src" rev-parse v9.9.9:scripts/host/gh/check-x.sh)" > "$work/blobs-host-outside"
expect pass "a pin of a host's table the template's tag bears out" "" pinned "$work/blobs-host" "$last"
expect fail "a pin of a host's table the template's tag does not bear out" \
  "h.txt is not the blob v9.9.9 holds at scripts/host/gh/fixtures/h.txt" pinned "$work/blobs-host-other" "$last"
check "a pin of a host's file outside its fixtures/ exits 2" exits_two pinned "$work/blobs-host-outside" "$last"
# The pins of the tables of the scripts nuc gate passes (API-gate-runs-runner-lists), read from
# the same tag at scripts/fixtures/.
# passed <blobs> <corpus> — the harness on the corpus, the pins of those tables those of the file.
# shellcheck disable=SC2317,SC2329 # run through expect
passed() { PARITY_PASS_BLOBS="$1" run "$2"; }
expect pass "a pin of a table of a script nuc gate passes that the template's tag bears out" "" \
  passed "$work/blobs-good" "$last"
expect fail "a pin of a table of a script nuc gate passes that the template's tag does not bear out" \
  "t.txt is not the blob v9.9.9 holds at scripts/fixtures/t.txt" passed "$work/blobs-other" "$last"
check "a host's table in the list of the tables nuc gate passes exits 2" exits_two passed "$work/blobs-host" "$last"
printf 'v9.9.9 nohash t.txt\n' > "$work/blobs-malformed"
check "a malformed list of pins exits 2" exits_two pinned "$work/blobs-malformed" "$last"
check "a missing list of pins exits 2" exits_two pinned "$work/no-such-blobs" "$last"

# The tag of a release without scripts/, once it exists: its commit merges the last runner, its
# first parent, and a hand-off, whose one parent is the release commit, whose one parent is the
# last runner; the tree of all three is the last runner's without scripts/, the README naming the
# release; a release without its tag yet passes (TEST-parity-runs-as-declared-check).
# release_tag <kind> — the tag v9.9.7 in the source repository of the tables, on a commit of the
# kind: 'good', 'single' (the release commit tagged, not the merge), 'bare' (a merge of the
# release commit, without its hand-off), 'orphan' (a first parent other than the last runner),
# 'deep' (a release commit on another commit on the last runner), 'merged' (a hand-off that also
# merges the last runner), 'twofold' (a release commit that also merges another commit on the last
# runner), 'split' (the release commit
# keeps scripts/, its hand-off not), 'handed' (the hand-off brings scripts/ back), 'kept'
# (scripts/ kept), 'moved' (a file of scripts/ at its new path, as PARITY_MOVES names it),
# 'layout' (CONTRIBUTING.md keeps the entry of scripts/), 'raised' (nuc.toml's minimum 9.9.9, as
# PARITY_MINIMUM names it), or 'locked' (the lock's entry of the Feature of nuc at 9.9.9, as
# PARITY_LOCK names it).
# made <tree> <commit-tree args>... — a commit of the tree in the source repository of the tables,
# by a fixed identity.
made() {
  GIT_AUTHOR_NAME=F GIT_AUTHOR_EMAIL=f@example.invalid GIT_COMMITTER_NAME=F \
    GIT_COMMITTER_EMAIL=f@example.invalid git -C "$work/src-tables" commit-tree "$@"
}
release_tag() {
  local src="$work/src-tables" pin idx tree blob commit base inner outer first lock
  pin="$(cat "$work/src-tables.commit")" idx="$work/release-tag.index"
  lock=.devcontainer/devcontainer-lock.json
  rm -f "$idx"
  GIT_INDEX_FILE="$idx" git -C "$src" read-tree "$pin^{tree}"
  [[ "$1" == kept ]] || GIT_INDEX_FILE="$idx" git -C "$src" rm -q -r --cached -- scripts
  if [[ "$1" == moved ]]; then
    GIT_INDEX_FILE="$idx" git -C "$src" update-index --add \
      --cacheinfo "100644,$(git -C "$src" rev-parse "$pin:scripts/fixtures/t.txt"),docs/t.txt"
  fi
  if [[ "$1" != layout ]]; then
    blob="$(git -C "$src" show "$pin:CONTRIBUTING.md" | sed '/^scripts\//,/^nuc/{/^nuc/!d}' | git -C "$src" hash-object -w --stdin)"
    GIT_INDEX_FILE="$idx" git -C "$src" update-index --cacheinfo "100644,$blob,CONTRIBUTING.md"
  fi
  if [[ "$1" == raised ]]; then
    blob="$(git -C "$src" show "$pin:nuc.toml" | sed 's/0\.3\.0/9.9.9/' | git -C "$src" hash-object -w --stdin)"
    GIT_INDEX_FILE="$idx" git -C "$src" update-index --cacheinfo "100644,$blob,nuc.toml"
  fi
  if [[ "$1" == locked ]]; then
    blob="$(git -C "$src" show "$pin:$lock" | sed 's/"0\.3\.0"/"9.9.9"/; s/sha256:old/sha256:new/' | git -C "$src" hash-object -w --stdin)"
    GIT_INDEX_FILE="$idx" git -C "$src" update-index --cacheinfo "100644,$blob,$lock"
  fi
  blob="$(git -C "$src" show "$pin:README.md" | sed 's/v0\.14\.2/v9.9.7/' | git -C "$src" hash-object -w --stdin)"
  GIT_INDEX_FILE="$idx" git -C "$src" update-index --cacheinfo "100644,$blob,README.md"
  tree="$(GIT_INDEX_FILE="$idx" git -C "$src" write-tree)"
  base="$pin"
  [[ "$1" == deep ]] && base="$(made "$pin^{tree}" -p "$pin" -m "a first step")"
  inner="$tree" outer="$tree"
  [[ "$1" == split ]] && inner="$pin^{tree}"
  [[ "$1" == handed ]] && outer="$pin^{tree}"
  if [[ "$1" == twofold ]]; then
    commit="$(made "$inner" -p "$base" -p "$(made "$pin^{tree}" -p "$pin" -m "a side step")" -m "release $1")"
  else
    commit="$(made "$inner" -p "$base" -m "release $1")"
  fi
  deep_release="$commit"
  if [[ "$1" == merged ]]; then
    commit="$(made "$outer" -p "$commit" -p "$pin" -m "hand-off $1")"
  elif [[ "$1" != single && "$1" != bare ]]; then
    commit="$(made "$outer" -p "$commit" -m "hand-off $1")"
  fi
  first="$pin"
  [[ "$1" == orphan ]] && first="$(made "$pin^{tree}" -m "another main")"
  [[ "$1" == single ]] || commit="$(made "$tree" -p "$first" -p "$commit" -m "merge release $1")"
  git -C "$src" -c user.name=F -c user.email=f@example.invalid tag -f -a -m "NUC v9.9.7" v9.9.7 "$commit" > /dev/null
}
echo "$pin" > "$work/src-tables.commit"
out="$(run "$last" 2>&1)"
check "a release without its tag yet passes the check of its tag" \
  grep -qF 'the tags of the releases without scripts/ — 1 release(s)' <<< "$out"
release_tag good
expect pass "a tag whose commit merges the last runner and a hand-off on its release commit, each tree without scripts/" "" \
  run "$last"
release_tag single
expect fail "a tag on the release commit, not on its merge" \
  "not a merge of the last runner" run "$last"
release_tag bare
expect fail "a tag on the merge of a release commit without its hand-off" \
  "its release commit $(cat "$work/src-tables.commit") has the parent(s)" run "$last"
release_tag deep
expect fail "a tag on the merge of a release commit on another commit" \
  "its release commit $deep_release has the parent(s)" run "$last"
release_tag merged
expect fail "a tag on the merge of a hand-off that also merges the last runner" \
  "not one release commit" run "$last"
release_tag twofold
expect fail "a tag on the merge of a release commit of two parents" \
  "its release commit $deep_release has the parent(s) '$(cat "$work/src-tables.commit") " \
  run "$last"
release_tag split
expect fail "a tag on a merge whose release commit keeps scripts/" \
  "the tree of its release commit" run "$last"
release_tag handed
expect fail "a tag on a merge whose hand-off brings scripts/ back" \
  "the tree of its hand-off" run "$last"
release_tag kept
expect fail "a tag whose tree keeps scripts/" \
  "the tag v9.9.7 — its tree is not the variant without scripts/ of $(cat "$work/src-tables.commit"); it differs at: scripts/" \
  run "$last"
release_tag layout
expect fail "a tag whose CONTRIBUTING.md keeps the layout entry of scripts/" \
  "it differs at: CONTRIBUTING.md" run "$last"
release_tag orphan
expect fail "a tag on a merge whose first parent is not the last runner" \
  "not a merge of the last runner" run "$last"
release_tag moved
expect fail "a tag with a file at a path the release does not move it to" \
  "it differs at: docs/t.txt" run "$last"
# shellcheck disable=SC2317,SC2329 # run through expect
moving() { PARITY_MOVES="v9.9.7 scripts/fixtures/t.txt docs/t.txt" run "$@"; }
expect pass "a tag with each file the release moves at its new path" "" moving "$last"
# shellcheck disable=SC2317,SC2329 # run through expect
raising() { PARITY_MINIMUM="v9.9.7 9.9.9" run "$@"; }
release_tag good
expect fail "a tag whose nuc.toml keeps the minimum the release raises" \
  "it differs at: nuc.toml" raising "$last"
release_tag raised
expect pass "a tag whose nuc.toml names the minimum the release raises it to" "" \
  raising "$last"
expect fail "a tag whose nuc.toml raises a minimum the release does not" \
  "it differs at: nuc.toml" run "$last"
# shellcheck disable=SC2317,SC2329 # run through expect
locking() { PARITY_LOCK="v9.9.7 9.9.9 sha256:new" run "$@"; }
release_tag good
expect fail "a tag whose Dev Container lock keeps the Feature of nuc the release moves" \
  "it differs at: .devcontainer/devcontainer-lock.json" locking "$last"
release_tag locked
expect pass "a tag whose Dev Container lock names the Feature of nuc the release moves it to" "" \
  locking "$last"
expect fail "a tag whose Dev Container lock moves a Feature the release does not" \
  "it differs at: .devcontainer/devcontainer-lock.json" run "$last"
git -C "$work/src-tables" tag -d v9.9.7 > /dev/null
# The variant without scripts/ of a last runner: nuc gate there, with git alone on the PATH, is
# compared with the runner on the tree, label by label (TEST-parity-runs-as-declared-check).
check "the variant without scripts/ names the entries nuc gate agrees on" \
  grep -qF 'without scripts/ — nuc gate agrees with the runner on each of its 2 entries' <<< "$out"
printf 'FAILED:\n  - Docs\n' > "$work/gate-says" && echo 1 > "$work/gate-exit"
expect fail "nuc gate fails an entry the runner passes on the variant without scripts/" \
  "'Docs': the runner passed, nuc gate failed" run "$last"
printf 'ok: Docs (0 s) — fine\nok: Other (0 s) — fine\n' > "$work/gate-says" && echo 0 > "$work/gate-exit"
expect fail "nuc gate shows an entry the runner's list lacks" \
  "nuc gate shows 'ok: Other (0 s) — fine', which names no line of the runner" run "$last"
printf 'nuc: no list — not decided\n' > "$work/gate-says" && echo 2 > "$work/gate-exit"
expect fail "nuc gate that cannot decide the variant without scripts/" "nuc gate exits 2" \
  run "$last"
: > "$work/gate-says" && echo 0 > "$work/gate-exit"
expect fail "nuc gate that shows no entry on the variant without scripts/" \
  "nuc gate shows no line of the runner's list" run "$last"
printf 'ok: Docs (0 s) — fine\nok: Script modes (0 s) — fine\n' > "$work/gate-says"
expect pass "an entry the list cuts from a runner's line is compared with that line" "" \
  run "$last"
printf 'ok: Docs (0 s) — fine\nFAILED:\n  - Script modes\n' > "$work/gate-says" && echo 1 > "$work/gate-exit"
expect fail "an entry the list cuts from a runner's line that fails where the line passes" \
  "'Script modes': the runner passed, nuc gate failed" run "$last"
printf 'ok: Docs (0 s) — fine\nok: Comment line width — skipped — nuc.toml leaves off comments/width\n' \
  > "$work/gate-says" && echo 0 > "$work/gate-exit"
expect pass "an entry of nuc's own, which no runner has, skipped as its rule is off" "" \
  run "$last"
printf 'ok: Docs (0 s) — fine\nFAILED:\n  - Comment line width\n' > "$work/gate-says" \
  && echo 1 > "$work/gate-exit"
expect fail "an entry of nuc's own, which no runner has, that fails" \
  "'Comment line width', an entry of nuc's own: nuc gate failed" run "$last"
echo 0 > "$work/gate-exit"
# The runner's host loop labels each script its library lists as a check: nuc gate failing it
# where the runner passes it is a difference.
says $'ok: Docs (0 s) — fine\nFAILED:\n  - gh: check-x.sh' 1
expect fail "nuc gate fails a host's check the runner's host loop passes" \
  "'gh: check-x.sh': the runner passed, nuc gate failed" run "$last"
says "$GATE_AGREES"

# The parts run in the last shard alone; every shard reads the tables and the corpus.
expect pass "a shard but the last holds no pin" "" pinned "$work/blobs-other" "$last" --shard 1/2
expect fail "the last shard holds the pins" "is not the blob" \
  pinned "$work/blobs-other" "$last" --shard 2/2
out="$(run "$last" --shard 1/2 2>&1)"
check "a shard but the last runs no part" bash -c "! grep -qF 'nuc gate agrees' <<< \"\$1\"" _ "$out"
check "a shard but the last names that it runs none" grep -qF "shard 1/2, which runs no part" <<< "$out"
expect fail "a shard but the last refuses an entry all the same" \
  "the corpus keeps the tree of the last runner" run "$unkeyed" --shard 1/2
for bad in 0/2 3/2 2 x/y 1/0; do
  check "a shard '$bad' exits 2, as a malformed input does" exits_two run "$last" --shard "$bad"
done
check "a number of jobs that is none exits 2, as a malformed input does" \
  exits_two env PARITY_JOBS=many PARITY_LAST_RUNNER="$LAST" bash "$HARNESS" --corpus "$last" \
    --cache "$work/cache" --nuc "$NUC"
check "an option the harness does not read exits 2" exits_two run "$last" --no-hooks

# --- cases: the replay of the take-ups --------------------------------------------------------

# A template with the tags v0.9.0 and v0.10.0, and a project whose take-up of v0.10.0 is the commit
# after the one it starts from; the stand-ins of nuc write as each case needs, in the directory the
# replay runs them in (API-upgrade-from-v0-15-0).
tu_git() { git -c core.hooksPath=/dev/null -c user.name=t -c user.email=t@x.invalid -C "$@"; }
tu_template="$work/tu-template" tu_project="$work/tu-project"
mkdir -p "$tu_template" "$tu_project"
tu_git "$tu_template" init -q -b main
printf -- '- **Template release:** v0.9.0\n' > "$tu_template/README.md"
echo old > "$tu_template/a.txt"
tu_git "$tu_template" add -A && tu_git "$tu_template" commit -q -m v0.9.0
tu_git "$tu_template" tag -a -m v0.9.0 v0.9.0
echo new > "$tu_template/a.txt"
tu_git "$tu_template" commit -q -am v0.10.0
tu_git "$tu_template" tag -a -m v0.10.0 v0.10.0
tu_git "$tu_project" init -q -b main
printf -- '- **Template release:** v0.9.0\n' > "$tu_project/README.md"
echo old > "$tu_project/a.txt"
echo run > "$tu_project/run.sh" && chmod +x "$tu_project/run.sh"
echo '*.log' > "$tu_project/.gitignore"
tu_git "$tu_project" add -A && tu_git "$tu_project" commit -q -m start
tu_from="$(tu_git "$tu_project" rev-parse HEAD)"
printf -- '- **Template release:** v0.10.0\n' > "$tu_project/README.md"
echo new > "$tu_project/a.txt"
tu_git "$tu_project" commit -q -am take-up
tu_to="$(tu_git "$tu_project" rev-parse HEAD)"
printf 'file://%s\t%s\t%s\tfile://%s\n' "$tu_project" "$tu_from" "$tu_to" "$tu_template" > "$work/take-ups.tsv"
echo '# None.' > "$work/take-up-none.tsv"
printf 'v0.10.0\tb.txt\tthe template only\n' > "$work/take-up-b.tsv"
printf 'file://%s\t%s\t%s\tfile://%s\n' "$work/tu-gone" "$tu_from" "$tu_to" "$tu_template" > "$work/take-ups-gone.tsv"

# tu_nuc <name> <body> — a stand-in of nuc whose run of 'upgrade' is the body, printed as its path.
tu_nuc() {
  local f="$work/take-up-nuc-$1"
  printf '#!/bin/sh\n%s\n' "$2" > "$f"
  chmod +x "$f"
  echo "$f"
}
TU_AGREES='printf -- "- **Template release:** v0.10.0\n" > README.md; echo new > a.txt'

# run_take_ups <nuc> <differences> — the replay alone, on the table of the one take-up.
# shellcheck disable=SC2317,SC2329 # run through expect
run_take_ups() {
  env PARITY_TAKE_UPS="$work/take-ups.tsv" PARITY_TAKE_UP_DIFFERENCES="$2" \
    bash "$HARNESS" --cache "$work/tu-cache" --nuc "$1" --take-ups
}

expect pass "a replay that writes what the take-up holds passes" "" \
  run_take_ups "$(tu_nuc agrees "$TU_AGREES")" "$work/take-up-none.tsv"
expect fail "a replay that writes a path the human left alone fails and names it" \
  "b.txt (??) is written where the take-up has none" \
  run_take_ups "$(tu_nuc more "$TU_AGREES; echo extra > b.txt")" "$work/take-up-none.tsv"
expect pass "a path the table of differences lists for the release passes" "" \
  run_take_ups "$(tu_nuc listed "$TU_AGREES; echo extra > b.txt")" "$work/take-up-b.tsv"
expect fail "a row of the table of differences no replay meets fails" "is listed, and no replay writes it" \
  run_take_ups "$(tu_nuc agrees "$TU_AGREES")" "$work/take-up-b.tsv"
expect fail "a replay that writes other bytes fails" "a.txt ( M) holds other bytes than the take-up" \
  run_take_ups "$(tu_nuc other 'printf -- "- **Template release:** v0.10.0\n" > README.md; echo other > a.txt')" \
  "$work/take-up-none.tsv"
expect pass "a path nuc lists as a judgment is not compared" "" \
  run_take_ups "$(tu_nuc judged "$TU_AGREES; echo mine > c.txt; echo 'c.txt: upgrade/file: merge it [upgrade/file:both]'; exit 1")" \
  "$work/take-up-none.tsv"
expect fail "a replay where nuc upgrade cannot decide fails" "nuc upgrade exits 2" \
  run_take_ups "$(tu_nuc refuses 'echo refused >&2; exit 2')" "$work/take-up-none.tsv"
printf 'file://%s\t%s\n' "$tu_project" "$tu_from" > "$work/take-ups-bad.tsv"
expect fail "a row of the table of take-ups without its four fields is refused" \
  "is not '<url><TAB><commit><TAB><commit><TAB><template url>'" \
  env PARITY_TAKE_UPS="$work/take-ups-bad.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups

# No fetch of a replay starts a maintenance, which would run on in the background beside the next
# fetch. The trace of git shows the fetches first, so that an empty trace does not pass.
tu_trace="$work/take-up.trace"
mkdir -p "$work/take-up.trace2"
expect pass "a replay whose calls of git are traced passes" "" \
  env GIT_TRACE="$tu_trace" GIT_TRACE2="$work/take-up.trace2" PARITY_TAKE_UPS="$work/take-ups.tsv" \
  PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache-trace" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups
check "the trace of a replay shows its fetches" grep -q "built-in: git fetch" "$tu_trace"
check "no fetch of a replay starts a maintenance" unmaintained "$work/take-up.trace2"

# What the replay cannot reach or set up fails, and names it, rather than skipping the take-up.
expect fail "a take-up whose commits cannot be fetched fails" "its commits cannot be fetched from" \
  env PARITY_TAKE_UPS="$work/take-ups-gone.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups
printf 'file://%s\t%s\t%s\tfile://%s\n' "$tu_project" "$tu_from" "$tu_to" "$work/tu-no-template" > "$work/take-ups-no-tags.tsv"
expect fail "a take-up whose tags cannot be fetched fails" "the tags cannot be fetched from" \
  env PARITY_TAKE_UPS="$work/take-ups-no-tags.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache-tags" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups
tu_git "$tu_project" checkout -q -b no-line "$tu_from"
echo '# No release line.' > "$tu_project/README.md"
tu_git "$tu_project" commit -q -am no-line
tu_no_line="$(tu_git "$tu_project" rev-parse HEAD)"
tu_git "$tu_project" checkout -q main
printf 'file://%s\t%s\t%s\tfile://%s\n' "$tu_project" "$tu_from" "$tu_no_line" "$tu_template" > "$work/take-ups-no-line.tsv"
expect fail "a take-up whose README names no release fails" "its README names no release" \
  env PARITY_TAKE_UPS="$work/take-ups-no-line.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups
printf 'v0.10.0\tb.txt\n' > "$work/take-up-bad.tsv"
expect fail "a row of the table of differences without its reason is refused" \
  "is not '<release><TAB><path><TAB><reason>'" \
  run_take_ups "$(tu_nuc agrees "$TU_AGREES")" "$work/take-up-bad.tsv"
# Each way a path can differ from the take-up fails, an ignored path and the executable bit
# included.
expect fail "a replay that deletes a path the take-up keeps fails" \
  "a.txt ( D) is deleted where the take-up keeps it" \
  run_take_ups "$(tu_nuc deletes 'printf -- "- **Template release:** v0.10.0\n" > README.md; rm a.txt')" \
  "$work/take-up-none.tsv"
expect fail "a replay that writes an ignored path the human left alone fails" \
  "x.log (!!) is written where the take-up has none" \
  run_take_ups "$(tu_nuc ignored "$TU_AGREES; echo log > x.log")" "$work/take-up-none.tsv"
expect fail "a replay that writes another executable bit fails" \
  "a.txt ( M) has another executable bit than the take-up" \
  run_take_ups "$(tu_nuc mode "$TU_AGREES; chmod +x a.txt")" "$work/take-up-none.tsv"
expect fail "a replay that drops the executable bit the take-up keeps fails" \
  "run.sh ( M) has another executable bit than the take-up" \
  run_take_ups "$(tu_nuc unmode "$TU_AGREES; chmod -x run.sh")" "$work/take-up-none.tsv"
# A commit whose tree holds an entry '.git', which git refuses to check out: the replay of a
# take-up from it cannot be set up.
tu_blob="$(echo evil | tu_git "$tu_project" hash-object -w --stdin)"
tu_inner="$(printf '100644 blob %s\tevil\n' "$tu_blob" | tu_git "$tu_project" mktree)"
tu_tree="$({ tu_git "$tu_project" ls-tree "$tu_from"; printf '040000 tree %s\t.git\n' "$tu_inner"; } \
  | tu_git "$tu_project" mktree)"
tu_unset="$(tu_git "$tu_project" commit-tree "$tu_tree" -p "$tu_from" -m unsettable)"
tu_git "$tu_project" branch unsettable "$tu_unset"
printf 'file://%s\t%s\t%s\tfile://%s\n' "$tu_project" "$tu_unset" "$tu_to" "$tu_template" > "$work/take-ups-unset.tsv"
expect fail "a take-up whose replay cannot be set up fails" \
  "take-up v0.9.0 -> v0.10.0 — its replay could not be set up" \
  env PARITY_TAKE_UPS="$work/take-ups-unset.tsv" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv" \
  bash "$HARNESS" --cache "$work/tu-cache" --nuc "$(tu_nuc agrees "$TU_AGREES")" --take-ups
# A run over the corpus reads the tables of the take-ups before any part, and replays them in its
# last shard.
# run_with_take_ups <table> [args...] — the harness on the corpus of the last runner, replaying the
# table.
# shellcheck disable=SC2317,SC2329 # run through expect
run_with_take_ups() {
  local t="$1"; shift
  (export PARITY_TAKE_UPS="$t" PARITY_TAKE_UP_DIFFERENCES="$work/take-up-none.tsv"; run "$last" "$@")
}
for shard in 2/2 1/2; do
  out="$(run_with_take_ups "$work/take-ups-bad.tsv" --shard "$shard" 2>&1)"; rc=$?
  if ((rc == 2)) && [[ "$out" == *"is not '<url><TAB><commit><TAB><commit><TAB><template url>'"* \
    && "$out" != *"Parity check: the preparation"* ]]; then
    passed=$((passed + 1))
  else
    failed=$((failed + 1))
    echo "FAIL: shard $shard refuses a malformed table of the take-ups before any part (exit $rc)" >&2
    while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
  fi
done
expect fail "a run over the corpus replays the take-ups in its last shard" "its commits cannot be fetched from" \
  run_with_take_ups "$work/take-ups-gone.tsv"
expect pass "a shard but the last replays no take-up" "" run_with_take_ups "$work/take-ups-gone.tsv" --shard 1/2

# --- cases: the seconds of each part ----------------------------------------------------------

# Each part a run makes ends, where it passes, in a line that names its seconds, '(<n> s)' before
# its last period, and a run names the parts it ran and no other. The table: a part, and the runs
# that make it, 'all' a run of the one shard, 'first' and 'last' the shards 1/2 and 2/2.
PARTS=(
  $'the preparation\tall first last'
  $'the pins of the blob lists\tall last'
  $'the tags of the releases without scripts/\tall last'
  $'the sensor scenarios\tall last'
  $'the branch scenarios\tall last'
  $'the gate without scripts/\tall last'
  $'the take-ups\tall last'
)
run "$last" > "$work/seconds-all.out" 2>&1
run "$last" --shard 1/2 > "$work/seconds-first.out" 2>&1
run "$last" --shard 2/2 > "$work/seconds-last.out" 2>&1
# timed <file> <part> — whether the file holds the part's line, its seconds named.
# shellcheck disable=SC2317,SC2329 # run through check
timed() { grep -qE "^Parity check: $2 — .* \([0-9]+ s\)\.$" "$1"; }
# untimed <file> <part> — whether the file holds no line of the part at all.
# shellcheck disable=SC2317,SC2329 # run through check
untimed() { ! grep -qF "Parity check: $2 — " "$1"; }
for row in "${PARTS[@]}"; do
  IFS=$'\t' read -r part runs <<< "$row"
  for kind in all first last; do
    if [[ " $runs " == *" $kind "* ]]; then
      check "the run '$kind' names the seconds of $part" timed "$work/seconds-$kind.out" "$part"
    else
      check "the run '$kind' names no line of $part, which it does not run" \
        untimed "$work/seconds-$kind.out" "$part"
    fi
  done
done
# The preparation, as each part, names its seconds only where it passed: a tree that cannot be
# fetched leaves its line out.
run "$gone" > "$work/seconds-gone.out" 2>&1
check "a preparation in which the tree cannot be fetched names no seconds" \
  untimed "$work/seconds-gone.out" "the preparation"
check "that run names the tree it could not fetch" grep -q "the cache could not be filled" "$work/seconds-gone.out"
for kind in all first last; do
  check "the line that passes the run '$kind' names its seconds" \
    grep -qE '^Parity check passed \(.*; [0-9]+ s\)\.$' "$work/seconds-$kind.out"
done

summary "Parity harness self-test"
