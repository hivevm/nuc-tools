#!/usr/bin/env bash
#
# Gates check for this repository (SEC-gates-never-run-their-build).
#
# This repository builds the tool that derived projects run as their gates; its own gates never
# run the 'nuc' built from the change they judge. The hooks and CI run 'nuc gate' of a released
# 'nuc', which CI installs from the checksums committed under release/gate/. This check reads the
# gates and what they run — every hook under .githooks/, the workflows whose jobs gate a merge,
# checks.yml and parity-and-platforms.yml under .github/workflows/, every script under scripts/
# and .github/scripts/, the 'run' of each table [[check]] of nuc.toml, and release/install-nuc.sh
# — and fails on each line that would run a build of the working tree (clause 5) or 'nuc' outside
# the places of clause 2:
#
#   1. 'cargo run', or its alias 'cargo r', which builds and runs the working tree.
#   2. 'cargo install' with '--path', which installs it.
#   3. A path under 'target/', or a 'debug/nuc' or 'release/nuc' under another target directory,
#      where cargo puts what it builds.
#   4. 'nuc' run as a command: at the start of a line or a 'run:' value; after ';', '&', '|', '(',
#      '$(', or a backquote; or after 'env' with its options and assignments, 'exec', 'command',
#      'time', 'xargs', or a '-c', as a table runs a shell without quotes. Three places run it and
#      are not read for it: the hooks .githooks/nuc.blobs pins, which are the template's shims
#      (pinned_files below); a step of a workflow whose 'run:' is 'nuc gate'; and 'nuc sense
#      <name>', by the bare name, the port of a sensor the template no longer ships as a script, in
#      a script or a table. Nor is a 'run:' right after a single quote, the step a message names,
#      read as a 'run:' value.
#
# It also fails where CI would run the gate on a 'nuc' it did not install (clause 3):
#
#   5. A job of these workflows with a step 'run: nuc gate' and no step before it that runs
#      'release/install-nuc.sh release/gate/SHA256SUMS release/gate/VERSION'. A job that runs a
#      hook's self-test is no longer read: those left with the template's scripts at v0.15.0.
#   6. A nuc.toml whose minimum is newer than release/gate/VERSION, or a nuc.toml without that file.
#
# And where the Dev Container would install a 'nuc' its shims refuse (clause 4;
# NUC-hooks-and-index-run-nuc §5). The keys of these findings end their messages, and their cases
# stand in .github/scripts/fixtures/check-gates.txt:
#
#   7. A .devcontainer/devcontainer.json that names the Feature ghcr.io/hivevm/features/nuc, on any
#      tag or by a digest '@sha256:...', while .devcontainer/devcontainer-lock.json has no entry for
#      that id (gates/feature:unlocked), locks it at a "version" of no plain form X.Y.Z, such as a
#      tag of one or two parts, a pre-release, or none, which it cannot compare
#      (gates/feature:form), or locks it older than the minimum of nuc.toml (gates/feature:older).
#      A digest is held as a tag is: its entry must carry a plain version no older than the
#      minimum, since the digest alone names no version. Each id the definition names is held.
#      The lock's "version" is the Feature's, which is the version of the nuc it installs
#      (OPS-release-tag-on-pinned-commit), so the two compare. A definition without the Feature, or
#      a tree without nuc.toml, compares nothing; a lock no older than the minimum is named when
#      the check passes (gates/feature:met).
#
#   The lock is read as one line, so an entry written on one line reads the same. The definition
#   is read line by line, its lines that are '//' comments dropped, and two limits are known: a
#   Feature id inside a block comment '/* ... */', and a key of that id outside 'features', are
#   read as the Feature. Both fail closed, never open.
#
# Two scripts are not read: this check and its self-test, which write the patterns above into
# fixtures and run none of them. No other script is skipped by its name; the tables of nuc.toml
# that lint, build, and test run cargo itself and are read as every table is. A command quoted
# after a shell's '-c' in a script is not seen, and a '-c' of another tool before a word 'nuc', as
# 'grep -c nuc', is reported; both are review. Full-line comments are dropped, so a gate may
# explain itself; a trailing comment is read as content. The files are read line by line, so a
# command assembled from variables is not seen; that is review.
#
# Pure bash + coreutils/grep. Usage:
#     .github/scripts/check-gates.sh [--root <dir>]
# The root defaults to this repository; .github/scripts/test-check-gates.sh passes fixtures.
# Exit code 0 when the check passes, 1 otherwise, 2 when the root does not exist or on an argument
# it does not read.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/bash.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/bash.sh"

# shellcheck source-path=SCRIPTDIR source=../../scripts/lib/check.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../scripts/lib/check.sh"
# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/root.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/root.sh"
usage=".github/scripts/check-gates.sh [--root <dir>]"
enter_root "${BASH_SOURCE[0]}" "$usage" "$@"
rest_args "${BASH_SOURCE[0]}" "$usage" 0 "${ARGS[@]}"

NOT_READ=(.github/scripts/check-gates.sh .github/scripts/test-check-gates.sh)

INSTALL='release/install-nuc.sh release/gate/SHA256SUMS release/gate/VERSION'
GATE_STEP='^[[:space:]]*(-[[:space:]]+)?run:[[:space:]]*nuc[[:space:]]+gate([[:space:]]|$)'
SENSE='(^|[^A-Za-z0-9_./-])nuc[[:space:]]+sense[[:space:]]+[a-z]'
# The hooks .githooks/nuc.blobs pins by their blobs, another repository's files this tree carries
# unchanged (NUC-hooks-and-index-run-nuc §2): a line '<blob> <hook>' of one of the five hooks names
# one, its blob a git object name of SHA-1 or of SHA-256; any other line names none. Template
# release v0.18.0 deleted the library that read them, .agents/lib/pin.sh, so the script reads them
# itself.
pinned_files() {
  local blob hook rest
  [[ -f "$1/.githooks/nuc.blobs" ]] || return 0
  while read -r blob hook rest || [[ -n "$blob" ]]; do
    hook="${hook%$'\r'}"
    [[ "$blob" =~ ^[0-9a-f]{40}([0-9a-f]{24})?$ && -z "$rest" ]] || continue
    case "$hook" in
      merge-adr-index | pre-commit | pre-merge-commit | pre-push | reference-transaction)
        echo ".githooks/$hook" ;;
    esac
  done < "$1/.githooks/nuc.blobs"
}
declare -A pinned=()
while IFS= read -r f; do pinned["$f"]=1; done < <(pinned_files "$ROOT")

gates=()
[[ -f "$ROOT/release/install-nuc.sh" ]] && gates+=("$ROOT/release/install-nuc.sh")
shopt -s nullglob
for hook in "$ROOT/.githooks"/*; do [[ -f "$hook" ]] && gates+=("$hook"); done
shopt -u nullglob
# The workflows whose jobs gate a merge.
for workflow in checks.yml parity-and-platforms.yml; do
  [[ -f "$ROOT/.github/workflows/$workflow" ]] && gates+=("$ROOT/.github/workflows/$workflow")
done
for dir in scripts .github/scripts; do
  [[ -d "$ROOT/$dir" ]] || continue
  while IFS= read -r -d '' script; do
    rel="${script#"$ROOT"/}"
    _contains "$rel" "${NOT_READ[@]}" || gates+=("$script")
  done < <(find "$ROOT/$dir" -type f -name '*.sh' -print0 | sort -z)
done

# declared_runs — the 'run' of each table [[check]] of nuc.toml, one line each, '<line>:<vector>',
# the vector's strings joined by spaces as a shell would read the command. A vector over several
# lines is joined from its first line to its ']'.
declared_runs() {
  local n=0 start=0 acc="" line in=0
  while IFS= read -r line || [[ -n "$line" ]]; do
    n=$((n + 1))
    [[ "$line" =~ ^[[:space:]]*# ]] && continue
    if ((!in)) && [[ "$line" =~ ^[[:space:]]*run[[:space:]]*=[[:space:]]*\[ ]]; then
      in=1 start=$n acc=""
    fi
    if ((in)); then
      acc+=" $line"
      if [[ "$line" == *"]"* ]]; then
        in=0
        printf '%s:%s\n' "$start" "$(grep -oE '"[^"]*"' <<< "$acc" | tr -d '"' | tr '\n' ' ')"
      fi
    fi
  done < "$ROOT/nuc.toml"
}

CARGO='(^|[^A-Za-z0-9_-])cargo([[:space:]]+[+-][^[:space:]]*)*[[:space:]]+'
CARGO_RUN="${CARGO}(run|r)([[:space:]]|\$)"
CARGO_INSTALL="${CARGO}install([[:space:]].*)?[[:space:]]--path([[:space:]=]|\$)"
TARGET='(^|[^A-Za-z0-9_.-])(\./)?target/|(^|[/"])(debug|release)/nuc(\.exe)?([^A-Za-z0-9_.-]|$)'
LAUNCHER='(env([[:space:]]+(-[^[:space:]]*|[A-Za-z_][A-Za-z0-9_]*=[^[:space:]]*))*|exec|command|time|xargs|-c)'
NUC="(^|run:|[;&|(\`]|(^|[[:space:]])${LAUNCHER})[[:space:]]*(\\\$\\([[:space:]]*)?([^[:space:]]*/)?nuc(\\.exe)?([[:space:]]|\$)"

# lines <gate> — the lines of a gate to read, '<line>:<text>', full-line comments dropped; of
# nuc.toml, the 'run' of each table.
lines() {
  if [[ "$1" == "$ROOT/nuc.toml" ]]; then declared_runs; else grep -nvE '^[[:space:]]*#' "$1"; fi
}

[[ -f "$ROOT/nuc.toml" ]] && gates+=("$ROOT/nuc.toml")
for gate in "${gates[@]}"; do
  rel="${gate#"$ROOT"/}"
  while IFS= read -r hit; do
    n="${hit%%:*}" text="${hit#*:}"
    [[ "$text" =~ $CARGO_RUN ]] && add_error "$rel:$n: 'cargo run' runs the working tree's build"
    [[ "$text" =~ $CARGO_INSTALL ]] && add_error "$rel:$n: 'cargo install --path' installs the working tree's build"
    [[ "$text" =~ $TARGET ]] && add_error "$rel:$n: a path under a target directory is the working tree's build"
    # A 'run:' after a single quote is a step a message names, such as one of the template's
    # check-github.sh, and runs nothing. The places of clause 2 are taken out before the test.
    read_text="${text//\'run:/\'run-}"
    [[ "$rel" == .github/workflows/* && "$read_text" =~ $GATE_STEP ]] && read_text="${read_text/nuc/gate-step}"
    while [[ "$read_text" =~ $SENSE ]]; do read_text="${read_text/"${BASH_REMATCH[0]}"/sense-port}"; done
    if [[ "$read_text" =~ $NUC && ! -v pinned["$rel"] ]]; then
      add_error "$rel:$n: 'nuc' run by a gate outside the hooks, a step 'nuc gate', and 'nuc sense', which run a released nuc"
    fi
  done < <(lines "$gate")
done

# Rule 5: a job that runs the gate installs the released nuc before it.
for name in checks.yml parity-and-platforms.yml; do
  workflow="$ROOT/.github/workflows/$name"
  [[ -f "$workflow" ]] || continue
  job="" installed=0
  while IFS= read -r hit; do
    n="${hit%%:*}" text="${hit#*:}"
    if [[ "$text" =~ ^\ \ ([A-Za-z0-9_-]+):[[:space:]]*$ ]]; then
      job="${BASH_REMATCH[1]}" installed=0
    elif [[ "$text" == *"$INSTALL"* ]]; then
      installed=1
    elif [[ -n "$job" && "$text" =~ $GATE_STEP ]] && ((!installed)); then
      add_error ".github/workflows/$name:$n: the job '$job' runs nuc gate without installing the released nuc before it ($INSTALL)"
    fi
  done < <(grep -nvE '^[[:space:]]*#' "$workflow")
done

# older <a> <b> — whether the version a, X.Y.Z, is older than the version b, part by part as
# numbers.
older() {
  local -a a b
  local i
  IFS=. read -r -a a <<< "$1"
  IFS=. read -r -a b <<< "$2"
  for i in 0 1 2; do
    ((10#${a[i]} > 10#${b[i]})) && return 1
    ((10#${a[i]} < 10#${b[i]})) && return 0
  done
  return 1
}

# Rule 6: the release CI installs is no older than the minimum nuc.toml names.
version_re='^[0-9]+\.[0-9]+\.[0-9]+$'
minimum=""
if [[ -f "$ROOT/nuc.toml" ]]; then
  minimum="$(sed -nE 's/^[[:space:]]*minimum[[:space:]]*=[[:space:]]*"([^"]*)".*/\1/p' "$ROOT/nuc.toml" | head -n 1)"
  gate_version="$(tr -d '[:space:]' < "$ROOT/release/gate/VERSION" 2>/dev/null)"
  if [[ ! -f "$ROOT/release/gate/VERSION" ]]; then
    add_error "release/gate/VERSION: not found, though nuc.toml names a minimum the hooks need — CI installs the release it names"
  elif [[ "$gate_version" =~ $version_re && "$minimum" =~ $version_re ]]; then
    older "$gate_version" "$minimum" \
      && add_error "release/gate/VERSION: $gate_version is older than the minimum $minimum of nuc.toml — the hooks in CI would refuse"
  else
    add_error "release/gate/VERSION or nuc.toml: no version X.Y.Z to compare ('$gate_version', '$minimum')"
  fi
fi

# Rule 7: the Feature nuc the Dev Container locks is no older than that minimum. A minimum of
# another form fails rule 6 already, through VERSION or its form, so it is not compared here.
CONFIG=".devcontainer/devcontainer.json"
LOCK=".devcontainer/devcontainer-lock.json"
FEATURE_RE='"(ghcr\.io/hivevm/features/nuc([:@][^"]*)?)"[[:space:]]*:'
met=()
if [[ "$minimum" =~ $version_re && -f "$ROOT/$CONFIG" ]]; then
  lock_text="$(tr '\n' ' ' < "$ROOT/$LOCK" 2>/dev/null)"
  version_key='"version"[[:space:]]*:[[:space:]]*"([^"]*)"'
  while IFS= read -r feature; do
    [[ -n "$feature" ]] || continue
    id_re="$(sed 's/[].[^$*+?(){}|\/]/\\&/g' <<< "$feature")"
    entry_re="\"${id_re}\"[[:space:]]*:[[:space:]]*\\{([^}]*)\\}"
    entry="" locked_version=""
    # The space keeps an empty entry '{}' apart from none: it is an entry without a version.
    [[ "$lock_text" =~ $entry_re ]] && entry="${BASH_REMATCH[1]} "
    [[ "$entry" =~ $version_key ]] && locked_version="${BASH_REMATCH[1]}"
    if [[ -z "$entry" ]]; then
      add_error "$LOCK: has no entry for the Feature $feature that $CONFIG names — the Dev Container would install a nuc no check held to the minimum $minimum of nuc.toml [gates/feature:unlocked]"
    elif ! [[ "$locked_version" =~ $version_re ]]; then
      add_error "$LOCK: the Feature $feature is locked at the \"version\" \"$locked_version\", no plain X.Y.Z, which no check can hold to the minimum $minimum of nuc.toml [gates/feature:form]"
    elif older "$locked_version" "$minimum"; then
      add_error "$LOCK: locks the Feature $feature at $locked_version, older than the minimum $minimum of nuc.toml — the shims of the Dev Container would refuse that nuc, and every hook with them [gates/feature:older]"
    else
      met+=("$LOCK: locks the Feature $feature at $locked_version, no older than the minimum $minimum of nuc.toml [gates/feature:met]")
    fi
  done < <(grep -vE '^[[:space:]]*//' "$ROOT/$CONFIG" | grep -oE "$FEATURE_RE" | cut -d'"' -f2)
fi

if ((${#errors[@]})); then
  echo "Gates check: ${#errors[@]} finding(s) — the gates run no build of the working tree:" >&2
  printf '  - %s\n' "${errors[@]}" >&2
  exit 1
fi
((${#met[@]} == 0)) || printf '%s\n' "${met[@]}"
echo "Gates check passed (${#gates[@]} gates, none runs a build of the working tree). [gates/check:passed]"
