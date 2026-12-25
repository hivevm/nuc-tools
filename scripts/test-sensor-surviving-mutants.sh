#!/usr/bin/env bash
#
# Self-test of scripts/sensor-surviving-mutants.sh.
#
# Each case builds a throwaway git repository under a temporary directory whose base commit on
# main holds a Rust source under src/, changes it, and runs the sensor with a stand-in of cargo
# first on PATH. The stand-in records its arguments and the diff it was handed, and writes the
# lists cargo-mutants writes; so no case builds, mutates, or tests a crate.
#
# Verifies: DEV-review-reads-mutants-outside-gate NUC-checks-are-bash
# Inputs: scripts/sensor-surviving-mutants.sh scripts/lib/ .agents/lib/ .agents/skills/review/SKILL.md
#
# Usage:
#     scripts/test-sensor-surviving-mutants.sh
# Exit code 0 when every case passes, 1 otherwise.

# The assertions run through check, which ShellCheck cannot follow.
# shellcheck disable=SC2317,SC2329
set -uo pipefail

# shellcheck source-path=SCRIPTDIR source=../.agents/lib/selftest.sh
source "$(dirname "${BASH_SOURCE[0]}")/../.agents/lib/selftest.sh"
SENSOR="$ROOT/scripts/sensor-surviving-mutants.sh"
REVIEW="$ROOT/.agents/skills/review/SKILL.md"
SURVIVOR="src/lib.rs:5:8: replace && with || in b"
CAUGHT="src/lib.rs:6:5: replace b with ()"

# repo <name> — a repository whose base commit on main holds src/lib.rs, lines 1 to 3, and
# README.md, printed as its path. The work goes on the branch 'feature'.
repo() {
  local dir="$work/$1"
  mkdir -p "$dir/src"
  git -C "${dir:?}" init -q -b main
  printf 'fn a() {\n    old();\n}\n' > "$dir/src/lib.rs"
  printf '# Fixture\n' > "$dir/README.md"
  printf '/target\n' > "$dir/.gitignore"
  fixture "$dir"
  git -C "${dir:?}" add -A
  git -C "${dir:?}" -c user.name=fixture -c user.email=fixture@example.invalid commit -q -m base
  git -C "${dir:?}" switch -q -c feature
  echo "$dir"
}

# change <dir> — add lines 4 to 7 to src/lib.rs, and a line to README.md, in the working tree.
change() {
  printf 'fn b() {\n    x && y;\n    z();\n}\n' >> "$1/src/lib.rs"
  printf 'More.\n' >> "$1/README.md"
}

# stand_in <name> <exit code> <body> — a cargo whose 'mutants --version' answers, and whose run
# records its arguments, one a line, its TMPDIR and its diff, runs the body with 'out' set to the
# mutants.out of its --output, and ends with the exit code.
stand_in() {
  mkdir -p "$work/$1"
  cat > "$work/$1/cargo" <<STUB
#!/usr/bin/env bash
[[ "\$*" == "mutants --version" ]] && { echo "cargo-mutants 27.1.0"; exit 0; }
printf '%s\n' "\$@" > "$work/args"
printf '%s %s\n' "\$TMPDIR" "\$([[ -d "\$TMPDIR" ]] && echo exists)" > "$work/tmpdir"
printf '%s\n' "\${CARGO_TARGET_DIR-unset}" > "$work/target-dir"
while ((\$#)); do
  case "\$1" in
    --output) out="\$2/mutants.out" ;;
    --in-diff) cp "\$2" "$work/diff" ;;
  esac
  shift
done
$3
exit $2
STUB
  chmod +x "$work/$1/cargo"
}
# shellcheck disable=SC2016 # 'out' is the stand-in's own, set when it runs
lists='mkdir -p "$out"; : > "$out/missed.txt"; echo "'"$CAUGHT"'" > "$out/caught.txt"'
survives="$lists; echo \"$SURVIVOR\" > \"\$out/missed.txt\"; echo \"MISSED   $SURVIVOR in 1s\""
survives+="; echo \"src/lib.rs:6:1: slow\" > \"\$out/timeout.txt\""
stand_in one-survives 2 "$survives"
stand_in one-times-out 3 "$survives"
stand_in all-caught 0 "$lists"
stand_in no-mutants 0 'echo " INFO No mutants to filter"'
stand_in red-baseline 4 "$lists; echo 'cargo test failed in an unmutated tree'"
stand_in none-builds 0 "$lists; : > \"\$out/caught.txt\"; echo x > \"\$out/unviable.txt\""
stand_in all-time-out 3 "$lists; : > \"\$out/caught.txt\"; echo x > \"\$out/timeout.txt\""
stand_in no-list 2 ':'
stand_in no-list-timeout 3 ':'
stand_in broken 70 "$survives"
# One that takes a second to end once it is told to, and then records whether the lock and its
# copies still stand: a sensor that removed them before would leave it running without them.
stand_in slow-to-end 0 "ending() { sleep 1; [[ -d \$TMPDIR && -d \${out%/*}/run.lock ]] \
  && echo held > \"$work/ended\" || echo gone > \"$work/ended\"; exit 1; }
trap ending TERM; touch \"$work/started\"; for i in {1..200}; do sleep 0.1; done"
mkdir -p "$work/no-mutants-command"
printf '#!/bin/sh\necho "error: no such command: mutants" >&2\nexit 101\n' \
  > "$work/no-mutants-command/cargo"
chmod +x "$work/no-mutants-command/cargo"

# sense <stand-in> <dir> <arguments...> — run the sensor on the repository with that cargo; sets
# output and status.
sense() {
  local cargo="$work/$1" dir="$2"
  shift 2
  fixture "$dir"
  rm -f "$work/args" "$work/diff"
  output="$(PATH="$cargo:$PATH" bash "$SENSOR" --root "$dir" "$@" 2>&1)"
  status=$?
}
status_is() { [[ "$status" == "$1" ]]; }
output_has() { [[ "$output" == *"$1"* ]]; }
output_lacks() { [[ "$output" != *"$1"* ]]; }
no_run() { [[ ! -e "$work/args" ]]; }
# arg <argument> [<value>] — the recorded run was given the argument, and its value after it.
arg() {
  if (($# == 1)); then grep -qxF -- "$1" "$work/args"; return; fi
  [[ $'\n'"$(< "$work/args")"$'\n' == *$'\n'"$1"$'\n'"$2"$'\n'* ]]
}
diff_has() { grep -qxF -- "$1" "$work/diff"; }
diff_lacks() { ! grep -qF -- "$1" "$work/diff"; }

# --- cases -----------------------------------------------------------------------------------

dir="$(repo worktree)"
change "$dir"
# Joined, not written as one path: scripts/host/github/check-gates.sh reads a path under the
# build directory as one a gate runs.
build="$dir/target"
out="$build/mutants"
TMPDIR="$work" CARGO_TARGET_DIR="$work/elsewhere" sense one-survives "$dir"
check "the surviving mutant is named" output_has "  - $SURVIVOR"
check "it is counted alone" output_has ": 1 mutant(s)"
check "the others are counted beside it" output_has "(1 caught, 0 not built, 1 timed out)"
check "the caught mutant is not named" output_lacks "replace b with ()"
check "a timeout is not named" output_lacks "slow"
check "the sensor exits 0 on what it names" status_is 0
check "the run is handed a diff" arg --in-diff
check "the diff holds the line the change adds under src/" diff_has "+    x && y;"
check "the diff holds nothing outside src/" diff_lacks "More."
check "the copies carry the repository" arg --copy-vcs true
check "the copies leave out what git ignores" arg --gitignore true
check "its output stands under the build directory" arg --output "$out"
check "it runs one job" arg --jobs 1
check "the run takes the lock file as it stands" arg --cargo-arg=--locked
check "the tests get the system's temporary directory" \
  arg "--cargo-arg=--config=env.TMPDIR.value=\"$work\""
check "which replaces the one the run was given" \
  arg "--cargo-arg=--config=env.TMPDIR.force=true"
copies_there() { [[ "$(cat "$work/tmpdir")" == "$out/copies exists" ]]; }
check "cargo-mutants places its copies under the output" copies_there
build_there() { [[ "$(cat "$work/target-dir")" == unset ]]; }
check "a target directory of the caller does not take the build elsewhere" build_there
left_clean() { [[ ! -e "$out/copies" && ! -e "$out/run.lock" ]]; }
check "the run leaves no copy and no lock" left_clean

(unset TMPDIR; sense one-survives "$dir")
check "without a TMPDIR the tests get /tmp" arg '--cargo-arg=--config=env.TMPDIR.value="/tmp"'

sense one-times-out "$dir"
check "a run with a timeout names the survivor" output_has "  - $SURVIVOR"
check "a run with a timeout exits 0" status_is 0

# The output of the run before holds a survivor still: a run that writes none names none.
sense no-mutants "$dir"
check "a run that finds no mutant names none of the run before, and says none was decided" \
  output_has "was decided (0 caught, 0 not built, 0 timed out)"
check "a run that finds no mutant exits 0" status_is 0
sense all-caught "$dir"
check "a run whose mutants are all caught says that none survives" \
  output_has "survives the tests (1 caught, 0 not built, 0 timed out)"
check "a run whose mutants are all caught exits 0" status_is 0
sense none-builds "$dir"
check "a run in which no mutant builds says that none was decided" \
  output_has "was decided (0 caught, 1 not built, 0 timed out)"
check "it exits 0" status_is 0
sense all-time-out "$dir"
check "a run in which every mutant times out says that none was decided" \
  output_has "was decided (0 caught, 0 not built, 1 timed out)"
check "it exits 0 too" status_is 0

sense red-baseline "$dir"
check "a failed baseline exits 2" status_is 2
check "it names the failed baseline" output_has "fail without a mutant"
check "it shows the run's last lines" output_has "failed in an unmutated tree"
check "it names no mutant then" output_lacks "  - "
sense no-list "$dir"
check "a run that says mutants survived and lists none exits 2" status_is 2
check "it says what the list lacks" output_has "exited 2 and lists no survivor"
sense no-list-timeout "$dir"
check "a run that timed out and lists nothing exits 2" status_is 2
sense broken "$dir"
check "a run that fails otherwise exits 2, whatever it lists" status_is 2
check "it names the exit code" output_has "exit code 70"
check "it names no mutant of it" output_lacks "  - "
sense no-mutants-command "$dir"
check "without cargo-mutants the sensor exits 2" status_is 2
check "it names the installer" output_has ".devcontainer/install-cargo-mutants.sh"

# One run at a time, and a lock is never taken over.
mkdir -p "$out/run.lock"
sense one-survives "$dir"
check "a second run at once exits 2" status_is 2
check "it says how to clear a lock that a killed run left" output_has "'rmdir $out/run.lock'"
check "it runs nothing" no_run
lock_kept() { [[ -d "$out/run.lock" ]]; }
check "it leaves the other run its lock" lock_kept
rmdir_clears() { rmdir "$out/run.lock"; }
check "the lock goes as the message says" rmdir_clears

# interrupt <signal> <second> — start the sensor, signal it alone once its cargo runs, send the
# second signal while it waits for that cargo to end, and wait for the sensor; sets status. bash
# cannot trap a signal ignored when it started, as INT is in what check-all.sh runs in the
# background, so env starts the sensor with each signal as a terminal's command has it.
interrupt() {
  local sensor i
  rm -f "$work/started" "$work/ended"
  PATH="$work/slow-to-end:$PATH" env --default-signal=HUP,INT,TERM \
    bash "$SENSOR" --root "$dir" > "$work/interrupted" 2>&1 &
  sensor=$!
  for ((i = 0; i < 200; i++)); do [[ -e "$work/started" ]] && break; sleep 0.05; done
  kill -s "$1" "$sensor"
  sleep 0.3
  kill -s "$2" "$sensor" 2>/dev/null
  wait "$sensor" 2>/dev/null
  status=$?
  output="$(< "$work/interrupted")"
}
waited() { [[ "$(cat "$work/ended" 2>/dev/null)" == held ]]; }
for signals in "HUP TERM 129" "INT HUP 130" "TERM INT 143"; do
  read -r signal second code <<< "$signals"
  interrupt "$signal" "$second"
  check "on $signal, and $second after it, the sensor ends cargo-mutants before its copies and its lock go" waited
  check "then both are gone" left_clean
  check "it exits as $signal ends a command" status_is "$code"
  check "it says that no mutant is decided" output_has "interrupted, so no mutant is decided"
done

# A change that cannot be read or written down is never one that changes nothing.
TMPDIR="$work/nowhere" sense one-survives "$dir"
check "without a temporary directory the sensor exits 2" status_is 2
check "it says so" output_has "no temporary directory could be made"
check "it runs nothing then" no_run
# git_fails <word> — a stand-in of git beside the cargo of one-survives that fails where <word> is
# among its arguments, and is git otherwise.
git_fails() {
  mkdir -p "$work/git-fails$1"
  cp "$work/one-survives/cargo" "$work/git-fails$1/cargo"
  cat > "$work/git-fails$1/git" <<STUB
#!/bin/sh
case " \$* " in *" $1 "*) echo "fatal: the fixture's reason" >&2; exit 128 ;; esac
exec "$(command -v git)" "\$@"
STUB
  chmod +x "$work/git-fails$1/git"
}
refused_diff() {
  status_is 2 && output_has "the diff of the change could not be taken" && no_run
}
printf 'fn c() {}\n' > "$dir/src/new.rs"
for word in -U3 ls-files --no-index; do
  git_fails "$word"
  sense "git-fails$word" "$dir"
  check "a git that fails on $word exits 2 and runs nothing" refused_diff
  check "it shows the reason git gives" output_has "the fixture's reason"
done
# git_does <name> <word> <command> — a stand-in of git that runs the command first where <word> is
# among its arguments, FILE their last, and is git in each case.
git_does() {
  mkdir -p "$work/$1"
  cp "$work/one-survives/cargo" "$work/$1/cargo"
  cat > "$work/$1/git" <<STUB
#!/bin/sh
for FILE; do :; done
case " \$* " in *" $2 "*) $3 ;; esac
exec "$(command -v git)" "\$@"
STUB
  chmod +x "$work/$1/git"
}
git_does git-warns ls-files "echo 'warning: could not open directory' >&2"
sense git-warns "$dir"
check "a directory git only warns it cannot read exits 2 and runs nothing" refused_diff
check "it shows the warning" output_has "could not open directory"
git_does file-goes --no-index "rm -f \"\$FILE\""
sense file-goes "$dir"
check "a file gone before its diff exits 2 and runs nothing" refused_diff
check "it names the file" output_has "src/new.rs is gone"
printf 'fn c() {}\n' > "$dir/src/new.rs"
# limited <KiB> — run the sensor where no file may grow past that size. With XFSZ ignored, a write
# past it fails as it does on a full volume, and kills nothing.
limited() {
  fixture "$dir"
  rm -f "$work/args"
  output="$(trap '' XFSZ; ulimit -f "$1"; PATH="$work/one-survives:$PATH" bash "$SENSOR" --root "$dir" 2>&1)"
  status=$?
}
rm "$dir/src/new.rs"
limited 0
check "a diff that cannot be written exits 2 and runs nothing" refused_diff
dir="$(repo untracked-large)"
for ((i = 0; i < 200; i++)); do echo "fn f$i() {}"; done > "$dir/src/new.rs"
limited 1
check "nor can one of a file git does not track yet" refused_diff

dir="$(repo no-output)"
change "$dir"
: > "$dir/target"
sense one-survives "$dir"
check "an output directory that cannot be made exits 2" status_is 2
check "it says so" output_has "/mutants could not be made"
dir="$(repo kept-output)"
change "$dir"
mkdir -p "$work/rm-fails"
cp "$work/no-mutants/cargo" "$work/rm-fails/cargo"
cat > "$work/rm-fails/rm" <<STUB
#!/bin/sh
case "\$*" in *mutants.out*) exit 1 ;; esac
exec "$(command -v rm)" "\$@"
STUB
chmod +x "$work/rm-fails/rm"
sense rm-fails "$dir"
check "an output of an earlier run that cannot be removed exits 2" status_is 2
check "it runs nothing beside that output" no_run

dir="$(repo untracked)"
printf 'fn c() {\n    new();\n}\n' > "$dir/src/new.rs"
sense one-survives "$dir"
check "the diff holds a file git does not track yet" diff_has "+++ b/src/new.rs"
check "and its lines" diff_has "+    new();"
printf '*.gen.rs\n' >> "$dir/.gitignore"
printf 'fn ignored() {}\n' > "$dir/src/x.gen.rs"
sense one-survives "$dir"
check "a file git ignores is not in the diff" diff_lacks "ignored"

# Neither the user's configuration nor the repository's attributes change how the diff reads.
dir="$(repo configured)"
change "$dir"
printf 'fn d() {}\n' > "$dir/src/ä.rs"
git -C "$dir" config diff.context 0
git -C "$dir" config diff.external true
git -C "$dir" config diff.up.textconv 'tr a-z A-Z <'
echo '*.rs diff=up' > "$dir/.git/info/attributes"
sense one-survives "$dir"
check "the diff has its context lines" diff_has " fn a() {"
check "an external diff does not replace it" diff_has "+++ b/src/lib.rs"
check "a textconv does not change its lines" diff_has "+    x && y;"
check "a name beyond ASCII is not quoted" diff_has "+++ b/src/ä.rs"
git -C "$dir" config --unset diff.external
echo '*.rs -diff' > "$dir/.git/info/attributes"
sense one-survives "$dir"
check "a source marked as binary is still read by its lines" diff_has "+    x && y;"

dir="$(repo committed)"
change "$dir"
fixture "$dir"
git -C "$dir" -c user.name=fixture -c user.email=fixture@example.invalid commit -qam change
git -C "$dir" config diff.mnemonicPrefix true
git -C "$dir" config color.ui always
sense one-survives "$dir"
check "without a base, the change since main is read" diff_has "+    x && y;"
check "the diff names a file as cargo-mutants reads it, whatever git is set to" \
  diff_has "+++ b/src/lib.rs"
sense one-survives "$dir" HEAD
check "against a base at the head nothing runs" no_run
check "it says that the change touches nothing under src/" output_has "changes nothing under src/"
check "nothing to mutate exits 0" status_is 0
sense no-mutants-command "$dir" HEAD
check "nothing to mutate without cargo-mutants exits 2" status_is 2
sense one-survives "$dir" no-such-ref
check "a base that does not resolve exits 2" status_is 2
sense one-survives "$dir" --frobnicate
check "an unknown option exits 2" status_is 2
sense one-survives "$dir" main extra
check "a second base exits 2" status_is 2

skill_names() { grep -qF 'scripts/sensor-surviving-mutants.sh' "$REVIEW"; }
check "the review skill names the sensor" skill_names

summary "Surviving mutants sensor self-test"
