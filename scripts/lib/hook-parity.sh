# shellcheck shell=bash
# The scenario harness of the hooks (TEST-hook-scenarios-on-bash-hooks), sourced by
# scripts/check-parity.sh.
#
# Each scenario of tests/parity/hook-scenarios.sh builds a fixture repository through git and runs
# one git command in it, once with the bash hook of each template tree given and once with the
# reference shim under shims/ and nuc on the PATH. The fixture's README carries the release line
# of the tree, which the bash ignores; the nuc side runs twice, without nuc.toml and with one that
# turns on every hook/ rule the table maps to. A scenario marked bare runs without README and
# without nuc.toml, against the newest tree alone.
#
# Compared per scenario and tree: the exit status of the git command; the hook's lines, those that
# start with the hook's name and a colon, each mapped by tests/parity/hooks.tsv to a hook/ rule ID
# and the ref it guards, or to a notice/ ID and the fields it carries, and the findings nuc writes
# in the line form of API-command-line-and-check-keys, as sets; the text of the stand-in checks,
# from where it starts to the end of its line, verbatim, whether it stands alone, as the bash hook
# prints a check it runs itself, or in a line of the runner or of nuc gate, which run the stand-ins
# of a list; and the record of green trees the run leaves in the git directory, as a set of its
# lines; and the ADR index the run leaves, byte for byte, for the merge driver, which runs through
# the configuration 'merge.adr-index.driver' rather than the hooks path. Git's own lines are not
# compared. A hook's line no row maps, and a rule of nuc the table maps no line to, is a difference.
#
# Each scenario's bash side must end as every case it names expects, pass or refuse, so that a
# setup that no longer reaches its state fails rather than agrees on nothing.
#
# Coverage: the 'expect' names of each tree's scripts/test-git-hooks.sh must each be named by a
# scenario or listed in tests/parity/hook-cases.tsv with a reason; an uncovered name, a listed
# name no tree has, a scenario that names a case no tree has, and no tree at all fail.
#
# The hooks nuc ports reach HOOKS_PORTED: a tree of a later release is left out, named on standard
# output, until the port of its hooks lifts the bound. Its checks are compared as any tree's. A
# tree whose README names no release is compared, and fails where its hooks are not ported.
#
# A tree whose blob list .githooks/nuc.blobs pins a hook, as pinned_files of scripts/lib/pin.sh
# reads it, from template release v0.12.0 on, carries nuc's own shims, which hand the decision to
# nuc: it has no bash hook to compare nuc with, and its self-test tests nuc. It is left out of the
# scenarios and of the coverage, named on standard output, whatever release it names; its checks
# are compared as any tree's. Leaving out every tree given fails, as no hook is compared.
#
# PARITY_HOOK_SCENARIOS, PARITY_HOOK_TABLE, PARITY_HOOK_CASES, and PARITY_HOOKS_PORTED name other
# files and another bound, for scripts/test-check-parity.sh.
#
# Usage: hook_parity <nuc> <work dir> <tree>... — returns 1 on any difference, 2 on a malformed
# table, case list, or scenario file.

HOOK_SCENARIOS="${PARITY_HOOK_SCENARIOS:-$ROOT/tests/parity/hook-scenarios.sh}"
HOOK_TABLE="${PARITY_HOOK_TABLE:-$ROOT/tests/parity/hooks.tsv}"
HOOK_CASES="${PARITY_HOOK_CASES:-$ROOT/tests/parity/hook-cases.tsv}"
SHIMS="$ROOT/shims"
HOOKS_PORTED="${PARITY_HOOKS_PORTED:-v0.11.1}"

# The scenarios, filled by hook_scenario as the scenario file is sourced.
hs_names=() hs_hooks=() hs_cases=() hs_setups=() hs_args=() hs_bare=()

# hook_scenario [--bare] <name> <hook> <cases, separated by '|', or ''> <setup function>
# <git args...> — register a scenario, which may name no case where it shows what the self-test
# asserts outside its 'expect' lines; the setup function gets the fixture's path, and its git
# commands run without hooks.
hook_scenario() {
  local bare=0
  [[ "$1" == --bare ]] && { bare=1; shift; }
  (($# >= 5)) || { echo "Parity check: $HOOK_SCENARIOS: a scenario needs a name, a hook, cases, a setup, and a git command: '$*'" >&2; return 2; }
  hs_names+=("$1") hs_hooks+=("$2") hs_cases+=("$3") hs_setups+=("$4") hs_bare+=("$bare")
  shift 4
  hs_args+=("$(printf '%q ' "$@")")
}

# hp_git <dir> <git args...> — git in the fixture with an identity and without hooks.
hp_git() {
  local dir="$1"; shift
  git -C "${dir:?}" -c user.name=t -c user.email=t@example.invalid -c core.hooksPath=/dev/null "$@"
}

# hp_runner <dir> — give the fixture the runner of the tree the scenario runs on, hp_tree, its
# scripts/check-all.sh and the libraries under scripts/lib/, with its run lines replaced by those
# of the stand-in checks the fixture has: scripts/checks.sh after a self-test of its own, and
# scripts/check-docs.sh under the label every template tree gives the documentation check, which
# the shims run by. The self-test names an input the branch never changes, and both are excluded,
# so that changed mode skips it on both sides and a run without --changed shows its line. The bash
# hook runs this runner itself, and the shim through nuc gate.
hp_runner() {
  local dir="$1" exclude
  mkdir -p "$dir/scripts/lib"
  cp "$hp_tree"/scripts/lib/*.sh "$dir/scripts/lib/"
  printf '#!/usr/bin/env bash\n# Inputs: scripts/checks-input\necho "check output for the test: the self-test ran"\n' \
    > "$dir/scripts/test-checks.sh"
  : > "$dir/scripts/checks-input"
  exclude="$(git -C "$dir" rev-parse --path-format=absolute --git-common-dir)/info/exclude"
  mkdir -p "${exclude%/*}"
  grep -qxF /scripts/test-checks.sh "$exclude" 2> /dev/null \
    || printf '/scripts/test-checks.sh\n/scripts/checks-input\n' >> "$exclude"
  HP_LINES="$([[ -f "$dir/scripts/checks.sh" ]] \
    && printf 'run "Checks self-test" scripts/test-checks.sh\nrun "Checks" scripts/checks.sh\n'
    [[ -f "$dir/scripts/check-docs.sh" ]] \
    && printf 'run "Documentation consistency" scripts/check-docs.sh\n')" \
    awk '/^run "/ { if (!done) print ENVIRON["HP_LINES"]; done = 1; next } { print }' \
    "$hp_tree/scripts/check-all.sh" > "$dir/scripts/check-all.sh"
}

# hp_checks <dir> <exit code> — give the fixture a stand-in check, scripts/checks.sh on its
# runner's list, that exits as told.
hp_checks() {
  mkdir -p "$1/scripts"
  printf '#!/usr/bin/env bash\necho "check output for the test"\nexit %s\n' "$2" > "$1/scripts/checks.sh"
  hp_runner "$1"
}

# hp_docs <dir> <exit code> — give the fixture a scripts/check-docs.sh on its runner's list that
# prints two lines and exits as told: the bash hook shows both where it runs the check itself, so a
# shim that showed only the last line of a pass would differ.
hp_docs() {
  mkdir -p "$1/scripts"
  printf '#!/usr/bin/env bash\necho "docs output for the test: first"\necho "docs output for the test"\nexit %s\n' \
    "$2" > "$1/scripts/check-docs.sh"
  hp_runner "$1"
}

# hp_repo <dir> — a fixture with one commit on main, the Dev Container's merge settings, and a
# bare remote 'origin' beside it, as the template's hook self-test builds its own.
hp_repo() {
  mkdir -p "$1"
  git -C "${1:?}" init -q -b main
  hp_git "$1" commit -q --allow-empty -m init
  hp_git "$1" config merge.ff false
  hp_git "$1" config pull.ff only
  git init -q --bare "$1.git"
  hp_git "$1" remote add origin "$1.git"
}

# hp_lines <hook> <output> — the compared lines of one run, one key per line, sorted: 'rule' with
# the rule ID and the ref, or 'out' with a stand-in's text, from where it starts to the end of its
# line; and 'unknown' with a line that is the hook's but no row maps, or a rule of nuc the table
# does not know.
hp_lines() {
  local hook="$1" line i matched field g marker
  while IFS= read -r line; do
    marker=""
    [[ "$line" == *"check output for the test"* ]] && marker="check output for the test"
    [[ "$line" == *"docs output for the test"* ]] && marker="docs output for the test"
    if [[ -n "$marker" ]]; then
      printf 'out\t%s\n' "$marker${line#*"$marker"}"
    elif [[ "$line" == "$hook: "* ]]; then
      matched=""
      for i in "${!hp_patterns[@]}"; do
        if [[ "$line" =~ ${hp_patterns[i]} ]]; then
          field="${hp_fields[i]}"
          # A field names the groups of its pattern as \1 to \9.
          for g in 1 2 3 4 5 6 7 8 9; do field="${field//\\$g/${BASH_REMATCH[g]:-}}"; done
          matched="${hp_ids[i]}"$'\t'"$field"
          break
        fi
      done
      if [[ -n "$matched" ]]; then printf 'rule\t%s\n' "$matched"; else printf 'unknown\t%s\n' "$line"; fi
    elif [[ "$line" =~ ^([^\ :]+):\ (hook/[a-z0-9-]+):\ (.*)$ ]]; then
      local location="${BASH_REMATCH[1]}" rule="${BASH_REMATCH[2]}" message="${BASH_REMATCH[3]}"
      # The key the line ends in, '[<rule>:<reason>]', is no part of the bash's wording; a
      # finding without it is a difference (API-command-line-and-check-keys).
      if [[ "$message" =~ \ \["$rule":[a-z]+\]$ ]]; then
        message="${message% \["$rule":*\]}"
      else
        printf 'unknown\tnuc refuses with %s without its key\n' "$rule"
      fi
      if _contains "$rule" "${hp_ids[@]}"; then
        # A finding worded as the bash words its refusal maps by the same row, so that the fields
        # it carries beyond the ref, as which hint it gives, are compared; else by its ref.
        matched=""
        for i in "${!hp_patterns[@]}"; do
          if [[ "${hp_ids[i]}" == "$rule" && "$hook: refused — $message" =~ ${hp_patterns[i]} ]]; then
            field="${hp_fields[i]}"
            for g in 1 2 3 4 5 6 7 8 9; do field="${field//\\$g/${BASH_REMATCH[g]:-}}"; done
            matched="$field"
            break
          fi
        done
        if [[ -n "$matched" && "$matched" != "$location" && "$matched" != "$location "* ]]; then
          printf 'unknown\tnuc places %s at %s, where the table places it at %s\n' "$rule" "$location" "$matched"
        fi
        printf 'rule\t%s\t%s\n' "$rule" "${matched:-$location}"
      else
        printf 'unknown\tnuc reports %s, which the table maps no line to\n' "${BASH_REMATCH[2]}"
      fi
    fi
  done < "$2"
  # The record of green trees the run left, each line a key.
  [[ -f "$2.record" ]] && sed 's/^/record\t/' "$2.record"
}

# hp_run <scenario> <hooks dir> <release or ''> <nuc.toml or ''> <path> — build the scenario's
# fixture at the path, run its git command with the hooks, and leave the output in <path>.out and
# the exit status in <path>.rc.
hp_run() {
  local s="$1" hooks="$2" release="$3" config="$4" dir="$5" rc
  hp_repo "$dir"
  "${hs_setups[s]}" "$dir" > /dev/null 2>&1
  [[ -n "$release" ]] && printf '# Fixture\n\n- **Template release:** %s\n' "$release" > "$dir/README.md"
  [[ -n "$config" ]] && printf '%s\n' "$config" > "$dir/nuc.toml"
  # Neither file is the fixture's own: a working tree they made unclean would hide a green tree.
  printf '/README.md\n/nuc.toml\n' >> "$dir/.git/info/exclude"
  git -C "$dir" config core.hooksPath "$hooks"
  # The merge driver of the ADR index is no hook: git runs the command its configuration names.
  [[ "${hs_hooks[s]}" == merge-adr-index ]] \
    && git -C "$dir" config merge.adr-index.driver "$hooks/merge-adr-index %O %A %B %S %X %Y"
  local -a args
  eval "args=(${hs_args[s]})"
  (cd "$dir" && env -i "${GIT_ENV[@]}" PATH="$hp_bin:$PATH" HOME="$HOME" LC_ALL=C \
    git -c user.name=t -c user.email=t@example.invalid "${args[@]}") > "$dir.out" 2>&1
  rc=$?
  echo "$rc" > "$dir.rc"
  [[ -f "$dir/.git/checks-green-trees" ]] && cp "$dir/.git/checks-green-trees" "$dir.out.record"
  [[ -f "$dir/docs/adr/README.md" ]] && cp "$dir/docs/adr/README.md" "$dir.merged"
  return 0
}

# hp_reached <scenario> <bash path> <label> <tree> — whether the bash side ends as each case the
# scenario names expects, pass or refuse, among the cases the tree's own self-test names: a setup
# that no longer reaches its state would agree on nothing. A case of another release is not held
# here, where the hook it shows may decide otherwise, and both sides are compared all the same.
hp_reached() {
  local s="$1" rc c ok=0
  rc="$(cat "$2.rc")"
  IFS='|' read -ra named <<< "${hs_cases[s]}"
  for c in "${named[@]}"; do
    grep -qxF -- "$c" <<< "${hp_tree_cases[$4]:-}" || continue
    case "${hp_kinds[$c]:-}" in
      pass) ((rc == 0)) && continue ;;
      refuse) ((rc != 0)) && continue ;;
      *) continue ;;
    esac
    echo "Parity check: $3 — the bash side exits $rc, where the self-test case '$c' expects ${hp_kinds[$c]}; the scenario does not reach its case" >&2
    ok=1
  done
  return "$ok"
}

# hp_compare <label> <hook> <bash path> <nuc path> — print the differences of one pair and return
# 1 when there are any.
hp_compare() {
  local label="$1" hook="$2" b="$3" n="$4" line
  local -a diffs=()
  local b_rc n_rc
  b_rc="$(cat "$b.rc")" n_rc="$(cat "$n.rc")"
  ((b_rc == n_rc)) || diffs+=("bash exits $b_rc, nuc exits $n_rc")
  # The ADR index as the merge left it, byte for byte.
  if [[ -f "$b.merged" || -f "$n.merged" ]] && ! cmp -s "$b.merged" "$n.merged"; then
    diffs+=("the ADR index differs after the merge: $(diff "$b.merged" "$n.merged" 2>&1 | head -5 | tr '\n' ' ')")
  fi
  hp_lines "$hook" "$b.out" | sort -u > "$b.keys"
  hp_lines "$hook" "$n.out" | sort -u > "$n.keys"
  while IFS=$'\t' read -r kind rest; do
    [[ "$kind" == unknown ]] && diffs+=("bash: a line of the hook the table does not know: $rest")
  done < "$b.keys"
  while IFS=$'\t' read -r kind rest; do
    [[ "$kind" == unknown ]] && diffs+=("nuc: a line of the hook the table does not know: $rest")
  done < "$n.keys"
  while IFS= read -r line; do
    [[ -n "$line" && "$line" != unknown* ]] && diffs+=("only bash: ${line//$'\t'/ }")
  done <<< "$(comm -23 "$b.keys" "$n.keys")"
  while IFS= read -r line; do
    [[ -n "$line" && "$line" != unknown* ]] && diffs+=("only nuc: ${line//$'\t'/ }")
  done <<< "$(comm -13 "$b.keys" "$n.keys")"
  if ((${#diffs[@]})); then
    echo "Parity check: $label — ${#diffs[@]} difference(s):" >&2
    printf '  - %s\n' "${diffs[@]}" >&2
    return 1
  fi
}

# hook_parity <nuc> <work dir> <tree>...
hook_parity() {
  local nuc="$1" hw="$2/hooks" start="$SECONDS"; shift 2
  local -a trees=()
  local given release
  local failed=0 pattern id field extra name reason
  for given in "$@"; do
    release="$(release_of "$given/README.md")"
    if [[ -n "$(pinned_files "$given")" ]]; then
      echo "Parity check: the hook scenarios — the tree at ${release:-$given} pins its hooks in .githooks/nuc.blobs, the shims of nuc; it has no bash hook to compare, so its hooks are not compared"
      continue
    fi
    if [[ -n "$release" && "$(printf '%s\n%s\n' "$HOOKS_PORTED" "$release" | sort -V | tail -1)" != "$HOOKS_PORTED" ]]; then
      echo "Parity check: the hook scenarios — the tree at $release is later than $HOOKS_PORTED, whose hooks nuc ports; its hooks are not compared"
      continue
    fi
    trees+=("$given")
  done
  if (($# && ${#trees[@]} == 0)); then
    echo "Parity check: the hook scenarios — every tree of the template is later than $HOOKS_PORTED, whose hooks nuc ports, or pins nuc's shims as its hooks, so no hook is compared" >&2
    return 1
  fi

  hp_patterns=() hp_ids=() hp_fields=()
  while IFS=$'\t' read -r pattern id field extra || [[ -n "$pattern" ]]; do
    [[ -z "$pattern" || "$pattern" == \#* ]] && continue
    if ! [[ "$id" =~ ^(hook|notice)/[a-z0-9-]+$ && -n "$field" && -z "${extra:-}" ]]; then
      echo "Parity check: $HOOK_TABLE: the row '$pattern' is not 'pattern<TAB>hook/<rule>|notice/<name><TAB>fields|-'" >&2
      return 2
    fi
    hp_patterns+=("$pattern") hp_ids+=("$id") hp_fields+=("$field")
  done < "$HOOK_TABLE" || { echo "Parity check: $HOOK_TABLE: unreadable" >&2; return 2; }

  local -a listed=() listed_reasons=()
  while IFS=$'\t' read -r name reason extra || [[ -n "$name" ]]; do
    [[ -z "$name" || "$name" == \#* ]] && continue
    if [[ -z "${reason:-}" || -n "${extra:-}" ]]; then
      echo "Parity check: $HOOK_CASES: the row '$name' is not 'case<TAB>reason'" >&2
      return 2
    fi
    listed+=("$name") listed_reasons+=("$reason")
  done < "$HOOK_CASES" || { echo "Parity check: $HOOK_CASES: unreadable" >&2; return 2; }

  hs_names=() hs_hooks=() hs_cases=() hs_setups=() hs_args=() hs_bare=()
  # shellcheck source=/dev/null # the scenario file is data of the harness
  source "$HOOK_SCENARIOS" || { echo "Parity check: $HOOK_SCENARIOS: malformed" >&2; return 2; }
  ((${#hs_names[@]})) || { echo "Parity check: $HOOK_SCENARIOS: no scenario" >&2; return 2; }

  if ((${#trees[@]} == 0)); then
    echo "Parity check: the hook scenarios — the corpus pins no tree of the template, so no hook is compared" >&2
    return 1
  fi

  # The 'expect' names of each tree's self-test, and the newest tree.
  local tree release newest="" newest_release="" t_names kind
  local -a all_names=()
  # What each case expects, pass or refuse, by its name.
  declare -gA hp_kinds=() hp_tree_cases=()
  for tree in "${trees[@]}"; do
    release="$(release_of "$tree/README.md")"
    if [[ ! -f "$tree/scripts/test-git-hooks.sh" ]]; then
      echo "Parity check: the hook scenarios — the tree at ${release:-$tree} has no scripts/test-git-hooks.sh" >&2
      failed=1
      continue
    fi
    t_names="$(grep -oE '^expect (pass|refuse) "[^"]*"' "$tree/scripts/test-git-hooks.sh" \
      | sed -E 's/^expect (pass|refuse) "(.*)"$/\1\t\2/')"
    while IFS=$'\t' read -r kind name; do
      [[ -n "$name" ]] || continue
      all_names+=("$name")
      hp_kinds["$name"]="$kind"
      hp_tree_cases["$tree"]+="$name"$'\n'
    done <<< "$t_names"
    if [[ -z "$newest" || "$(printf '%s\n%s\n' "$newest_release" "$release" | sort -V | tail -1)" == "$release" ]]; then
      newest="$tree" newest_release="$release"
    fi
  done
  mapfile -t all_names < <(printf '%s\n' "${all_names[@]}" | sed '/^$/d' | sort -u)

  local -a covered=()
  local s c
  for s in "${!hs_names[@]}"; do
    IFS='|' read -ra named <<< "${hs_cases[s]}"
    for c in "${named[@]}"; do
      if ! _contains "$c" "${all_names[@]}"; then
        echo "Parity check: hook scenario ${hs_names[s]} — it names the case '$c', which no tree's self-test has" >&2
        failed=1
      fi
      covered+=("$c")
    done
  done
  for c in "${all_names[@]}"; do
    _contains "$c" "${covered[@]}" "${listed[@]}" && continue
    echo "Parity check: the hook scenarios — the self-test case '$c' is covered by no scenario and not listed in ${HOOK_CASES#"$ROOT/"}" >&2
    failed=1
  done
  for c in "${listed[@]}"; do
    _contains "$c" "${all_names[@]}" && continue
    echo "Parity check: the hook scenarios — ${HOOK_CASES#"$ROOT/"} lists the case '$c', which no tree's self-test has" >&2
    failed=1
  done

  # nuc on the PATH of the nuc side, and the nuc.toml that turns on every hook/ rule.
  hp_bin="$hw/bin"
  mkdir -p "$hp_bin"
  ln -sf "$(realpath "$nuc")" "$hp_bin/nuc"
  local ids config
  ids="$(printf '%s\n' "${hp_ids[@]}" | grep '^hook/' | sort -u | sed 's/.*/"&"/' | paste -sd, -)"
  config="minimum = \"0.0.0\"
rules = [$ids]"

  local n=0 hook label b side
  for s in "${!hs_names[@]}"; do
    hook="${hs_hooks[s]}"
    if [[ ! -f "$SHIMS/$hook" ]]; then
      echo "Parity check: hook scenario ${hs_names[s]} — there is no shim shims/$hook" >&2
      failed=1
      continue
    fi
    mkdir -p "$hw/shim-$hook"
    cp "$SHIMS/$hook" "$hw/shim-$hook/$hook"
    for tree in "${trees[@]}"; do
      release="$(release_of "$tree/README.md")"
      ((hs_bare[s])) && [[ "$tree" != "$newest" ]] && continue
      # The tree whose runner the stand-in checks run in (hp_runner).
      hp_tree="$tree"
      if [[ ! -f "$tree/.githooks/$hook" ]]; then
        echo "Parity check: the hook scenarios — the tree at $release has no .githooks/$hook" >&2
        failed=1
        continue
      fi
      mkdir -p "$hw/bash-$release-$hook"
      cp "$tree/.githooks/$hook" "$hw/bash-$release-$hook/$hook"
      n=$((n + 1))
      b="$hw/$n.bash"
      if ((hs_bare[s])); then
        hp_run "$s" "$hw/bash-$release-$hook" "" "" "$b"
        hp_reached "$s" "$b" "hook scenario ${hs_names[s]} at $release, bare" "$tree" || failed=1
        hp_run "$s" "$hw/shim-$hook" "" "" "$hw/$n.nuc"
        hp_compare "hook scenario ${hs_names[s]} at $release, bare" "$hook" "$b" "$hw/$n.nuc" || failed=1
        continue
      fi
      hp_run "$s" "$hw/bash-$release-$hook" "$release" "" "$b"
      hp_reached "$s" "$b" "hook scenario ${hs_names[s]} at $release" "$tree" || failed=1
      for side in plain configured; do
        if [[ "$side" == plain ]]; then
          hp_run "$s" "$hw/shim-$hook" "$release" "" "$hw/$n.$side"
        else
          hp_run "$s" "$hw/shim-$hook" "$release" "$config" "$hw/$n.$side"
        fi
        label="hook scenario ${hs_names[s]} at $release"
        [[ "$side" == configured ]] && label+=", with nuc.toml"
        hp_compare "$label" "$hook" "$b" "$hw/$n.$side" || failed=1
      done
    done
  done
  ((failed)) && return 1
  echo "Parity check: the hook scenarios — ${#hs_names[@]} scenario(s) on ${#trees[@]} tree(s), the same from bash and nuc; ${#listed[@]} self-test case(s) listed as no scenario ($((SECONDS - start)) s)."
}
