# ARCH-rules-ported-or-declared: `nuc` ports the shell rules that read text, `shell/sed-in-place` and `shell/grep-q-pipefail` among them off by default, ports no rule that needs a process other than git and leaves such a rule to a check a project declares, and besides git only `nuc gate` starts a process, the resolved program of a declared check

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** which rules of the template's checks `nuc` ports, the rule IDs it knows, the rules `shell/sed-in-place` and `shell/grep-q-pipefail` and their entry in the list `nuc` carries, the processes `src/shell/` spawns, `unsafe` and foreign functions in `src/`, and the cases `tests/tables.cases` lists as not ported
- **Supersedes:** [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md)

## Context

This ADR carries the decision of ARCH-rules-git-gate-runs-bash, with four changes:

- **Two rules ported.** The out of scope of that ADR left the two rules of `check-shell.sh` that
  read text, `sed -i` and the pipe into `grep -q`, waiting on a key. Clause 1 ports them now, as
  `shell/sed-in-place` and `shell/grep-q-pipefail`.
- **The template's bash.** Clause 2 had the template keep the rules left to the bash in its bash.
  No release from the floor, v0.16.0, on ships `scripts/check-shell.sh`, the bash that decided them.
  A project that wants them declares a check of its own.
- **The runner.** Clause 6 let `src/shell/gate.rs` start bash for each line of
  `scripts/check-all.sh` it does not run in-process. No tree from the floor on carries that runner
  (API-floor-at-v0-16-0 §1), and `src/shell/gate.rs` starts only the programs of declared checks.
- **The citations.** Clause 6 cited SEC-gate-judges-in-ci §3 and clause 4
  TEST-template-tables-copied. Both are superseded. This ADR cites
  SEC-gate-jobs-split-declared-checks §3 and TEST-copied-tables-record-the-bash in their place.

Template release v0.15.0 removed `scripts/check-shell.sh`, and `nuc` ported none of its checks
beyond the mode (hivevm/nuc-tools#218). A derived project that adds `sed -i` to a script of its own
passes every gate on Linux. BSD sed on macOS reads the next word as a suffix, so the script fails
there, in a workflow that is no gate. A pipe into `grep -q` under `pipefail` fails at random under
load: grep exits at its first match, and a producer that writes on dies of SIGPIPE.

The bash of v0.14.5 decided both by text. `nuc` reads text in-process with git alone, so the two
rules need no process. `shell/root` and `shell/bash-floor` run a project's scripts, under a
stand-in root and a stand-in bash version. Their decision needs bash, which only `nuc gate` may
start, and only as a check `nuc.toml` declares (Q-7). The releases from the floor on still ship
`.agents/lib/root.sh` and `.agents/lib/bash.sh`, the library the two rules ask a script to use. No
release ships the check that holds a script to it.

The maintainer decided on 2026-12-28 to port the two text rules off by default, and to drop the two
that run scripts. They run from the entry `Script modes`, which runs `shell/mode`. A pipe into
`grep -q` fails only in a script that sets `pipefail`.

The rest of this section is the context of ARCH-rules-git-gate-runs-bash, as it stood.

The strategy ports the template's bash scripts one by one, each proved by the parity harness
(*Strategy*, Q-2). The constraints name the git CLI as the runtime dependency of `nuc`. They name
bash and the programs of the declared checks for `nuc gate` alone (*Constraints*).

Q-7 forbids every command of `nuc` but `nuc gate` to execute repository content. `nuc gate` runs
the list of the runner the tree carries (G-11). It executes the scripts of that list it does not
run in-process, and the checks `nuc.toml` declares (SEC-gate-judges-in-ci). Q-4 asks the suite to
pass with no bash on the `PATH` of the process under test. It makes one exception: the tests of the
scripts `nuc gate` runs as bash.

From template release v0.10.0, `scripts/check-shell.sh` keys three rules. `shell/mode` reads the
mode of each script in git's index. `shell/bash-floor` runs each script that sources the bash floor
under a stand-in version of 3.2 and expects it to stop with its name. `shell/root` runs each script
with a stand-in root and options and reads what it prints. The same script runs ShellCheck, an
external tool, over every script, and refuses `sed -i` and a pipe into `grep -q`, without a key.
What the two run-based rules decide is how a script behaves when bash runs it. No reading of its
text gives that in every case. A script may source the floor through another file, or set its root
in a function of its own. A reader of `nuc`'s rule list who finds `shell/mode` and not its two
siblings would take the gap for unfinished work.

The choice to leave these rules to the bash was made before `nuc gate`. It still holds, since a
script that `nuc gate` runs whole as bash ports no rule. Three statements of this record's first
form no longer do:

- its *Context* said that `nuc` spawns no process but git;
- its *Enforcement* said that the one place `src/` starts a process is the spawn of git;
- its rejected alternative of running the scripts from `nuc` weighed against Q-7 and Q-4 as they
  stood before G-11.

So this ADR keeps the decision unchanged and adds the one exception that `nuc gate` makes.

## Decision

We will port each bash rule that reads text, and leave each that needs another process than git to
a declared check.

1. **Ported.** `nuc` ports `shell/sed-in-place` and `shell/grep-q-pipefail`. Each is off until the
   `rules` of `nuc.toml` name it, and decides a tree of every release `nuc` decides.
   - Each reads the files git lists, tracked or new and not ignored, whose path ends in `.sh`, and
     the files under `.githooks/` but its blob lists. It leaves out a file `.githooks/nuc.blobs`
     pins.
   - Neither reads a line whose first character after its indentation is `#`.
   - A finding stands at `file:line`, with the reason `flag` for `shell/sed-in-place` and `pipe`
     for `shell/grep-q-pipefail`. Its message names the portable form.
2. **`shell/sed-in-place`.** A line fails where `sed` stands at its start or after one of `;`,
   `&`, `|`, `(`, a backtick, or a blank. After it come option words `-<letters>`, and among them
   one that ends in `i` and is followed by a blank or the line's end, or `--in-place`.
   - `sed -i 's/a/b/' f`, `sed -i '' 's/a/b/' f`, and `sed -Ei 's/a/b/' f` fail.
   - `sed -i.bak 's/a/b/' f` passes: GNU and BSD sed both read the suffix there.
   - The rule reads text, as the bash did. A flag after a script passes, as in
     `sed -e s/a/b/ -i f`, and a `sed -i` inside a string fails.
3. **`shell/grep-q-pipefail`.** A line fails where a single `|`, not `||`, is followed by `grep`
   and option words `-<letters>`. Among them is `--quiet`, `--silent`, or one that starts with `-`,
   letters, and a `q`, as `-q`, `-Fq`, and `-qE` do.
   - Only a file that sets `pipefail` is read: one with a line that holds `pipefail` before any
     `#`. In any other file a pipe has grep's status, and the pipe is safe.
   - The test errs toward reading the file. `${#a[@]}; set -o pipefail` holds `pipefail` before
     its `#` and is read. So is a file with `set +o pipefail` alone, which turns it off.
   - A file whose `pipefail` comes from a library it sources is not read. The bash of v0.14.5 read
     every file but one for `sh` without `pipefail`.
4. **Not ported.** `nuc` must not port `shell/bash-floor` and `shell/root`, which run the project's
   scripts. It must not port ShellCheck, which runs a tool beside git. A rule of a later release
   that needs such a process joins them.
5. **Unknown to `nuc`.** A rule not ported has no rule ID in `nuc`.
   - `nuc` must refuse a `nuc.toml` that lists one as naming an unknown rule
     ([API-toml-rules-and-hooks](API-toml-rules-and-hooks.md)).
   - A project that wants such a rule declares a check in `nuc.toml` that runs it, as
     SEC-gate-jobs-split-declared-checks §3 decides.
6. **No approximation.** `nuc` must not read a script's text in place of running it, under the name
   of a rule not ported or another. Such a reading can decide otherwise than running the script.
7. **The tables.** Each copied case of a rule not ported must stand in `tests/tables.cases` as not
   ported. Its reason names this ADR (TEST-copied-tables-record-the-bash).
8. **Git alone for every port.** Where `nuc` decides a rule it ports, it decides it in-process.
   The shell then starts no process but git, and only `src/shell/git.rs` starts git.
9. **The one exception.** The shell module of `nuc gate`, `src/shell/gate.rs`, is the one other
   place in `src/` that starts a process. It starts the program of each check `nuc.toml` declares,
   and no other. It must start only a program it resolved, as clause 3 of
   SEC-gate-jobs-split-declared-checks decides.
10. **No foreign function.** No module of `src/` may use `unsafe` or declare an `extern` block.
    A foreign `system`, `execve`, or `posix_spawn` would start a process past clauses 8 and 9.
11. **The gate.** The two rules of clause 1 run from the entry `Script modes` of the list `nuc`
    carries, beside `shell/mode`. The entry runs each of its rules that `nuc.toml` turns on. Where
    `nuc.toml` leaves all three off, the entry is shown as skipped.

**Out of scope:**

- which checks a project declares in place of a rule not ported;
- the files `shell/mode` reads, which API-shell-mode-holds-adapter-scripts decides;
- what `nuc gate` executes, and the environment and the output of each process it starts, which
  SEC-gate-jobs-split-declared-checks decides.

## Latitude

- Whether a project turns each rule of clause 1 on. It needs no ADR of the project's own.
- Whether a project declares a check for a rule not ported, such as ShellCheck. It needs no ADR of
  the project's own.

## Alternatives considered

- **Port `shell/root` and `shell/bash-floor` into `nuc gate`** — the gate may start bash. But it
  would decide a rule in `nuc` by running a script, which `nuc check` cannot do under Q-7, and the
  rule would decide differently in the two commands.
- **Drop the two text rules as well** — no new rule. But `sed -i` and a pipe into `grep -q` then
  pass every gate, and a project finds them only on macOS or under load (#218).
- **The two rules on by default** — every project held. But a project with such a line turns red by
  an update of `nuc` alone (Q-6).
- **A new entry `Shell lint` for the two rules** — the bash's own name. But one more label for the
  gate jobs to count, and `Script modes` already runs the one shell rule.
- **Read every bash script, as the bash of v0.14.5 did** — it catches a `pipefail` set by a
  sourced library. But it fails a pipe that is safe in every script that sets no `pipefail`, and
  the maintainer chose on 2026-12-28 to fail only where the script sets it.
- **Running the scripts from `nuc` for every rule, as the bash does** — parity by construction.
  Every command that decides such a rule would execute repository content and need bash. Q-7 allows
  that for `nuc gate` alone, and Q-4 for the scripts `nuc gate` runs as bash.
- **A static approximation** — read a script for the line that sources the floor and for a call of
  `enter_root`, run nothing. It would decide otherwise than the bash where a script sources the
  floor through another file, or sets its root by its own means (Q-2). A finding of `nuc`
  would then be one the bash does not report.
- **ShellCheck spawned from a rule of `nuc`** — one tool for the whole check, but a process beside
  git that no rule of `nuc` may start. Its findings move with its version, which `nuc` does not pin.
  A project may still declare `shellcheck` as a check in `nuc.toml`. That runs it as a check, not as
  a port.
- **Leaving the gap unrecorded** — nothing to write, but a later session would port the rules,
  taking the gap for unfinished work.
- **The exception and this decision in SEC-gate-jobs-split-declared-checks** — one record less. But
  that ADR decides what `nuc gate` executes and how. Which rules `nuc` ports is a decision of its
  own.

## Sources / Prior art

- hivevm/nuc-tools#218, and the maintainer's answers of 2026-12-28.
- The template's `scripts/check-shell.sh` at v0.12.0, the patterns `IN_PLACE` and `QUIET_PIPE` and
  the sparing of a script for `sh`, as the tag `template-v0.12.0` of this repository holds it.
- The template's `scripts/check-shell.sh` at v0.10.0 and v0.11.0, and its
  `scripts/fixtures/check-shell.txt`, whose header says which cases run a script.
- The template's trees at v0.16.0 and v0.17.0, which ship `.agents/lib/root.sh` and
  `.agents/lib/bash.sh` and no `scripts/check-shell.sh`.
- GNU sed, *Command-Line Options*, `-i[SUFFIX]` —
  <https://www.gnu.org/software/sed/manual/sed.html#Command_002dLine-Options>.
- The specification: *Strategy*, *Constraints*, G-11, Q-2, Q-4, Q-6, and Q-7.

## Consequences

- Positive: each rule `nuc` ports decides with git alone (Q-2, Q-7). A reader sees why the two
  run-based rules are missing, and what a project does for them.
- Positive: a project gets the two text rules of the bash back by naming them in `nuc.toml`.
- Positive: the record names the one place besides git where `src/` starts a process, and a test
  holds it.
- Negative / trade-offs: a project that wants `shell/root` or `shell/bash-floor` writes and keeps a
  check of its own, as it does for ShellCheck.
- Negative: a script whose `pipefail` comes from a sourced library passes `shell/grep-q-pipefail`.
  So does a library sourced into a script that sets `pipefail`, where the library sets none
  itself: it is not read.
- Negative: the two rules read text, as the bash did. They flag the words of a string and miss a
  flag after a script, and a pipe split over two lines.
- Negative: the structural test reads the gate's shell module as text. It accepts a start only of
  a name bound to what `resolve` returned.
- Follow-ups: whether a later template release ships the two rules turned on.

## Enforcement

- `tests/contract.rs` checks that `nuc` refuses a `nuc.toml` listing `shell/bash-floor` or
  `shell/root` as naming an unknown rule (clause 5). It cites this ADR with a `Verifies:` marker.
- The unit tests of the two rules cite this ADR with a `Verifies:` marker. They hold each case of
  clauses 2 and 3, a comment line, a pinned file, and a tree whose `nuc.toml` does not name a rule.
  Among them, a bash script without `pipefail` and with a pipe into `grep -q` passes, and the same
  script with `set -euo pipefail` fails.
- The structural test `the_processes_src_starts_are_git_and_the_one_nuc_gate_resolves` of
  `tests/functional_core.rs` checks clauses 8 and 9:
  - only `src/shell/git.rs` and `src/shell/gate.rs` name `std::process::Command`;
  - `src/shell/git.rs` starts git alone;
  - `src/shell/gate.rs` starts only a name its function binds once to what `resolve` returned for
    the program of a declared check, and no shell's command option.
- The structural test `tests/functional_core.rs` refuses the word `unsafe` and the word `extern` in
  the code of every file of `src/` (clause 10).
- `tests/functional_core.rs` cites this ADR with a `Verifies:` marker.
- `Cargo.toml` sets the lint `unsafe_code` to `forbid`, so the compiler refuses `unsafe` as well
  (clause 10).
- `tests/tables.rs` checks that each case of `shell/bash-floor` and `shell/root` stands in
  `tests/tables.cases` as not ported (clause 7). It carries the `Verifies:` marker of
  TEST-copied-tables-record-the-bash, and cites this ADR in prose alone, as the reasons in
  `tests/tables.cases` do.
