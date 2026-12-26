# shellcheck shell=bash
# The comparison of nuc gate on the variant without scripts/ of the last runner with the runner,
# scripts/check-all.sh, on its tree (TEST-parity-runs-as-declared-check), sourced by
# scripts/check-parity.sh.
#
# Both sides run in a repository of their own of one commit on main, at a fixed date with a fixed
# identity, with the harness's nuc.toml, tree_config's, the README naming the release, and
# --changed, with the environment cleared to PATH, HOME, LC_ALL=C, and that of a pull request into
# main marked ready (CI_ENV), one check at a time, and a lock of their own: 'bash
# scripts/check-all.sh' with CHECK_ALL_JOBS=1 and CHECK_ALL_LOCK in the entry's tree, and 'nuc gate'
# with NUC_GATE_JOBS=1 and NUC_GATE_LOCK in the variant, with git alone on its PATH, so that no
# bash runs there.
#
# The runner's list is its run lines, and in place of its host loop, its four lines exactly the
# template's, a check for each script the loop runs, labelled '<host>: <name>.sh' as the loop
# labels it (gate_labels). The scripts are those host_scripts of the tree's scripts/lib/host.sh
# lists, the template's bash; a loop whose library cannot list them is a difference, and a loop of
# any other lines labels no check.
#
# Compared (gate_without_scripts): whether each entry nuc gate shows failed, by the label of the
# runner's line, read from the summary each side prints, the standard output and error as one: a
# label in the list after the last 'FAILED:' line failed; one whose 'ok:' or 'sensor:' line shows
# its seconds passed; one whose line shows none was skipped, or skipped in changed mode in the
# runner's words. Wording, order, and timings are not compared.
#
# Usage: gate_without_scripts <nuc> <work dir> <name> <tree> <release>, which returns 1 on any
# difference.

# The date and identity of every commit of a repository of the comparison, so that a sensor that
# reads history reads the same on both sides, whatever the second each runs at.
GATE_DATE="2026-01-01T00:00:00Z"

# gate_unchanged — the words of the skip of changed mode of the last runner: its note without
# --ci does not add that CI runs it.
gate_unchanged() {
  printf '%s\n' "skipped — neither it nor its inputs changed against main"
}

# gate_results <labels> <output> — the result of each label of the file,
# '<label><TAB><script>' a line as gate_labels writes them, one per line, in the summary of a run:
# '<label><TAB><result>', the result passed, failed, skipped, a skip's text after 'skipped — ' for
# one other than changed mode's, 'twice', or 'none'; then '?<TAB><line>' for each 'ok:' or
# 'sensor:' line and each FAILED entry that names no label of the file. The output is read byte for
# byte, as both sides write it under LC_ALL=C.
gate_results() {
  LC_ALL=C awk -v unchanged="$(gate_unchanged)" '
    FNR == NR { split($0, field, "\t"); label[++n] = field[1]; next }
    { line[++m] = $0; if ($0 == "FAILED:") at = m }
    END {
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
            r = (r == unchanged || index(r, "skipped — ") != 1) ? "skipped" : substr(r, length("skipped — ") + 1)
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
    twice) echo "showed it twice" ;;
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
