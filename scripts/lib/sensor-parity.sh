# shellcheck shell=bash
# The comparison of the sensors (API-sensors-ported-to-the-list), sourced by
# scripts/check-parity.sh.
#
# Each row of tests/parity/sensors.tsv names a sensor nuc ports, the git state it runs on, and its
# arguments. The state 'tree' is the tree of the corpus, or the variant, as the comparison has it:
# the sensor runs there in every comparison, on each tree whose scripts/ holds the sensor, the
# release that has it, or whose scripts/host/<host>/ does, where a host adapter holds it. On one
# whose README names no release, nuc sense reports as the newest release it knows
# (API-sensors-ported-to-the-list): the bash sensor run there, and the one whose presence
# decides the run, is the newest template tree's, SENSOR_NEWEST_TREE, but for a sensor of
# SENSOR_OWN_SCRIPTS, which is the tree's own. Any other state
# names a function of tests/parity/sensor-scenarios.sh, which builds a fixture repository through
# git; it runs on each template tree of the corpus whose scripts/ holds the sensor, the fixture's
# README carrying the tree's release line, which the bash ignores.
#
# Both sides run in the fixture or tree, with the environment cleared to PATH, HOME, and LC_ALL=C:
# the tree's bash sensor, given the fixture as its root as the release reads it, '--root <dir>'
# before the arguments where the sensor calls enter_root, and the last argument after them before;
# and 'nuc sense <name> --repo <dir>' with the same arguments. The bash gets no host's CLI: GH names
# a command that does not exist, so that a sensor that asks the host through it, as work-measures
# and release-notes do before v0.13.1, exits 2 before it writes anything, where nuc sense does not
# decide the release and exits 2 (API-sensors-ported-to-the-list), and none reaches the
# network. Compared: the standard output, byte for byte, and the exit status. An exit that differs
# is a difference unless a row of tests/parity/sensor-exits.tsv lists it, by the sensor, the
# releases it holds on, the two exits, and the cause. The standard error is not compared: its
# wording is each side's own.
#
# PARITY_SENSOR_TABLE, PARITY_SENSOR_EXITS, and PARITY_SENSOR_SCENARIOS name other files, for
# scripts/test-check-parity.sh. SENSOR_JOBS is the number of scenarios that run at once.
#
# Usage: sensor_tree <nuc> <label> <dir> <out prefix>, sensor_scenarios <nuc> <work dir> <tree>...,
# and sensor_compare <label> <sensor> <release> <bash out> <bash exit> <nuc out> <nuc exit>; each
# returns 1 on any difference. load_sensor_tables returns 2 on a malformed table.

SENSOR_TABLE="${PARITY_SENSOR_TABLE:-$ROOT/tests/parity/sensors.tsv}"
SENSOR_EXITS="${PARITY_SENSOR_EXITS:-$ROOT/tests/parity/sensor-exits.tsv}"
SENSOR_SCENARIOS="${PARITY_SENSOR_SCENARIOS:-$ROOT/tests/parity/sensor-scenarios.sh}"
SENSOR_NEWEST_TREE="${SENSOR_NEWEST_TREE:-}"
# The template trees of the corpus, '<release> <dir>' each, which check-parity.sh sets: a tree of
# a sensor of SENSOR_OWN_SCRIPTS is held to the one of the release nuc compares it at.
SENSOR_TEMPLATE_TREES=("${SENSOR_TEMPLATE_TREES[@]}")

# The rows of the two tables.
st_sensors=() st_states=() st_args=()
se_sensors=() se_releases=() se_bash=() se_nuc=()

# load_sensor_tables — read the sensors and the exits that differ, and source the scenarios.
load_sensor_tables() {
  local row sensor state args extra releases bash_rc nuc_rc cause
  st_sensors=() st_states=() st_args=() se_sensors=() se_releases=() se_bash=() se_nuc=()
  [[ -r "$SENSOR_TABLE" && -r "$SENSOR_EXITS" && -r "$SENSOR_SCENARIOS" ]] \
    || { echo "Parity check: the tables of the sensors are unreadable" >&2; return 2; }
  while IFS= read -r row || [[ -n "$row" ]]; do
    [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r sensor state args extra <<< "$row"
    if ! [[ "$sensor" =~ ^[a-z][a-z0-9-]*$ && "$state" =~ ^[a-z_]+$ && -n "$args" && -z "$extra" ]]; then
      echo "Parity check: $SENSOR_TABLE: a row needs a sensor, a state, and arguments or '-': '$row'" >&2
      return 2
    fi
    st_sensors+=("$sensor") st_states+=("$state") st_args+=("$args")
  done < "$SENSOR_TABLE"
  while IFS= read -r row || [[ -n "$row" ]]; do
    [[ "$row" =~ ^[[:space:]]*(#|$) ]] && continue
    IFS=$'\t' read -r sensor releases bash_rc nuc_rc cause <<< "$row"
    if ! [[ "$sensor" =~ ^[a-z][a-z0-9-]*$ && "$releases" =~ ^(-|v[0-9.]+(,v[0-9.]+)*)$ \
      && "$bash_rc" =~ ^[0-9]+$ && "$nuc_rc" =~ ^[0-9]+$ && -n "$cause" ]]; then
      echo "Parity check: $SENSOR_EXITS: a row needs a sensor, releases or '-', the bash's exit, nuc's, and the cause: '$row'" >&2
      return 2
    fi
    se_sensors+=("$sensor") se_releases+=("$releases") se_bash+=("$bash_rc") se_nuc+=("$nuc_rc")
  done < "$SENSOR_EXITS"
  # shellcheck source=/dev/null # the scenarios are the table's, named by a variable
  source "$SENSOR_SCENARIOS" || return 2
  local i
  for i in "${!st_states[@]}"; do
    [[ "${st_states[i]}" == tree ]] && continue
    declare -F "${st_states[i]}" > /dev/null || {
      echo "Parity check: $SENSOR_TABLE: the state '${st_states[i]}' is no function of $SENSOR_SCENARIOS" >&2
      return 2
    }
  done
}

# exit_listed <sensor> <release> <bash exit> <nuc exit> — whether a row lists the pair of exits.
exit_listed() {
  local i
  for i in "${!se_sensors[@]}"; do
    [[ "${se_sensors[i]}" == "$1" && "${se_bash[i]}" == "$3" && "${se_nuc[i]}" == "$4" ]] || continue
    [[ "${se_releases[i]}" == - || ",${se_releases[i]}," == *",$2,"* ]] && return 0
  done
  return 1
}

# sensor_compare <label> <sensor> <release> <bash out> <bash exit> <nuc out> <nuc exit>
sensor_compare() {
  local label="$1" sensor="$2" release="$3" diffs=()
  if ! cmp -s "$4" "$6"; then
    diffs+=("the standard output differs:")
    while IFS= read -r line; do diffs+=("  $line"); done < <(diff "$4" "$6" | head -n 12)
  fi
  if [[ "$5" != "$7" ]] && ! exit_listed "$sensor" "$release" "$5" "$7"; then
    diffs+=("bash exits $5 and nuc $7, which no row of ${SENSOR_EXITS#"$ROOT/"} lists for $release")
  fi
  if ((${#diffs[@]})); then
    echo "Parity check: $label, sensor $sensor — ${#diffs[@]} difference(s):" >&2
    printf '  - %s\n' "${diffs[@]}" >&2
    return 1
  fi
}

# sensor_script <scripts dir> <sensor> — the tree's script of the sensor: scripts/sensor-<name>.sh,
# or where the tree has none there, the one a host adapter holds, scripts/host/<host>/, as the
# action references sensor lies from v0.13.1 on. Exits 1 where the tree has neither, and 2, naming
# them, where several host adapters hold it, as the harness compares one script of a sensor a tree.
sensor_script() {
  local script="$1/sensor-$2.sh" hosts=()
  if [[ -f "$script" ]]; then
    printf '%s\n' "$script"
    return 0
  fi
  mapfile -t hosts < <(compgen -G "$1/host/*/sensor-$2.sh" | LC_ALL=C sort)
  ((${#hosts[@]})) || return 1
  if ((${#hosts[@]} > 1)); then
    echo "Parity check: ${hosts[*]} — several host adapters hold the sensor $2, of which the harness compares one" >&2
    return 2
  fi
  printf '%s\n' "${hosts[0]}"
}

# sensor_takes_root <script> — whether the bash sensor reads its root from '--root <dir>' before
# its arguments, as enter_root does; else it reads it from its last argument.
sensor_takes_root() { grep -q 'enter_root' "$1"; }

# sensor_pair <nuc> <label> <script> <sensor> <args> <release> <dir> <out prefix> — run both sides
# on the dir and compare them.
sensor_pair() {
  local nuc="$1" label="$2" script="$3" sensor="$4" dir args=() root_args=() brc nrc
  [[ "$5" == - ]] || read -r -a args <<< "$5"
  # Both sides run in the dir, so that a path an argument names from where the sensor runs, as
  # --hand-off's, names the same file.
  dir="$(cd "$7" && pwd)" || return 1
  [[ "$nuc" == */* && "$nuc" != /* ]] && nuc="$PWD/$nuc"
  [[ "$script" == /* ]] || script="$PWD/$script"
  if sensor_takes_root "$script"; then
    root_args=(--root "$dir" "${args[@]}")
  else
    root_args=("${args[@]}" "$dir")
  fi
  (cd "$dir" && exec env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C GH=nuc-parity-no-host bash "$script" \
    "${root_args[@]}") \
    > "$8.sb" 2> /dev/null < /dev/null
  brc=$?
  (cd "$dir" && exec env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "$nuc" sense "$sensor" --repo "$dir" \
    "${args[@]}") > "$8.sn" 2> "$8.sn.err" < /dev/null
  nrc=$?
  sensor_compare "$label" "$sensor" "${6:--}" "$8.sb" "$brc" "$8.sn" "$nrc"
}

# The sensors whose port reads the tree's own scripts by their blobs: rule-load holds the tree's
# binding ADRs sensor to the template's, where its bash runs the one beside it. On a tree that
# names no release, the newest tree's script would run the newest tree's binding ADRs sensor, not
# the tree's, so such a sensor is compared with the tree's own script alone, where it has one. Where
# the binding ADRs sensor of a tree, or a library it sources, is not that of the template tree of
# the release nuc compares the tree at, the latest at or before the tree's and the newest for one
# that names none, nuc cannot report as the template's, and the comparison is that it refuses,
# with exit 2 and the key 'blob'. Without the list of template trees, only a tree that names no
# release or the newest tree's is held so, to the newest tree.
SENSOR_OWN_SCRIPTS=(rule-load)

# own_scripts_of <dir> <template dir> — whether the binding ADRs sensor of the tree and each
# library it sources are the template tree's, byte for byte.
own_scripts_of() {
  local file sensor=scripts/sensor-binding-adrs.sh
  while IFS= read -r file; do
    cmp -s "$1/$file" "$2/$file" || return 1
  done < <(echo "$sensor"; sed -nE 's|^# shellcheck .*source=(lib/[a-z]+\.sh)$|scripts/\1|p' "$1/$sensor")
}

# compared_tree <release> <newest release> <unnamed> — the template tree nuc compares a tree of
# <release> at: the one of the latest release at or before it, the newest for a tree that names
# none; nothing for a release before every template tree. Without the list of template trees, the
# newest tree for a tree that names none or the newest release, and nothing for any other.
compared_tree() {
  local tree best=""
  if ((${#SENSOR_TEMPLATE_TREES[@]} == 0)); then
    { (($3)) || [[ "$1" == "$2" ]]; } && echo "$SENSOR_NEWEST_TREE"
    return 0
  fi
  if (($3)) || [[ ! "$1" =~ ^v[0-9] ]]; then
    echo "$SENSOR_NEWEST_TREE"
    return 0
  fi
  while IFS= read -r tree; do
    [[ "$(printf '%s\n%s\n' "${tree%% *}" "$1" | sort -V | tail -n 1)" == "$1" ]] && best="${tree#* }"
  done < <(printf '%s\n' "${SENSOR_TEMPLATE_TREES[@]}" | sort -V -k1,1)
  [[ -z "$best" ]] || echo "$best"
}

# sensor_refused <nuc> <label> <sensor> <dir> <out prefix> — whether nuc refuses the tree's scripts.
sensor_refused() {
  local nuc="$1" rc
  [[ "$nuc" == */* && "$nuc" != /* ]] && nuc="$PWD/$nuc"
  (cd "$4" && exec env -i "${GIT_ENV[@]}" PATH="$PATH" HOME="$HOME" LC_ALL=C "$nuc" sense "$3" --repo "$PWD") \
    > "$5.sn" 2> "$5.sn.err" < /dev/null
  rc=$?
  ((rc == 2)) && [[ ! -s "$5.sn" ]] && grep -qF "[sense/$3:blob]" "$5.sn.err" && return 0
  echo "Parity check: $2, sensor $3 — its scripts are not the newest tree's, and nuc exits $rc without the refusal [sense/$3:blob]" >&2
  return 1
}

# sensor_tree <nuc> <label> <dir> <out prefix> — the rows of state 'tree' on the tree or variant.
sensor_tree() {
  local nuc="$1" label="$2" dir="$3" out="$4" i script scripts release newest own mine unnamed=0
  local compared
  local rc=0
  release="$(release_of "$dir/README.md")" scripts="$dir/scripts" newest=
  [[ -n "$SENSOR_NEWEST_TREE" ]] && newest="$(release_of "$SENSOR_NEWEST_TREE/README.md")"
  if [[ -z "$release" && -n "$SENSOR_NEWEST_TREE" ]]; then
    scripts="$SENSOR_NEWEST_TREE/scripts" unnamed=1
    release="$(release_of "$SENSOR_NEWEST_TREE/README.md")"
  fi
  for i in "${!st_sensors[@]}"; do
    [[ "${st_states[i]}" == tree ]] || continue
    own="$scripts" mine=0
    [[ " ${SENSOR_OWN_SCRIPTS[*]} " == *" ${st_sensors[i]} "* ]] && own="$dir/scripts" mine=1
    # A tree without the sensor has no row of it; one with several fails.
    script="$(sensor_script "$own" "${st_sensors[i]}")" || { (($? == 1)) || rc=1; continue; }
    compared=""
    ((mine)) && [[ -n "$SENSOR_NEWEST_TREE" ]] \
      && compared="$(compared_tree "$release" "$newest" "$unnamed")"
    if [[ -n "$compared" ]] && ! own_scripts_of "$dir" "$compared"; then
      sensor_refused "$nuc" "$label" "${st_sensors[i]}" "$dir" "$out.sensor-$i" || rc=1
      continue
    fi
    sensor_pair "$nuc" "$label" "$script" "${st_sensors[i]}" "${st_args[i]}" "$release" "$dir" \
      "$out.sensor-$i" || rc=1
  done
  return "$rc"
}

# sp_git <dir> <args...> — git in a fixture, with an identity and without hooks.
sp_git() {
  local dir="$1"
  shift
  git -C "${dir:?}" -c user.name=t -c user.email=t@example.invalid -c core.hooksPath=/dev/null "$@"
}

# sp_repo <dir> <release> — a fixture repository on main whose README carries the release line and
# whose nuc.toml turns on no rule, nothing committed yet.
sp_repo() {
  mkdir -p "$1"
  git -C "$1" init -q -b main
  printf '# Fixture\n\n- **Template release:** %s\n' "${2:-unreleased}" > "$1/README.md"
  printf 'minimum = "0.0.0"\nrules = []\n' > "$1/nuc.toml"
  printf 'nuc.toml\n' >> "$1/.git/info/exclude"
}

# sensor_scenario <nuc> <release> <row> <script> <fixture> — one row of another state on one tree:
# its fixture built, then both sides compared; exit 3 where the fixture could not be built.
sensor_scenario() {
  local nuc="$1" release="$2" i="$3" script="$4" fixture="$5" rc=0
  rm -rf "$fixture"
  if ! { sp_repo "$fixture" "$release" && "${st_states[i]}" "$fixture"; } > /dev/null 2>&1; then
    echo "Parity check: ${release:-unreleased}, sensor ${st_sensors[i]} — the state ${st_states[i]} could not be built" >&2
    rm -rf "$fixture"
    return 3
  fi
  sensor_pair "$nuc" "${release:-unreleased}, state ${st_states[i]}" "$script" "${st_sensors[i]}" \
    "${st_args[i]}" "$release" "$fixture" "$fixture" || rc=1
  rm -rf "$fixture" "$fixture".sb "$fixture".sn "$fixture".sn.err
  return "$rc"
}

# sensor_scenarios <nuc> <work dir> <tree>... — the rows of the other states, on each template
# tree that has the sensor. Up to SENSOR_JOBS run at once, one by default, each into files of its
# own; their outputs follow in the order of the trees and the rows, whatever order they end in.
sensor_scenarios() {
  local nuc="$1" work="$2" tree i script release k=0 j rc=0 n=0 code start="$SECONDS"
  local dir="$work/sensor-scenarios" max="${SENSOR_JOBS:-1}"
  # A number of jobs that is none runs them one at a time.
  [[ "$max" =~ ^[1-9][0-9]*$ ]] || max=1
  shift 2
  mkdir -p "$dir"
  for tree in "$@"; do
    release="$(release_of "$tree/README.md")"
    for i in "${!st_sensors[@]}"; do
      [[ "${st_states[i]}" == tree ]] && continue
      script="$(sensor_script "$tree/scripts" "${st_sensors[i]}")" || { (($? == 1)) || rc=1; continue; }
      k=$((k + 1))
      while (($(jobs -rp | wc -l) >= max)); do wait -n; done
      { sensor_scenario "$nuc" "$release" "$i" "$script" "$dir/$k"; echo "$?" > "$dir/$k.rc"; } \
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
  ((rc)) || echo "Parity check: the sensor scenarios — $n run(s), the same from bash and nuc ($((SECONDS - start)) s)."
  return "$rc"
}
