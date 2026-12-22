# shellcheck shell=bash
# The comparison of the subcommands of nuc branch (API-branch-commands-keep-remote-hooks),
# sourced by scripts/check-parity.sh.
# Verifies: G-10
#
# Each row of tests/parity/branches.tsv names a subcommand, the git state it runs on, and its
# arguments. The state is a function of tests/parity/branch-scenarios.sh, which builds a fixture
# repository with a local bare remote through git, its README carrying the release line of the
# template tree it runs for, BRANCH_TREE, whose files it may copy. It runs on each template tree of
# the corpus that holds the script the subcommand ports, from the earliest release whose script
# nuc branch acts as; a tree that names no release counts as the newest. The fixture is built
# once and copied, so that both sides start from the same objects and refs; the copy's remotes are
# pointed at the copy's own. No other path of the fixture is repointed, so a scenario names no
# absolute path elsewhere in it, such as an alternate or a submodule's git directory, which both
# sides would then share.
#
# Both sides run in their copy's checkout, with the environment cleared to PATH, HOME, and
# LC_ALL=C: the tree's script with '--root <dir>' and the arguments, and 'nuc branch <name> --repo
# <dir>' with the same arguments; the nuc compared stands first on the PATH of the script and of
# the fixture's git, for the template's merge driver that calls it. Each side's state is then
# written down by branch_state: the standard output, the exit status, HEAD, the refs, a rebase or
# a merge in progress, the index, the working tree, and the remote's refs, each ref by the trees
# and all but the committer's date of its history, since a rebase writes its commits at each
# side's own second. The
# two are compared line by line, and any difference fails. The standard error is not compared:
# its wording is each side's own.
#
# PARITY_BRANCH_TABLE and PARITY_BRANCH_SCENARIOS name other files, for
# scripts/test-check-parity.sh. BRANCH_JOBS is the number of scenarios that run at once.
#
# Usage: branch_scenarios <nuc> <work dir> <tree>..., and branch_compare <label> <bash state>
# <nuc state>; each returns 1 on any difference. load_branch_tables returns 2 on a malformed table.

BRANCH_TABLE="${PARITY_BRANCH_TABLE:-$ROOT/tests/parity/branches.tsv}"
BRANCH_SCENARIOS="${PARITY_BRANCH_SCENARIOS:-$ROOT/tests/parity/branch-scenarios.sh}"

# The rows of the table.
bt_names=() bt_states=() bt_args=()

# branch_script <name> — the script the subcommand ports, relative to a tree, and the earliest
# release whose script nuc branch acts as, separated by a space.
branch_script() {
  case "$1" in
    claim) echo .agents/skills/work-tickets/claim.sh v0.11.0 ;;
    drop) echo scripts/drop-merged-branch.sh v0.11.0 ;;
    ready) echo scripts/ready-for-main.sh v0.11.0 ;;
    *) return 1 ;;
  esac
}

# branch_root_option <name> — whether the subcommand's script takes '--root <dir>'. The claim
# script takes none: it runs from the directory it is started in, as the harness starts it.
branch_root_option() {
  [[ "$1" != claim ]]
}

# branch_acts_as <release> <since> — whether nuc branch acts as the script of the release: one at
# or after the earliest, or none, which nuc reads as the newest.
branch_acts_as() {
  [[ -z "$1" ]] && return 0
  [[ "$(printf '%s\n%s\n' "${2#v}" "${1#v}" | sort -V | head -n 1)" == "${2#v}" ]]
}

# load_branch_tables — read the subcommands' runs, and source the scenarios.
load_branch_tables() {
  local row name state args extra i
  bt_names=() bt_states=() bt_args=()
  [[ -r "$BRANCH_TABLE" && -r "$BRANCH_SCENARIOS" ]] \
    || { echo "Parity check: the tables of the branch subcommands are unreadable" >&2; return 2; }
  while IFS= read -r row || [[ -n "$row" ]]; do
    [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r name state args extra <<< "$row"
    if ! [[ "$name" =~ ^[a-z]+$ && "$state" =~ ^[a-z_]+$ && -n "$args" && -z "$extra" ]] \
      || ! branch_script "$name" > /dev/null; then
      echo "Parity check: $BRANCH_TABLE: a row needs a subcommand nuc branch knows, a state, and arguments or '-': '$row'" >&2
      return 2
    fi
    bt_names+=("$name") bt_states+=("$state") bt_args+=("$args")
  done < "$BRANCH_TABLE"
  # shellcheck source=/dev/null # the scenarios are the table's, named by a variable
  source "$BRANCH_SCENARIOS" || return 2
  for i in "${!bt_states[@]}"; do
    declare -F "${bt_states[i]}" > /dev/null || {
      echo "Parity check: $BRANCH_TABLE: the state '${bt_states[i]}' is no function of $BRANCH_SCENARIOS" >&2
      return 2
    }
  done
}

# branch_history <git dir> <rev> — the commits the revision reaches, drawn as a graph, each by its
# tree, its author and date, its committer, and its message: all but the committer's date, so that
# two sides whose commits differ only there, as those a rebase writes at another second do, match.
# A claim's commit, written by each side at its own second with a nonce of its own, is written
# with its author's date and its 'Claim-Id:' value masked.
branch_history() {
  git --git-dir="$1" log --graph --format='%T %an <%ae> %ad %cn <%ce>%n%B' "$2" -- | awk '
    { line[NR] = $0 }
    / [0-9a-f]{40} / && !/Claim-Id:/ { head = NR }
    /Claim-Id: / {
      sub(/Claim-Id: .*/, "Claim-Id: <nonce>", line[NR])
      if (head) { sub(/> .* [-+][0-9]{4} /, "> <date> ", line[head]) }
    }
    END { for (i = 1; i <= NR; i++) print line[i] }'
}

# branch_state <fixture> <stdout> <exit> — the state a side left, one section per part: what it
# wrote on the standard output, its exit status, HEAD, the refs, a rebase or a merge in progress,
# the index, each entry of the working tree that is no directory, a link by its target and a file
# by its checksum and whether it is executable, and the refs of the remote. A ref is written with
# the history it reaches, by tree and subject.
branch_state() {
  local repo="$1/repo" ref git_dir
  git_dir="$(git -C "$repo" rev-parse --absolute-git-dir)"
  echo "== standard output"
  cat "$2"
  echo "== exit"
  echo "$3"
  echo "== HEAD"
  git -C "$repo" symbolic-ref -q HEAD || { echo "detached"; branch_history "$git_dir" HEAD; }
  echo "== refs"
  git -C "$repo" for-each-ref --format='%(refname) %(symref)' | while IFS=' ' read -r ref _; do
    echo "$ref"
    branch_history "$git_dir" "$ref"
  done
  echo "== in progress"
  for ref in rebase-merge rebase-apply MERGE_HEAD; do
    [[ -e "$git_dir/$ref" ]] && echo "$ref"
  done
  [[ -f "$git_dir/rebase-merge/head-name" ]] && cat "$git_dir/rebase-merge/head-name"
  echo "== index"
  git -C "$repo" ls-files -s
  echo "== working tree"
  (cd "$repo" && find . -path ./.git -prune -o ! -type d -print | LC_ALL=C sort | while IFS= read -r f; do
    if [[ -L "$f" ]]; then
      printf 'link %s %s\n' "$(readlink "$f")" "$f"
    elif [[ -x "$f" ]]; then
      printf 'exec %s %s\n' "$(cksum < "$f")" "$f"
    else
      printf 'file %s %s\n' "$(cksum < "$f")" "$f"
    fi
  done)
  echo "== the remote's refs"
  git -C "$1/origin.git" for-each-ref --format='%(refname) %(symref)' | while IFS=' ' read -r ref _; do
    echo "$ref"
    branch_history "$1/origin.git" "$ref"
  done
}

# branch_compare <label> <bash state> <nuc state>
branch_compare() {
  local diffs=() line
  if ! cmp -s "$2" "$3"; then
    while IFS= read -r line; do diffs+=("  $line"); done < <(diff "$2" "$3" | head -n 12)
    echo "Parity check: $1 — the state differs:" >&2
    printf '%s\n' "${diffs[@]}" >&2
    return 1
  fi
}

# branch_copy <from> <to> — the fixture copied, the remotes of its checkout pointed at the copy.
branch_copy() {
  local remote url
  cp -a "$1" "$2" || return 1
  while IFS= read -r remote; do
    url="$(git -C "$2/repo" remote get-url "$remote")" || return 1
    [[ "$url" == "$1"/* ]] && { git -C "$2/repo" remote set-url "$remote" "$2${url#"$1"}" || return 1; }
  done < <(git -C "$2/repo" remote)
}

# branch_scenario <nuc> <release> <row> <script> <dir> <tree> — one row on one tree: its fixture
# built and copied, then both sides run and compared; exit 3 where the fixture could not be built.
branch_scenario() {
  local nuc="$1" release="$2" i="$3" script="$4" dir="$5" tree="$6" args=() root=() brc nrc rc=0
  # The tree's merge driver may call nuc, as the template's shim does from v0.12.0 on: the nuc
  # compared stands first on the PATH of the fixture's git and of the script, alone in a directory
  # of its own, so that nothing else beside it comes first.
  local path="${BRANCH_BIN:?}:$PATH"
  local label="${release:-unreleased}, branch ${bt_names[i]}, state ${bt_states[i]}"
  [[ "${bt_args[i]}" == - ]] || read -r -a args <<< "${bt_args[i]}"
  branch_root_option "${bt_names[i]}" && root=(--root "$dir/bash/repo")
  rm -rf "$dir"
  mkdir -p "$dir/bash"
  if ! { PATH="$path" BRANCH_RELEASE="$release" BRANCH_TREE="$tree" \
    "${bt_states[i]}" "$dir/bash" && branch_copy "$dir/bash" "$dir/nuc"; } > /dev/null 2>&1; then
    echo "Parity check: $label — the state could not be built" >&2
    rm -rf "$dir"
    return 3
  fi
  (cd "$dir/bash/repo" && exec env -i "${GIT_ENV[@]}" PATH="$path" HOME="$HOME" LC_ALL=C bash "$script" \
    "${root[@]}" "${args[@]}") > "$dir/bash.out" 2> /dev/null < /dev/null
  brc=$?
  (cd "$dir/nuc/repo" && exec env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "$nuc" branch \
    "${bt_names[i]}" --repo "$dir/nuc/repo" "${args[@]}") > "$dir/nuc.out" 2> /dev/null < /dev/null
  nrc=$?
  branch_state "$dir/bash" "$dir/bash.out" "$brc" > "$dir/bash.state" 2>&1
  branch_state "$dir/nuc" "$dir/nuc.out" "$nrc" > "$dir/nuc.state" 2>&1
  branch_compare "$label" "$dir/bash.state" "$dir/nuc.state" || rc=1
  rm -rf "$dir"
  return "$rc"
}

# branch_scenarios <nuc> <work dir> <tree>... — every row on each template tree that has its
# script. Up to BRANCH_JOBS run at once, one by default, each into files of its own; their outputs
# follow in the order of the trees and the rows, whatever order they end in.
branch_scenarios() {
  local nuc="$1" work="$2" tree i script since release k=0 j rc=0 n=0 code start="$SECONDS"
  local dir="$work/branch-scenarios" max="${BRANCH_JOBS:-1}"
  [[ "$max" =~ ^[1-9][0-9]*$ ]] || max=1
  shift 2
  [[ "$nuc" == */* && "$nuc" != /* ]] && nuc="$PWD/$nuc"
  mkdir -p "$dir/bin"
  dir="$(cd "$dir" && pwd)"
  ln -sf "$nuc" "$dir/bin/nuc"
  export BRANCH_BIN="$dir/bin"
  for tree in "$@"; do
    release="$(release_of "$tree/README.md")"
    for i in "${!bt_names[@]}"; do
      read -r script since <<< "$(branch_script "${bt_names[i]}")"
      script="$tree/$script"
      if ! [[ -f "$script" ]] || ! branch_acts_as "$release" "$since"; then
        continue
      fi
      [[ "$script" == /* ]] || script="$PWD/$script"
      [[ "$tree" == /* ]] || tree="$PWD/$tree"
      k=$((k + 1))
      while (($(jobs -rp | wc -l) >= max)); do wait -n; done
      { branch_scenario "$nuc" "$release" "$i" "$script" "$dir/$k" "$tree"; echo "$?" > "$dir/$k.rc"; } \
        > "$dir/$k.log" 2> "$dir/$k.err" &
    done
  done
  wait
  for ((j = 1; j <= k; j++)); do
    cat "$dir/$j.log"
    cat "$dir/$j.err" >&2
    code="$(cat "$dir/$j.rc" 2> /dev/null)"
    [[ "$code" == 3 ]] || n=$((n + 1))
    [[ "$code" == 0 ]] || rc=1
    rm -f "$dir/$j.log" "$dir/$j.err" "$dir/$j.rc"
  done
  ((rc)) || echo "Parity check: the branch scenarios — $n run(s), the same state from bash and nuc ($((SECONDS - start)) s)."
  return "$rc"
}
