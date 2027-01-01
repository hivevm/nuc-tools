#!/usr/bin/env bash
#
# Self-test of .github/scripts/check-gates.sh.
# Verifies: SEC-gates-never-run-their-build
#
# Each case builds a fixture under a temporary directory — a script, a hook, and a checks.yml
# that run the bash checks and the tests of the build — runs the check against it, and asserts the
# exit code and, for a failing case, the message that names the violation. The baseline passes;
# the cases that fail have one gate, a script under scripts/ or .github/scripts/, or a table of
# nuc.toml run a build of the working tree; those that pass show what is no build or not read. The
# rest hold the gates on a released nuc: a pinned hook, 'nuc sense <name>', and a step 'nuc gate'
# may run nuc, the installer is read as a gate, a job that runs the gate installs nuc from
# release/gate/ first, and release/gate/VERSION is no older than the minimum of nuc.toml. The
# cases of the Feature
# nuc the Dev Container locks, held to that minimum too, stand in
# .github/scripts/fixtures/check-gates.txt, which says its format, so that a port of the check
# is held to them. The table is read twice, the second time against a copy of the check that
# rewords its messages.
#
# Inputs: .github/scripts/check-gates.sh scripts/lib/ .agents/lib/ .github/scripts/fixtures/check-gates.txt
#
# Usage:
#     .github/scripts/test-check-gates.sh
# Exit code 0 when every case passes, 1 otherwise.

set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../../.agents/lib/selftest.sh"
CHECK="$ROOT/.github/scripts/check-gates.sh"

# gates <name> — a fixture whose gates pass, printed as its path.
gates() {
  local dir="$work/$1"
  mkdir -p "$dir/scripts" "$dir/.githooks" "$dir/.github/workflows"
  {
    echo '#!/usr/bin/env bash'
    echo '# A comment may name cargo run, target/release/nuc, and nuc check.'
    echo 'echo "checked"'
  } > "$dir/scripts/check-x.sh"
  {
    echo '#!/usr/bin/env bash'
    echo 'exec bash scripts/check-x.sh'
  } > "$dir/.githooks/pre-push"
  {
    echo 'jobs:'
    echo '  build:'
    echo '    steps:'
    echo '      - uses: hivevm/nuc-tools@0123456789abcdef0123456789abcdef01234567 # v1.0.0'
    echo '      - name: Run the nuc-tools build and the targets of the tests'
    echo '        run: cargo test --locked'
    echo '      - run: cargo install --locked cargo-deny@0.20.2'
  } > "$dir/.github/workflows/checks.yml"
  echo "$dir"
}

# expect <pass|fail> <name> <dir> [needle] — run the check; when a needle is given, its output
# must contain it.
expect() {
  local want="$1" name="$2" dir="$3" needle="${4:-}"
  local out rc
  out="$(bash "$CHECK" --root "$dir" 2>&1)"; rc=$?
  if [[ "$want" == "pass" && $rc -eq 0 && ( -z "$needle" || "$out" == *"$needle"* ) ]] \
     || [[ "$want" == "fail" && $rc -ne 0 && ( -z "$needle" || "$out" == *"$needle"* ) ]]; then
    passed=$((passed + 1))
    return
  fi
  failed=$((failed + 1))
  echo "FAIL: $name (expected $want${needle:+ with needle \"$needle\"}, exit $rc)" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
}

# expect_refused <name> [args...] — run the check with the arguments; it must stop with exit 2 and
# name the argument it does not read: a root given as a first argument is refused, not read as
# the root (NUC-checks-run-by-nuc §6).
expect_refused() {
  local name="$1" out rc
  shift
  out="$(bash "$CHECK" "$@" 2>&1)"; rc=$?
  if ((rc == 2)) && [[ "$out" == *"unknown argument '$1'"* ]]; then
    passed=$((passed + 1))
    return
  fi
  failed=$((failed + 1))
  echo "FAIL: $name (expected exit 2 naming '$1', exit $rc)" >&2
  while IFS= read -r l; do printf '    %s\n' "$l"; done <<< "$out" >&2
}

# --- cases ---------------------------------------------------------------------------------

d="$(gates baseline)"
expect pass "gates that run only the bash checks and the build's own tests pass" "$d" "3 gates"

d="$(gates cargo-run)"
echo '        run: cargo run --locked -- check' >> "$d/.github/workflows/checks.yml"
expect fail "'cargo run' in a job" "$d" "checks.yml:8: 'cargo run'"

d="$(gates second-workflow)"
printf 'jobs:\n  portability:\n    steps:\n      - run: cargo run --locked -- check\n' > "$d/.github/workflows/parity-and-platforms.yml"
expect fail "'cargo run' in a job of the second workflow" "$d" "parity-and-platforms.yml:4: 'cargo run'"
# shellcheck disable=SC2016 # the variables are the workflow's
printf 'jobs:\n  portability:\n    steps:\n      - run: nuc gate --ci "$A" "$B" "$C"\n' > "$d/.github/workflows/parity-and-platforms.yml"
expect fail "a job of the second workflow that runs the gate without installing nuc" "$d" \
  "parity-and-platforms.yml:4: the job 'portability' runs nuc gate without installing"

d="$(gates cargo-toolchain-run)"
echo 'cargo +stable -q run -- check' >> "$d/scripts/check-x.sh"
expect fail "'cargo run' with a toolchain and a flag before the command" "$d" "check-x.sh:4: 'cargo run'"

d="$(gates target-path)"
echo 'target/release/nuc check' >> "$d/scripts/check-x.sh"
expect fail "a binary under target/ in a script" "$d" "a path under a target directory"

d="$(gates dot-target-path)"
echo './target/debug/nuc check' >> "$d/.githooks/pre-push"
expect fail "a binary under ./target/ in a hook" "$d" "pre-push:3: a path under a target directory"

d="$(gates nuc-command)"
echo 'nuc check || exit 1' >> "$d/.githooks/pre-push"
expect fail "'nuc' run by a hook" "$d" "pre-push:3: 'nuc' run by a gate"

d="$(gates nuc-run-key)"
echo '      - run: nuc check --format sarif' >> "$d/.github/workflows/checks.yml"
expect fail "'nuc' as the value of a run key" "$d" "'nuc' run by a gate"

d="$(gates nuc-after-and)"
# shellcheck disable=SC2016 # the variable is the gate's
echo 'cd "$ROOT" && nuc.exe check' >> "$d/.githooks/pre-push"
expect fail "'nuc' after '&&'" "$d" "'nuc' run by a gate"

d="$(gates nuc-substitution)"
# shellcheck disable=SC2016 # the substitution is the gate's
echo 'out="$(nuc check)"' >> "$d/scripts/check-x.sh"
expect fail "'nuc' in a command substitution" "$d" "'nuc' run by a gate"

d="$(gates nuc-in-prose)"
echo '      - name: Report what nuc would find' >> "$d/.github/workflows/checks.yml"
expect pass "'nuc' in the name of a step is no command" "$d"

d="$(gates script-of-the-adapter)"
mkdir -p "$d/.github/scripts"
printf '#!/usr/bin/env bash\ncargo run -- check\n' > "$d/.github/scripts/check-sub.sh"
expect fail "'cargo run' in a script of the adapter" "$d" ".github/scripts/check-sub.sh:2: 'cargo run'"

d="$(gates script-in-lib)"
mkdir -p "$d/scripts/lib"
printf 'run_nuc() {\n  nuc check\n}\n' > "$d/scripts/lib/helpers.sh"
expect fail "'nuc' in a library a gate sources" "$d" "scripts/lib/helpers.sh:2: 'nuc' run by a gate"

d="$(gates cargo-alias)"
echo 'cargo r -- check' >> "$d/scripts/check-x.sh"
expect fail "the alias 'cargo r'" "$d" "'cargo run'"

d="$(gates cargo-install-path)"
# shellcheck disable=SC2016 # the variable is the gate's
echo 'cargo install --locked --path . --root "$work"' >> "$d/.githooks/pre-push"
expect fail "'cargo install --path'" "$d" "'cargo install --path'"

d="$(gates cargo-install-tool)"
echo 'cargo install --locked cargo-deny@0.20.2' >> "$d/.githooks/pre-push"
expect pass "'cargo install' of a tool from crates.io builds no working tree" "$d"

for launcher in "env -i PATH=/usr/bin" "exec" "command" "time" "xargs"; do
  d="$(gates "launcher-${launcher%% *}")"
  echo "$launcher nuc check" >> "$d/.githooks/pre-push"
  expect fail "'nuc' after '$launcher'" "$d" "'nuc' run by a gate"
done

d="$(gates other-target-dir)"
# shellcheck disable=SC2016 # the variable is the gate's
echo '"$CARGO_TARGET_DIR/debug/nuc" check' >> "$d/scripts/check-x.sh"
expect fail "a binary under another target directory" "$d" "a path under a target directory"

d="$(gates build-tables)"
printf 'minimum = "0.13.0"\n\n[[check]]\nlabel = "x"\nrun = ["cargo", "clippy", "--all-targets", "--locked", "--", "-D", "warnings"]\n' \
  > "$d/nuc.toml"
printf '\n[[check]]\nlabel = "y"\nrun = ["cargo", "build", "--locked"]\n' >> "$d/nuc.toml"
printf '\n[[check]]\nlabel = "z"\nrun = ["cargo", "test", "--locked"]\n' >> "$d/nuc.toml"
mkdir -p "$d/release/gate"
echo 0.13.0 > "$d/release/gate/VERSION"
expect pass "the tables that lint, build, and test run cargo, no build of the working tree" "$d" \
  "4 gates"
d="$(gates build-script-read)"
printf '#!/usr/bin/env bash\ncargo test --locked\ncargo run -- check\n' > "$d/scripts/build.sh"
expect fail "a script that tests the build is read as every script" "$d" "scripts/build.sh:3: 'cargo run'"

# The hooks on a released nuc (SEC-gates-never-run-their-build §2, §3).
zero="$(printf '0%.0s' {1..40})"
d="$(gates pinned-hook)"
echo 'nuc hook pre-push "$@"' >> "$d/.githooks/pre-push"
printf 'release v1.0.0\n%s pre-push\n' "$zero" > "$d/.githooks/nuc.blobs"
expect pass "a hook the blob list pins runs nuc" "$d"
d="$(gates unpinned-hook)"
echo 'nuc hook pre-push "$@"' >> "$d/.githooks/pre-push"
printf 'release v1.0.0\n%s pre-commit\n' "$zero" > "$d/.githooks/nuc.blobs"
expect fail "a hook the blob list does not pin runs nuc" "$d" "pre-push:3: 'nuc' run by a gate"

d="$(gates sense-port)"
printf '#!/usr/bin/env bash\nexec nuc sense action-refs --require sha\n' > "$d/scripts/check-y.sh"
expect pass "a script that runs 'nuc sense <name>'" "$d"
printf '#!/usr/bin/env bash\nnuc sense action-refs && nuc check\n' > "$d/scripts/check-y.sh"
expect fail "'nuc sense' beside another call of nuc" "$d" "scripts/check-y.sh:2: 'nuc' run by a gate"
printf '#!/usr/bin/env bash\nnuc gate --changed\n' > "$d/scripts/check-y.sh"
expect fail "'nuc gate' in a script" "$d" "scripts/check-y.sh:2: 'nuc' run by a gate"
printf '#!/usr/bin/env bash\n./nuc sense action-refs\n' > "$d/scripts/check-y.sh"
expect fail "'nuc sense' of a nuc by its path" "$d" "scripts/check-y.sh:2: 'nuc' run by a gate"

d="$(gates declared)"
printf 'minimum = "0.13.0"\n\n[[check]]\nlabel = "x"\nrun = ["bash", "scripts/check-x.sh"]\n' > "$d/nuc.toml"
mkdir -p "$d/release/gate"
echo 0.13.0 > "$d/release/gate/VERSION"
expect pass "a table that runs a script" "$d"
printf '\n[[check]]\nlabel = "y"\nrun = ["nuc", "check"]\n' >> "$d/nuc.toml"
expect fail "a table whose program is nuc" "$d" "nuc.toml:9: 'nuc' run by a gate"
d="$(gates declared-cargo)"
printf '[[check]]\nlabel = "x"\nrun = [\n  "cargo",\n  "run",\n]\n' > "$d/nuc.toml"
expect fail "a table over several lines that runs 'cargo run'" "$d" "nuc.toml:3: 'cargo run'"
d="$(gates declared-shell)"
printf '[[check]]\nlabel = "x"\nrun = ["sh", "-c", "nuc check"]\n' > "$d/nuc.toml"
expect fail "a table that runs nuc through a shell" "$d" "nuc.toml:3: 'nuc' run by a gate"
d="$(gates declared-sense)"
printf 'minimum = "0.13.0"\n[[check]]\nlabel = "x"\nrun = ["nuc", "sense", "action-refs", "--require", "sha"]\n' > "$d/nuc.toml"
mkdir -p "$d/release/gate"
echo 0.13.0 > "$d/release/gate/VERSION"
expect pass "a table that runs 'nuc sense <name>'" "$d"

d="$(gates quoted-step)"
# shellcheck disable=SC2016 # the variables are the message's
printf '#!/usr/bin/env bash
add_error "job $job does not run the list on a one-line '"'"'run: nuc gate --ci'"'"' step"
' > "$d/scripts/check-x.sh"
expect pass "a message that names a step 'run: nuc' in single quotes" "$d"
# shellcheck disable=SC2016 # the variables are the message's
printf '#!/usr/bin/env bash
echo '"'"'run: nuc gate --ci'"'"'; nuc check
' > "$d/scripts/check-x.sh"
expect fail "a quoted step beside a call of nuc" "$d" "scripts/check-x.sh:2: 'nuc' run by a gate"

d="$(gates installer)"
mkdir -p "$d/release"
# shellcheck disable=SC2016 # the parameter is the installer's
printf '#!/bin/sh\ncp target/release/nuc "$3/nuc"\n' > "$d/release/install-nuc.sh"
expect fail "an installer that copies a build" "$d" "release/install-nuc.sh:2: a path under a target directory"

# shellcheck disable=SC2016 # the variable is the workflow's
install='      - run: sh release/install-nuc.sh release/gate/SHA256SUMS release/gate/VERSION "$RUNNER_TEMP/n"'
# shellcheck disable=SC2016 # the variables are the workflow's
step='      - run: nuc gate --verbose --ci "$INTO" "$BASE" "$HEAD_SHA"'
d="$(gates uninstalled)"
echo "$step" >> "$d/.github/workflows/checks.yml"
expect fail "a job that runs the gate without installing nuc" "$d" \
  "the job 'build' runs nuc gate without installing the released nuc"
d="$(gates installed)"
printf '%s\n%s\n' "$install" "$step" >> "$d/.github/workflows/checks.yml"
expect pass "a job that installs nuc before it runs the gate" "$d"
d="$(gates installed-elsewhere)"
printf '%s\n  shell:\n    steps:\n%s\n' "$install" "$step" >> "$d/.github/workflows/checks.yml"
expect fail "nuc installed in another job" "$d" "the job 'shell' runs nuc gate"
d="$(gates installed-after)"
printf '%s\n%s\n' "$step" "$install" >> "$d/.github/workflows/checks.yml"
expect fail "nuc installed after the gate ran" "$d" "the job 'build' runs nuc gate"
d="$(gates gate-step-and-more)"
printf '%s\n      - run: nuc gate --ci a b c && nuc check\n' "$install" >> "$d/.github/workflows/checks.yml"
expect fail "a step 'nuc gate' that calls nuc again" "$d" "'nuc' run by a gate"

d="$(gates gate-version)"
mkdir -p "$d/release/gate"
echo 0.2.2 > "$d/release/gate/VERSION"
printf 'minimum = "0.2.2"\n' > "$d/nuc.toml"
expect pass "a release CI installs as new as the minimum" "$d"
printf 'minimum = "0.2.10"\n' > "$d/nuc.toml"
expect fail "a release CI installs older than the minimum" "$d" "0.2.2 is older than the minimum 0.2.10"
printf 'minimum = "0.1.9"\n' > "$d/nuc.toml"
expect pass "a release CI installs newer than the minimum" "$d"
rm "$d/release/gate/VERSION"
expect fail "a nuc.toml without release/gate/VERSION" "$d" "release/gate/VERSION: not found"

# --- the locked Feature nuc, cases read from the fixture table ------------------------------

TABLE="$ROOT/.github/scripts/fixtures/check-gates.txt"
NUC_ID="ghcr.io/hivevm/features/nuc:0"

# locked <dir> <version> — the lock of the fixture, its entry for the Feature nuc at the version.
locked() {
  printf '%s\n' '{' '  "features": {' \
    '    "ghcr.io/devcontainers/features/github-cli:1": {' '      "version": "1.0.0",' \
    '      "resolved": "example@sha256:0000",' '      "integrity": "sha256:0000"' '    },' \
    "    \"$NUC_ID\": {" "      \"version\": \"$2\"," '      "resolved": "example@sha256:0000",' \
    '      "integrity": "sha256:0000"' '    }' '  }' '}' > "$1/.devcontainer/devcontainer-lock.json"
}

# minimum <dir> <version> — the minimum of nuc.toml and the release CI installs, both the version.
minimum() {
  mkdir -p "$1/release/gate"
  printf 'minimum = "%s"\n' "$2" > "$1/nuc.toml"
  echo "$2" > "$1/release/gate/VERSION"
}

# devcontainer <name> — a fixture of the gates whose Dev Container locks the Feature nuc at the
# minimum, printed as its path.
devcontainer() {
  local dir
  dir="$(gates "$1")"
  mkdir -p "$dir/.devcontainer"
  printf '%s\n' '{' '  "name": "fixture",' '  "features": {' '    // The Features.' \
    '    "ghcr.io/devcontainers/features/github-cli:1": {},' "    \"$NUC_ID\": {}" '  }' '}' \
    > "$dir/.devcontainer/devcontainer.json"
  minimum "$dir" 0.3.0
  locked "$dir" 0.3.0
  echo "$dir"
}

# table_cases <prefix> — run each case of the table against $CHECK.
table_cases() {
  local n=0 line want needle name tree s op arg d path text out
  while IFS= read -r line; do
    table_row "$line" "^(pass|fail) \\| " || continue
    n=$((n + 1))
    IFS=$'\x1f' read -r want needle name tree <<< "${line// | /$'\x1f'}"
    d="$(devcontainer "$1-$n")"
    [[ "$tree" != - ]] || tree=""
    while IFS= read -r s; do
      [[ -n "$s" ]] || continue
      read -r op arg <<< "$s"
      case "$op" in
        minimum) minimum "$d" "$arg" ;;
        locked) locked "$d" "$arg" ;;
        rm) rm -r "${d:?}/$arg" ;;
        write)
          path="${arg%% *}" text="${s#write "${arg%% *}" }"
          mkdir -p "$(dirname "$d/$path")" && printf '%s' "${text//\\n/$'\n'}" > "$d/$path" ;;
        *) echo "fixture table: unknown step '$op'" >&2; exit 1 ;;
      esac
    done <<< "${tree//; /$'\n'}"
    out="$(bash "$CHECK" --root "$d" 2>&1)"
    table_case "$name" "$want" "$needle" "$?" "$out"
  done < "$TABLE"
  ((n > 0)) || { echo "FAIL: no case read from $TABLE" >&2; failed=$((failed + 1)); }
}
table_cases table

# The key decides, not the wording: every message the table expects, reworded in a copy of the
# check, its keys and its data kept, still passes the table.
copy="$work/reworded/.github/scripts"
mkdir -p "$copy" "$work/reworded/scripts" "$work/reworded/.agents"
cp -R "$ROOT/scripts/lib" "$work/reworded/scripts/"
cp -R "$ROOT/.agents/lib" "$work/reworded/.agents/"
sed -E '/\[gates\//s/ (a|is|no|not|the|of) / reworded /g' "$CHECK" > "$copy/check-gates.sh"
keyed="$(grep -c '\[gates/' "$CHECK")"
check "a copy of the check rewords each message with a key" \
  test "$keyed" -gt 0 -a "$keyed" -eq "$(grep -c ' reworded .*\[gates/' "$copy/check-gates.sh")"
CHECK="$copy/check-gates.sh"
table_cases reworded
CHECK="$ROOT/.github/scripts/check-gates.sh"

# --- the rest ------------------------------------------------------------------------------

d="$(gates no-gates)"
rm -r "$d/scripts" "$d/.githooks" "$d/.github"
expect pass "a tree without gates has nothing to check" "$d" "0 gates"

expect fail "a root that does not exist" "$work/missing" "is not a directory"

expect_refused "a root given as a first argument" "$work"
expect_refused "an argument the check does not read" --verbose

summary "Gates check self-test"
