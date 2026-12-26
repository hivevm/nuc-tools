# shellcheck shell=bash
# The comparison of nuc gate with the runner, scripts/check-all.sh
# (API-gate-runs-runner-lists §11), sourced by
# scripts/check-parity.sh.
#
# Each row of tests/parity/gates.tsv names a scenario, the template trees of the corpus it runs on,
# the option both sides take, a function of tests/parity/gate-scenarios.sh, the labels the runner
# must fail, and the labels nuc gate must leave to CI. A row runs on the trees it names, or on
# every template tree it is given where it names '-'; a row that names a tree the corpus has no
# template tree of fails (gate_check_trees). A tree without scripts/check-all.sh runs none, and one
# no row runs on builds no fixture.
#
# The fixture of a tree is a repository of its own, built once per tree and copied per scenario,
# never in the cache: the tree's files as its HEAD holds them, read by 'git archive'; the
# harness's nuc.toml, tree_config's, in place of the tree's own, committed where the tree tracks
# one and ignored through .git/info/exclude where it does not; and every script a run line of the
# runner names, or its host loop runs, stubbed but those nuc gate runs in-process for the release
# the tree carries, as PARITY_GATE_BLOBS lists them, and the libraries under scripts/lib/, which
# stay the template's.
# A stub keeps the script whole and its mode, and puts after its leading comment block a line
# that prints and 'exit 0', so that its '# Verifies:' and '# Inputs:' lines, and the list the rule
# docs/check-lists reads, stay as the tree has them. Then one commit on main, at a fixed date with
# a fixed identity, and the row's function edits the copy, on main or on a branch it creates,
# committed or not.
#
# Both sides run in the copy's checkout, with the environment cleared to PATH, HOME, LC_ALL=C,
# that of a pull request into main marked ready (CI_ENV), one check at a time, and a lock of the
# scenario's own: 'bash scripts/check-all.sh' with CHECK_ALL_JOBS=1 and CHECK_ALL_LOCK, and
# 'nuc gate' with NUC_GATE_JOBS=1 and NUC_GATE_LOCK, each with the row's option. A runner run
# inside another holds no lock of the outer run's, which a run of its own would wait on. The option
# '--ci' alone is a push, three empty values; '--ci <target>' is a pull request into the target,
# its base and its head the commits the function tags 'base' and 'head'
# (API-gate-runs-runner-lists §14).
#
# The runner's list is its run lines, and in place of the host loop of the runners of v0.13.1 on,
# its four lines exactly the template's, a check for each script the loop runs, labelled
# '<host>: <name>.sh' as the loop labels it (gate_labels). The scripts are those host_scripts of
# the tree's scripts/lib/host.sh lists, the template's bash; a loop whose library cannot list them
# is a difference, and a loop of any other lines labels no check.
#
# Compared (gate_compare): the exit status, and each check's result by the labels of the runner's
# list, read from the summary each side prints, the standard output and error as one: a label
# in the list after the last 'FAILED:' line failed; one whose 'ok:' or 'sensor:' line shows its
# seconds passed; one whose line shows none was skipped, or skipped in changed mode, in the words
# of the runner of the release the tree's README names, those of the newest where it names none. The
# words of the other runners are a difference. A skip in the runner's words for a pull request is a
# result of its own, unselected. On the gate side any other skip is left to CI. It
# agrees where the line's script is a self-test, a test-*.sh under scripts/, a host's included, as
# nuc gate reads one, and the runner's run of it passed or the runner skipped it in changed mode;
# anywhere else it is a difference. A label either side shows twice or not at all, a label of the
# list named twice, an 'ok:' or 'sensor:' line or a FAILED entry that names no label of the list,
# and an exit of either side other than 0 and 1 are each a difference. Wording, order, and
# timings are not compared. A sensor's exit, 1 or 2 as tests/parity/sensor-exits.tsv lists, is a
# failure on either side alike. nuc.toml declares no check in a fixture, so nuc gate runs the
# runner's list alone.
#
# A scenario reaches its state where the runner fails exactly the labels the row names, in the
# order of the list, as the row names them; where nuc gate leaves to CI each label the row names
# for it, so that a nuc gate that runs every line as bash fails; and, with --changed or a pull
# request, where the runner skips one check at least. A scenario that does not reach it fails, since
# agreement on a state never reached decides nothing. With '--ci', nuc gate is in CI, so a label it
# leaves to CI fails the row.
#
# PARITY_GATE_TABLE and PARITY_GATE_SCENARIOS name other files, for scripts/test-check-parity.sh.
# GATE_JOBS is the number of scenarios that run at once.
#
# Usage: gate_scenarios <nuc> <work dir> <tree>..., gate_check_trees <tree name>..., and
# gate_compare <label> <runner> <runner output> <runner exit> <gate output> <gate exit>; each
# returns 1 on any difference. load_gate_tables returns 2 on a malformed table.

GATE_TABLE="${PARITY_GATE_TABLE:-$ROOT/tests/parity/gates.tsv}"
GATE_SCENARIOS="${PARITY_GATE_SCENARIOS:-$ROOT/tests/parity/gate-scenarios.sh}"

# The date and identity of every commit of a fixture, so that a sensor that reads history reads
# the same on both sides, whatever the second each runs at.
GATE_DATE="2026-01-01T00:00:00Z"

# The rows of the table.
gt_names=() gt_trees=() gt_options=() gt_functions=() gt_fails=() gt_to_ci=()

# load_gate_tables — read the scenarios' rows, and source their functions.
load_gate_tables() {
  local row name trees option function fails to_ci extra i
  gt_names=() gt_trees=() gt_options=() gt_functions=() gt_fails=() gt_to_ci=()
  [[ -r "$GATE_TABLE" && -r "$GATE_SCENARIOS" ]] \
    || { echo "Parity check: the tables of the gate scenarios are unreadable" >&2; return 2; }
  while IFS= read -r row || [[ -n "$row" ]]; do
    [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r name trees option function fails to_ci extra <<< "$row"
    if ! [[ "$name" =~ ^[a-z0-9-]+$ && "$trees" =~ ^(-|[a-z0-9-]+(,[a-z0-9-]+)*)$ \
      && "$option" =~ ^(-|--changed|--ci( [a-z][a-z/-]*)?)$ && "$function" =~ ^[a-z_]+$ && -n "$fails" \
      && -n "$to_ci" && -z "$extra" ]]; then
      echo "Parity check: $GATE_TABLE: a row needs a name, trees or '-', '--changed', '--ci', '--ci <target>', or '-', a function, the labels the runner fails or '-', and those nuc gate leaves to CI or '-': '$row'" >&2
      return 2
    fi
    if _contains "$name" "${gt_names[@]}"; then
      echo "Parity check: $GATE_TABLE: the scenario '$name' is named twice" >&2
      return 2
    fi
    gt_names+=("$name") gt_trees+=("$trees") gt_options+=("$option") gt_functions+=("$function")
    gt_fails+=("$fails") gt_to_ci+=("$to_ci")
  done < "$GATE_TABLE"
  # shellcheck source=/dev/null # the scenarios are the table's, named by a variable
  source "$GATE_SCENARIOS" || return 2
  for i in "${!gt_functions[@]}"; do
    declare -F "${gt_functions[i]}" > /dev/null || {
      echo "Parity check: $GATE_TABLE: the function '${gt_functions[i]}' is no function of $GATE_SCENARIOS" >&2
      return 2
    }
  done
}

# gate_check_trees <tree name>... — fail on each tree a row names that is none of the names: a
# moved or renamed pin would drop the scenario.
gate_check_trees() {
  local i tree rc=0
  local -a named
  for i in "${!gt_names[@]}"; do
    [[ "${gt_trees[i]}" == - ]] && continue
    IFS=, read -ra named <<< "${gt_trees[i]}"
    for tree in "${named[@]}"; do
      if ! _contains "$tree" "$@"; then
        echo "Parity check: gate ${gt_names[i]} — it names the tree '$tree', which the corpus has no template tree of" >&2
        rc=1
      fi
    done
  done
  return "$rc"
}

# gate_unchanged — the words of the skip of changed mode of the runner of every release nuc gate
# decides, from v0.14.2 on: its note without --ci does not add that CI runs it.
gate_unchanged() {
  printf '%s\n' "skipped — neither it nor its inputs changed against main"
}

# gate_unselected — the words of the skip of a self-test a pull request leaves out, with --ci.
gate_unselected() {
  printf '%s\n' "skipped — neither it nor its inputs changed in the pull request; the run on main runs it"
}

# gate_results <labels> <output> — the result of each label of the file,
# '<label><TAB><script>' a line as gate_labels writes them, one per line, in the summary of a run:
# '<label><TAB><result>', the result passed, failed, skipped, 'unselected' for the skip of
# gate_unselected, 'misworded' for the skip of changed
# mode in the words of a runner before v0.13.2, not those gate_unchanged reads, a
# skip's text after 'skipped — ' for one other than changed mode's, 'twice', or 'none'; then
# '?<TAB><line>' for each 'ok:' or 'sensor:' line and each FAILED entry that names no label of the
# file. The output is read byte for byte, as both sides write it under LC_ALL=C.
gate_results() {
  LC_ALL=C awk -v unchanged="$(gate_unchanged)" -v unselected="$(gate_unselected)" '
    FNR == NR { split($0, field, "\t"); label[++n] = field[1]; next }
    { line[++m] = $0; if ($0 == "FAILED:") at = m }
    END {
      # The skip of changed mode in the words of the runners: those of v0.14.2 on are a skip, those
      # of the runners before v0.13.2, which add that CI runs it, misworded.
      other = unchanged "; CI runs it"
      for (i = at ? at + 1 : m + 1; i <= m && substr(line[i], 1, 4) == "  - "; i++) {
        l = substr(line[i], 5); known = 0
        for (k = 1; k <= n; k++) if (label[k] == l) { known = 1; seen[k]++; result[k] = "failed" }
        if (!known) unknown[++u] = line[i]
      }
      for (i = 1; i <= (at ? at - 1 : m); i++) {
        l = line[i]
        if (substr(l, 1, 4) == "ok: ") head = substr(l, 5)
        else if (substr(l, 1, 8) == "sensor: ") head = substr(l, 9)
        else continue
        known = 0
        for (k = 1; k <= n; k++) {
          if (substr(head, 1, length(label[k])) != label[k]) continue
          rest = substr(head, length(label[k]) + 1)
          if (rest ~ /^ \([0-9]+ s\)/) r = "passed"
          else if (rest == "") r = "skipped"
          else if (index(rest, " — ") == 1) {
            r = substr(rest, length(" — ") + 1)
            if (r == unselected) r = "unselected"
            else r = (r == unchanged || index(r, "skipped — ") != 1) ? "skipped" : (r == other ? "misworded" : substr(r, length("skipped — ") + 1))
          } else continue
          known = 1; seen[k]++; result[k] = r
        }
        if (!known) unknown[++u] = l
      }
      for (k = 1; k <= n; k++) {
        printf "%s\t%s\n", label[k], (seen[k] > 1 ? "twice" : (seen[k] ? result[k] : "none"))
      }
      for (i = 1; i <= u; i++) printf "?\t%s\n", unknown[i]
    }' "$1" "$2"
}

# gate_said <result> — the result in words, for a difference.
gate_said() {
  case "$1" in
    passed | failed | skipped) echo "$1" ;;
    unselected) echo "skipped it for the pull request" ;;
    twice) echo "showed it twice" ;;
    misworded) echo "skipped it in changed mode in the words of another release's runner" ;;
    none) echo "showed no result" ;;
    *) echo "left it to CI" ;;
  esac
}

# The host loop of the runners of v0.13.1 on (API-gate-runs-runner-lists §3), its four
# lines exactly so, one after the other.
# shellcheck disable=SC2016 # the lines are the runner's, read as text
GATE_LOOP=('while IFS= read -r script; do' '  host="${script#scripts/host/}"'
  '  run "${host%%/*}: ${script##*/}" "$script"' 'done < <(host_scripts "$ROOT")')

# gate_labels <runner> — the label and the script of each of the runner's run lines, in their
# order, separated by a tab. In place of the host loop, each script it runs, labelled as it labels
# it: as host_scripts of the library beside the runner, lib/host.sh, finds them under the root
# above the runner's directory, the template's bash, which runs in a shell of its own with the
# environment cleared to PATH and LC_ALL=C, as the runner's is. A runner that cannot be read, and
# a loop whose scripts cannot be listed so, return 1 with the reason on the standard error, the
# latter after the labels before it; any other form of the loop is no run line, and its scripts'
# lines name no label of the list.
gate_labels() {
  local runner="$1" dir i script host err reason
  local -a lines hosts
  dir="$(dirname "$runner")"
  if [[ ! -r "$runner" || -d "$runner" ]]; then
    echo "the runner's list cannot be read: $runner" >&2
    return 1
  fi
  mapfile -t lines < "$runner"
  for ((i = 0; i < ${#lines[@]}; i++)); do
    if [[ "${lines[i]}" == "${GATE_LOOP[0]}" && "${lines[i + 1]-}" == "${GATE_LOOP[1]}" \
      && "${lines[i + 2]-}" == "${GATE_LOOP[2]}" && "${lines[i + 3]-}" == "${GATE_LOOP[3]}" ]]; then
      err="$(mktemp)" || return 1
      # shellcheck disable=SC2016 # the script is the shell's of its own
      mapfile -t hosts < <(env -i "${GIT_ENV[@]}" PATH="$PATH" LC_ALL=C bash -c 'source "$1" && host_scripts "$2"' \
        _ "$dir/lib/host.sh" "$dir/.." 2> "$err"; echo "$?")
      reason="$(head -n 1 "$err")"
      rm -f "$err"
      if [[ "${hosts[-1]}" != 0 ]]; then
        echo "the runner's host loop lists no scripts: its library lib/host.sh failed${reason:+: $reason}" >&2
        return 1
      fi
      for script in "${hosts[@]:0:${#hosts[@]}-1}"; do
        host="${script#scripts/host/}"
        printf '%s\t%s\n' "${host%%/*}: ${script##*/}" "$script"
      done
      i=$((i + 3))
    elif [[ "${lines[i]}" =~ ^run[[:space:]]+\"([^\"]*)\"([[:space:]]+([^[:space:]]+))? ]]; then
      printf '%s\t%s\n' "${BASH_REMATCH[1]}" "${BASH_REMATCH[3]}"
    fi
  done
}

# gate_left <result> — whether gate_results reads the result as a check left to CI: a skip in
# other words than those of changed mode of either runner or of a pull request.
gate_left() {
  [[ "$1" != passed && "$1" != failed && "$1" != skipped && "$1" != unselected \
    && "$1" != twice && "$1" != none && "$1" != misworded ]]
}

# gate_compare <label> <runner> <runner output> <runner exit> <gate output> <gate exit> — print
# the differences of one run of both sides on a fixture, and return 1 where there are any.
gate_compare() {
  local label="$1" runner="$2" runner_out="$3" runner_rc="$4" gate_out="$5" gate_rc="$6"
  local labels l r g line script
  local -a diffs=() order=()
  local -A from_runner=() from_gate=() scripts=()
  labels="$(mktemp)" || return 1
  line="$(gate_labels "$runner" 2>&1 > "$labels")" || diffs+=("$line")
  while IFS=$'\t' read -r l script; do
    order+=("$l") scripts["$l"]="$script"
  done < "$labels"
  ((${#order[@]})) || diffs+=("the runner's list names no check")
  while IFS= read -r l; do
    diffs+=("the runner's list names the label '$l' twice")
  done < <(cut -f1 "$labels" | sort | uniq -d)
  while IFS=$'\t' read -r l r; do
    if [[ "$l" == "?" ]]; then
      diffs+=("the runner shows a check its list lacks: $r")
    else
      from_runner["$l"]="$r"
    fi
  done < <(gate_results "$labels" "$runner_out")
  while IFS=$'\t' read -r l g; do
    if [[ "$l" == "?" ]]; then
      diffs+=("nuc gate shows a check the list lacks: $g")
    else
      from_gate["$l"]="$g"
    fi
  done < <(gate_results "$labels" "$gate_out")
  rm -f "$labels"
  for l in "${order[@]}"; do
    r="${from_runner["$l"]}" g="${from_gate["$l"]}"
    case "$r" in
      passed | failed | skipped | unselected) ;;
      *) diffs+=("'$l': the runner $(gate_said "$r")"); continue ;;
    esac
    [[ "$r" == "$g" ]] && continue
    # A self-test nuc gate leaves to CI agrees where the runner did not fail it; nothing else
    # may be left to CI. A self-test is a script test-*.sh wherever it lies under scripts/, a
    # host's included.
    script="${scripts["$l"]}"
    if gate_left "$g" && [[ "$r" != failed && "$script" == scripts/* && "${script##*/}" == test-*.sh ]]; then
      continue
    fi
    diffs+=("'$l': the runner $(gate_said "$r"), nuc gate $(gate_said "$g")")
  done
  if [[ "$runner_rc" != 0 && "$runner_rc" != 1 ]]; then
    diffs+=("the runner could not decide (exit $runner_rc)")
  fi
  if [[ "$gate_rc" != 0 && "$gate_rc" != 1 ]]; then
    line="$(grep -m1 '^nuc' "$gate_out" 2>/dev/null)"
    diffs+=("nuc gate could not decide (exit $gate_rc)${line:+: $line}")
  elif [[ "$runner_rc" != "$gate_rc" ]]; then
    diffs+=("the runner exited $runner_rc, nuc gate $gate_rc")
  fi
  if ((${#diffs[@]})); then
    echo "Parity check: $label — ${#diffs[@]} difference(s):" >&2
    printf '  - %s\n' "${diffs[@]}" >&2
    return 1
  fi
}

# gp_git <dir> <args...> — git in a fixture, with the fixed identity and date, unsigned, and
# without hooks.
gp_git() {
  local dir="$1"
  shift
  GIT_AUTHOR_DATE="$GATE_DATE" GIT_COMMITTER_DATE="$GATE_DATE" git -C "${dir:?}" \
    -c user.name=parity -c user.email=parity@example.invalid -c commit.gpgsign=false \
    -c core.hooksPath=/dev/null "$@"
}

# gate_stub <file> — the script stubbed in place: its leading comment block, then a line that
# prints and one that exits 0, then the rest of it, which bash never reaches.
gate_stub() {
  awk -v name="${1##*/}" '
    !done && !/^#/ && !/^[[:space:]]*$/ {
      print "echo \"the parity harness stub of " name "\""
      print "exit 0 # the parity harness stub"
      done = 1
    }
    { print }
    END {
      if (!done) {
        print "echo \"the parity harness stub of " name "\""
        print "exit 0 # the parity harness stub"
      }
    }' "$1" > "$1.stub" && cat "$1.stub" > "$1" && rm -f "$1.stub"
}

# gate_stub_fails <dir> <script> — the stub of the script exits 1: fails where the script is no
# stub, so that a scenario that edits a ported script fails to build.
gate_stub_fails() {
  grep -qx 'exit 0 # the parity harness stub' "$1/$2" 2>/dev/null || return 1
  sed 's/^exit 0 # the parity harness stub$/exit 1 # the parity harness stub/' "$1/$2" > "$1/$2.stub" \
    && cat "$1/$2.stub" > "$1/$2" && rm -f "$1/$2.stub"
}

# gate_fixture <tree> <dir> — the fixture of the tree in the directory, its checkout 'repo', from
# the tree's HEAD, never written in the tree.
gate_fixture() {
  local tree="$1" repo="$2/repo" release script config
  local -a inproc=()
  mkdir -p "$repo" || return 1
  git -C "$tree" archive HEAD | tar -x -C "$repo" || return 1
  release="$(release_of "$repo/README.md")"
  # The lines of the release, its libraries' lines left out: those name no run line's script.
  [[ -n "$release" && -r "$GATE_BLOBS" ]] \
    && mapfile -t inproc < <(awk -v at="$release" '$1 == at && $3 !~ /^lib\// { print "scripts/" $3 }' "$GATE_BLOBS")
  if [[ ! -r "$GATE_BLOBS" ]]; then
    echo "Parity check: gate scenarios on ${tree##*/} — ${GATE_BLOBS#"$ROOT/"} is unreadable; every script its list runs is stubbed, and nuc gate runs none in-process"
  elif ((${#inproc[@]} == 0)); then
    echo "Parity check: gate scenarios on ${tree##*/} — ${GATE_BLOBS#"$ROOT/"} names no script of template release '${release:-none}', which the tree carries; every script its list runs is stubbed, and nuc gate runs none in-process"
  fi
  gate_labels "$repo/scripts/check-all.sh" > "$2/labels" || return 1
  while IFS= read -r script; do
    [[ -f "$repo/$script" ]] && ! _contains "$script" "${inproc[@]}" && { gate_stub "$repo/$script" || return 1; }
  done < <(cut -f2 "$2/labels" | grep '^scripts/' | sort -u)
  config="$(tree_config "$repo")" || return 1
  printf '%s\n' "$config" > "$repo/nuc.toml"
  git init -q -b main "$repo" || return 1
  # A maintenance runs on in the background, and the lock it takes away fails a scenario's copy.
  # The harness turns it off for every git it starts (GIT_ENV); nuc's own git clears those
  # settings, so the repository holds them too.
  git -C "$repo" config maintenance.auto false && git -C "$repo" config gc.auto 0 || return 1
  git -C "$tree" ls-files --error-unmatch nuc.toml > /dev/null 2>&1 || echo '/nuc.toml' >> "$repo/.git/info/exclude"
  gp_git "$repo" add -A && gp_git "$repo" commit -q -m "The fixture of the gate scenarios"
}

# gate_scenario <nuc> <row> <tree> <base> <dir> — one row on one tree: the fixture copied, the
# row's function run on it, both sides run and compared; exit 3 where the scenario could not be
# built.
gate_scenario() {
  local nuc="$1" i="$2" tree="$3" base="$4" dir="$5" rc=0 rrc grc got want r
  local label="gate ${gt_names[i]} on ${tree##*/}" repo="$5/repo"
  local base_commit head_commit skip
  local -a option=() env_both
  rm -rf "$dir"
  mkdir -p "$dir"
  if ! { cp -a "$base/repo" "$repo" \
    && GATE_TREE="$tree" GIT_AUTHOR_DATE="$GATE_DATE" GIT_COMMITTER_DATE="$GATE_DATE" \
      "${gt_functions[i]}" "$repo"; } > /dev/null 2> "$dir/build.err"; then
    echo "Parity check: $label — the scenario could not be built" >&2
    sed 's/^/    /' "$dir/build.err" >&2
    rm -rf "$dir"
    return 3
  fi
  case "${gt_options[i]}" in
    -) ;;
    --ci) option=(--ci "" "" "") ;;
    "--ci "*)
      if ! base_commit="$(git -C "$repo" rev-parse -q --verify 'refs/tags/base^{commit}')" \
        || ! head_commit="$(git -C "$repo" rev-parse -q --verify 'refs/tags/head^{commit}')"; then
        echo "Parity check: $label — the scenario tags no base or no head of its pull request" >&2
        rm -rf "$dir"
        return 3
      fi
      option=(--ci "${gt_options[i]#--ci }" "$base_commit" "$head_commit") ;;
    *) option=("${gt_options[i]}") ;;
  esac
  env_both=("${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}")
  (cd "$repo" && exec env -i "${env_both[@]}" CHECK_ALL_JOBS=1 CHECK_ALL_LOCK="$dir/runner.lock" \
    bash scripts/check-all.sh "${option[@]}") > "$dir/runner.out" 2>&1 < /dev/null
  rrc=$?
  (cd "$repo" && exec env -i "${env_both[@]}" NUC_GATE_JOBS=1 NUC_GATE_LOCK="$dir/gate.lock" \
    "$nuc" gate "${option[@]}") > "$dir/gate.out" 2>&1 < /dev/null
  grc=$?
  gate_compare "$label" "$repo/scripts/check-all.sh" "$dir/runner.out" "$rrc" "$dir/gate.out" "$grc" || rc=1
  # The state the row names, reached on the runner's side.
  got="$(gate_labels "$repo/scripts/check-all.sh" > "$dir/labels" 2> /dev/null \
    && gate_results "$dir/labels" "$dir/runner.out" | awk -F'\t' '$2 == "failed" { print $1 }' | paste -sd, -)"
  want="${gt_fails[i]/#-/}"
  if [[ "$got" != "$want" ]]; then
    echo "Parity check: $label — the runner fails '${got:-none}', not '${want:-none}' as the row says; the scenario does not reach its state" >&2
    rc=1
  fi
  # Each label the row names for nuc gate, left to CI on its side.
  local -a to_ci=()
  [[ "${gt_to_ci[i]}" == - ]] || IFS=, read -ra to_ci <<< "${gt_to_ci[i]}"
  for r in "${to_ci[@]}"; do
    if ! gate_left "$(gate_results "$dir/labels" "$dir/gate.out" | awk -F'\t' -v l="$r" '$1 == l { print $2 }')"; then
      echo "Parity check: $label — nuc gate does not leave '$r' to CI as the row says; the scenario does not reach its state" >&2
      rc=1
    fi
  done
  if [[ "${gt_options[i]}" == --ci* ]]; then
    while IFS=$'\t' read -r got r; do
      if [[ "$got" != "?" ]] && gate_left "$r"; then
        echo "Parity check: $label — nuc gate leaves '$got' to CI with --ci, which is CI" >&2
        rc=1
      fi
    done < <(gate_results "$dir/labels" "$dir/gate.out")
  fi
  case "${gt_options[i]}" in
    --changed) skip=skipped ;;
    "--ci "*) skip=unselected ;;
    *) skip="" ;;
  esac
  if [[ -n "$skip" ]]; then
    r="$(gate_results "$dir/labels" "$dir/runner.out" | awk -F'\t' -v s="$skip" '$2 == s' | wc -l)"
    if ((r == 0)); then
      echo "Parity check: $label — the runner skips no check with ${gt_options[i]}; the scenario does not reach its state" >&2
      rc=1
    fi
  fi
  ((rc)) || echo "Parity check: $label — the same result of each check, and the same exit, $rrc, from the runner and nuc gate."
  rm -rf "$dir"
  return "$rc"
}

# gate_scenarios <nuc> <work dir> <tree>... — every row on each tree it is for, by the tree's
# directory name, that has scripts/check-all.sh. Up to GATE_JOBS run at once, one by default, each
# into files of its own; their outputs follow in the order of the trees and the rows, whatever
# order they end in.
gate_scenarios() {
  local nuc="$1" work="$2" tree name i k=0 j rc=0 n=0 code runs start="$SECONDS"
  local dir="$work/gate-scenarios" max="${GATE_JOBS:-1}"
  [[ "$max" =~ ^[1-9][0-9]*$ ]] || max=1
  shift 2
  [[ "$nuc" == */* && "$nuc" != /* ]] && nuc="$PWD/$nuc"
  mkdir -p "$dir"
  dir="$(cd "$dir" && pwd)"
  for tree in "$@"; do
    [[ "$tree" == /* ]] || tree="$PWD/$tree"
    name="${tree##*/}"
    [[ -f "$tree/scripts/check-all.sh" ]] || continue
    # A tree no row runs on needs no fixture.
    runs=0
    for i in "${!gt_names[@]}"; do
      [[ "${gt_trees[i]}" == - || ",${gt_trees[i]}," == *",$name,"* ]] && runs=1
    done
    ((runs)) || continue
    if ! gate_fixture "$tree" "$dir/base-$name" > "$dir/base-$name.log" 2>&1; then
      echo "Parity check: gate scenarios on $name — the fixture could not be built" >&2
      sed 's/^/    /' "$dir/base-$name.log" >&2
      rc=1
      continue
    fi
    grep '^Parity check: ' "$dir/base-$name.log"
    for i in "${!gt_names[@]}"; do
      [[ "${gt_trees[i]}" == - || ",${gt_trees[i]}," == *",$name,"* ]] || continue
      k=$((k + 1))
      while (($(jobs -rp | wc -l) >= max)); do wait -n; done
      { gate_scenario "$nuc" "$i" "$tree" "$dir/base-$name" "$dir/$k"; echo "$?" > "$dir/$k.rc"; } \
        > "$dir/$k.log" 2> "$dir/$k.err" &
    done
  done
  wait
  for ((j = 1; j <= k; j++)); do
    cat "$dir/$j.log"
    cat "$dir/$j.err" >&2
    code="$(cat "$dir/$j.rc" 2>/dev/null)"
    [[ "$code" == 3 ]] || n=$((n + 1))
    [[ "$code" == 0 ]] || rc=1
    rm -f "$dir/$j.log" "$dir/$j.err" "$dir/$j.rc"
  done
  rm -rf "$dir"/base-*
  ((rc)) || echo "Parity check: the gate scenarios — $n run(s), the same results from the runner and nuc gate ($((SECONDS - start)) s)."
  return "$rc"
}

# The entries a list nuc carries cuts from a part of a runner's line, each '<entry>' then '<line>':
# the entry is compared with that line, as 'Script modes', the rule shell/mode, with 'Shell lint',
# which ran it in the last runner (TEST-parity-runs-as-declared-check).
GATE_CUT_FROM=("Script modes" "Shell lint")

# The entries a list nuc carries holds of its own, which no runner had: 'Comment line width', the
# rule comments/width (API-rule-comments-width §8). The harness's nuc.toml leaves its rule off, so
# each is compared with no line and is a difference only where it fails or shows twice.
GATE_OWN=("Comment line width")

# gate_own <label> — whether the label is one of GATE_OWN.
gate_own() {
  local own
  for own in "${GATE_OWN[@]}"; do
    [[ "$own" == "$1" ]] && return 0
  done
  return 1
}

# gate_repo_of <dir> — the directory a repository of one commit on main, the harness's nuc.toml in
# place of its own, at the fixed date and identity, for gate_without_scripts.
gate_repo_of() {
  tree_config "$1" > "$1/nuc.toml.harness" && mv "$1/nuc.toml.harness" "$1/nuc.toml" \
    && git -C "$1" init -q -b main && git -C "$1" add -A \
    && GIT_AUTHOR_DATE="$GATE_DATE" GIT_COMMITTER_DATE="$GATE_DATE" git -C "$1" \
      -c user.name=Parity -c user.email=parity@example.invalid -c core.hooksPath=/dev/null \
      commit -q -m "the tree"
}

# gate_without_scripts <nuc> <work dir> <name> <tree> <release> — the variant without scripts/ of
# the last runner of the release, the tree of the entry: nuc gate there, with git alone on the PATH,
# so that no bash runs, against the runner on the entry's tree, each with the harness's nuc.toml,
# the README naming the release, and --changed, in a repository of its own of one commit on main,
# never in the cache; the variant's CONTRIBUTING.md lacks the layout entry of scripts/, as in
# without_scripts. Its minimum stays the tree's, since the nuc under test may not yet bear the
# version of the release that carries the list. Each label nuc gate shows is compared by whether
# it failed with the runner's line of that label (TEST-parity-runs-as-declared-check); a label
# the runner's list lacks, but one of GATE_OWN, or
# one it shows twice, is a difference. A line of the runner the list leaves out is no difference
# here: the unit tests of src/gate/lists/tests.rs hold the list to each check of the last runner.
# Returns 1 on any difference.
gate_without_scripts() {
  local nuc="$1" work="$2" name="$3" tree="$4" release="$5" dir entry variant i rc=0
  local label want got bin git_path grc shown=0
  dir="$work/without-scripts/$name" entry="$dir/entry" variant="$dir/variant" bin="$dir/bin"
  rm -rf "$dir" && mkdir -p "$entry" "$bin" || return 1
  if ! { cgit "$tree" archive HEAD | tar -x -C "$entry" \
    && cp "$tree/README.md" "$entry/README.md" \
    && name_release "$entry/README.md" "$release" \
    && cp -a "$entry" "$variant" \
    && rm -rf "$variant/scripts" \
    && { [[ ! -f "$variant/CONTRIBUTING.md" ]] || drop_layout_entry "$variant/CONTRIBUTING.md"; } \
    && gate_repo_of "$entry"; } > /dev/null 2> "$dir/build.err"; then
    echo "Parity check: $name without scripts/ — the copies could not be built" >&2
    sed 's/^/    /' "$dir/build.err" >&2
    return 1
  fi
  for ((i = 0; i + 2 < ${#LAST_RUNNER_MOVES[@]}; i += 3)); do
    [[ "${LAST_RUNNER_MOVES[i]}" == "$release" && -f "$entry/${LAST_RUNNER_MOVES[i + 1]}" ]] || continue
    mkdir -p "$(dirname "$variant/${LAST_RUNNER_MOVES[i + 2]}")" \
      && cp "$entry/${LAST_RUNNER_MOVES[i + 1]}" "$variant/${LAST_RUNNER_MOVES[i + 2]}" || return 1
  done
  gate_repo_of "$variant" > /dev/null 2>&1 || { echo "Parity check: $name without scripts/ — the variant could not be committed" >&2; return 1; }
  git_path="$(command -v git)" && ln -s "$git_path" "$bin/git" || return 1
  (cd "$entry" && exec env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}" \
    CHECK_ALL_JOBS=1 CHECK_ALL_LOCK="$dir/runner.lock" bash scripts/check-all.sh --changed) \
    > "$dir/runner.out" 2>&1 < /dev/null
  (cd "$variant" && exec env -i "${GIT_ENV[@]}" PATH="$bin" HOME="$HOME" LC_ALL=C "${CI_ENV[@]}" \
    NUC_GATE_JOBS=1 NUC_GATE_LOCK="$dir/gate.lock" "$nuc" gate --changed) \
    > "$dir/gate.out" 2>&1 < /dev/null
  grc=$?
  if ((grc > 1)); then
    echo "Parity check: $name without scripts/ — nuc gate exits $grc" >&2
    sed 's/^/    /' "$dir/gate.out" >&2
    return 1
  fi
  if ! gate_labels "$entry/scripts/check-all.sh" > "$dir/labels" 2> "$dir/labels.err"; then
    echo "Parity check: $name without scripts/ — the runner's list cannot be read" >&2
    sed 's/^/    /' "$dir/labels.err" >&2
    return 1
  fi
  gate_results "$dir/labels" "$dir/runner.out" > "$dir/runner.results"
  cp "$dir/labels" "$dir/gate.labels"
  for ((i = 0; i + 1 < ${#GATE_CUT_FROM[@]}; i += 2)); do
    printf '%s\t-\n' "${GATE_CUT_FROM[i]}" >> "$dir/gate.labels"
  done
  for label in "${GATE_OWN[@]}"; do
    printf '%s\t-\n' "$label" >> "$dir/gate.labels"
  done
  gate_results "$dir/gate.labels" "$dir/gate.out" > "$dir/gate.results"
  while IFS=$'\t' read -r label got; do
    if [[ "$label" == "?" ]]; then
      echo "Parity check: $name without scripts/ — nuc gate shows '$got', which names no line of the runner" >&2
      rc=1
      continue
    fi
    [[ "$got" == none ]] && continue
    if gate_own "$label"; then
      if [[ "$got" == failed || "$got" == twice ]]; then
        echo "Parity check: $name without scripts/ — '$label', an entry of nuc's own: nuc gate $(gate_said "$got")" >&2
        rc=1
      fi
      continue
    fi
    want="$(awk -F'\t' -v l="$label" '$1 == l { print $2 }' "$dir/runner.results")"
    for ((i = 0; i + 1 < ${#GATE_CUT_FROM[@]}; i += 2)); do
      [[ -z "$want" && "${GATE_CUT_FROM[i]}" == "$label" ]] || continue
      want="$(awk -F'\t' -v l="${GATE_CUT_FROM[i + 1]}" '$1 == l { print $2 }' "$dir/runner.results")"
    done
    want="${want:-none}"
    if [[ "$got" == twice || "$want" == twice || "$want" == none ]]; then
      echo "Parity check: $name without scripts/ — '$label': the runner $(gate_said "$want"), nuc gate $(gate_said "$got")" >&2
      rc=1
    elif [[ "$got" == failed && "$want" != failed || "$got" != failed && "$want" == failed ]]; then
      echo "Parity check: $name without scripts/ — '$label': the runner $(gate_said "$want"), nuc gate $(gate_said "$got")" >&2
      rc=1
    fi
    shown=$((shown + 1))
  done < "$dir/gate.results"
  if ((shown == 0)); then
    echo "Parity check: $name without scripts/ — nuc gate shows no line of the runner's list" >&2
    rc=1
  fi
  ((rc)) || echo "Parity check: $name without scripts/ — nuc gate agrees with the runner on each of its $shown entries."
  return "$rc"
}
