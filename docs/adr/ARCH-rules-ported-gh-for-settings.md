# ARCH-rules-ported-gh-for-settings: `nuc` ports the shell rules that read text, `shell/sed-in-place` and `shell/grep-q-pipefail` off by default, leaves each rule that needs a process other than git to a check a project declares, and besides git starts only the resolved program of a declared check in `nuc gate` and `gh` for `nuc sense repo-settings`

- **Status:** 🟡 proposed
- **Date:** 2026-12-30
- **Deciders:** Markus Brigl
- **Applies to:** which rules of the template's checks `nuc` ports, the rule IDs it knows, the rules `shell/sed-in-place` and `shell/grep-q-pipefail` and their entry in the list `nuc` carries, the processes `src/shell/` spawns, the shell module `src/shell/gh.rs` that starts `gh`, `unsafe` and foreign functions in `src/`, and the cases `tests/tables.cases` lists as not ported
- **Supersedes:** [ARCH-rules-ported-or-declared](ARCH-rules-ported-or-declared.md)

## Context

`nuc` ported the template's bash scripts one by one (*Strategy*). The constraints name the git CLI
as the runtime dependency of `nuc`, and the programs of the declared checks for `nuc gate` alone
(*Constraints*). Q-7 forbids every command of `nuc` but `nuc gate` to execute repository content.
`nuc gate` executes only the checks `nuc.toml` declares, each spawned directly (G-11,
SEC-checks-and-gh-spawned-directly). Q-4 asks the suite to pass with no bash on the `PATH` of the
process under test, but for the tests of the checks `nuc.toml` declares.

From template release v0.10.0, the template's `scripts/check-shell.sh` keyed three rules.
`shell/mode` reads the mode of each script in git's index. `shell/bash-floor` runs each script that
sources the bash floor under a stand-in version of 3.2 and expects it to stop with its name.
`shell/root` runs each script with a stand-in root and options and reads what it prints. The same
script ran ShellCheck, an external tool, over every script. It refused `sed -i` and a pipe into
`grep -q`, without a key.

What the two run-based rules decide is how a script behaves when bash runs it. No reading of its
text gives that in every case. A script may source the floor through another file, or set its root
in a function of its own. Their decision needs bash, which only `nuc gate` may start, and only as a
check `nuc.toml` declares (Q-7). A reader of `nuc`'s rule list who finds `shell/mode` and not its
two siblings would take the gap for unfinished work.

Template release v0.15.0 removed `scripts/check-shell.sh`, and no release from the floor v0.16.0
on ships it (API-floor-at-v0-16-0). `nuc` had ported none of its checks beyond the mode
(hivevm/nuc-tools#218). A derived project that adds `sed -i` to a script of its own passes every
gate on Linux. BSD sed on macOS reads the next word as a suffix, so the script fails there, in a
workflow that is no gate. A pipe into `grep -q` under `pipefail` fails at random under load: grep
exits at its first match, and a producer that writes on dies of SIGPIPE.

The bash of v0.14.5 decided both by text. `nuc` reads text in-process with git alone, so the two
rules need no process. The releases from the floor on still ship `.agents/lib/root.sh` and
`.agents/lib/bash.sh`, the library the two run-based rules ask a script to use. No release ships
the check that holds a script to it.

The maintainer decided on 2026-12-28 to port the two text rules off by default, and to drop the two
that run scripts. They run from the entry `Script modes`, which runs `shell/mode`. A pipe into
`grep -q` fails only in a script that sets `pipefail`.

Template release v0.18.0 still ships the sensor of the repository settings, which asks the host
through `gh` (nuc-tools#288). Every project on `nuc.toml` carries it. The template's
NUC-template-bash-moves-into-nuc asks for a command of `nuc` in its place. No reading of the tree
gives the host's settings, so the port needs a process beside git. The maintainer decided on
2026-12-30 that `nuc` starts `gh` for this sensor alone. It runs on a maintainer's instruction, and
no gate, hook, or CI job runs it. `nuc` itself then speaks no HTTP and holds no token.

## Decision

We will port each bash rule that reads text, and start no process but git, the program of a
declared check, and `gh`.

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
     (API-toml-minimum-rules-workflows).
   - A project that wants such a rule declares a check in `nuc.toml` that runs it, as
     SEC-checks-and-gh-spawned-directly §3 decides.
6. **No approximation.** `nuc` must not read a script's text in place of running it, under the name
   of a rule not ported or another. Such a reading can decide otherwise than running the script.
7. **The tables.** Each copied case of a rule not ported must stand in `tests/tables.cases` as not
   ported. Its reason names this ADR (TEST-copied-tables-record-the-bash).
8. **Git alone for every port.** Where `nuc` decides a rule it ports, it decides it in-process.
   The shell then starts no process but git, and only `src/shell/git.rs` starts git.
9. **The one exception.** The shell module of `nuc gate`, `src/shell/gate.rs`, is the one other
   place in `src/` that starts a process. It starts the program of each check `nuc.toml` declares,
   and no other. It must start only a program it resolved, as clause 3 of
   SEC-checks-and-gh-spawned-directly decides.
10. **No foreign function.** No module of `src/` may use `unsafe` or declare an `extern` block. A
    foreign `system`, `execve`, or `posix_spawn` would start a process past clauses 8, 9, and 12.
11. **The gate.** The two rules of clause 1 run from the entry `Script modes` of the list `nuc`
    carries, beside `shell/mode`. The entry runs each of its rules that `nuc.toml` turns on. Where
    `nuc.toml` leaves all three off, the entry is shown as skipped.
12. **The host's settings.** The shell module `src/shell/gh.rs` is the one place in `src/` besides
    clauses 8 and 9 that starts a process. It starts `gh` alone, for `nuc sense repo-settings`
    alone.
    - SEC-checks-and-gh-spawned-directly decides how it finds `gh`, and what of the environment
      reaches it.
    - No rule, hook, or list `nuc` carries runs the sensor, so no check starts `gh`.

**Out of scope:**

- which checks a project declares in place of a rule not ported;
- the files `shell/mode` reads, which API-shell-mode-holds-adapter-scripts decides;
- what `nuc gate` executes, and the environment and the output of each process it starts, which
  SEC-checks-and-gh-spawned-directly decides;
- what `nuc sense repo-settings` asks `gh` and reports, which API-sensors-ported-settings-through-gh
  decides.

## Latitude

- Whether a project turns each rule of clause 1 on. It needs no ADR of the project's own.
- Whether a project declares a check for a rule not ported, such as ShellCheck. It needs no ADR of
  the project's own.

## Alternatives considered

- **Leave the rules that need a process to the template's bash** — what this record first decided,
  on 2026-12-14, before the floor. The template kept such rules in its bash, and `nuc gate` started
  bash for each line of the runner `scripts/check-all.sh` it did not run in-process. The text rules
  waited on a key. No release from the floor on ships that bash or that runner, so a project
  declares a check of its own, and the gate starts only the programs of declared checks.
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
  sourced library. But it fails a pipe that is safe in every script that sets no `pipefail`. The
  maintainer chose on 2026-12-28 to fail only where the script sets it.
- **Running the scripts from `nuc` for every rule, as the bash did** — parity by construction.
  Every command that decides such a rule would execute repository content and need bash. Q-7 allows
  that for `nuc gate` alone, and Q-4 for the checks `nuc.toml` declares.
- **A static approximation** — read a script for the line that sources the floor and for a call of
  `enter_root`, run nothing. It would decide otherwise than running the script where a script
  sources the floor through another file, or sets its root by its own means (Q-2). A finding of
  `nuc` would then be one the bash did not report.
- **ShellCheck spawned from a rule of `nuc`** — one tool for the whole check, but a process beside
  git that no rule of `nuc` may start. Its findings move with its version, which `nuc` does not pin.
  A project may still declare `shellcheck` as a check in `nuc.toml`. That runs it as a check, not as
  a port.
- **Leaving the gap unrecorded** — nothing to write, but a later session would port the rules,
  taking the gap for unfinished work.
- **Keep the repository settings sensor in the template's bash** — what this record decided up to
  0.16.6. No process beside git, but every project keeps bash and the library for one sensor, and
  the template can add no command in its place (NUC-template-bash-moves-into-nuc).
- **`nuc` speaks HTTPS to the host itself** — no second program. But `nuc` would need an HTTP and
  TLS crate and would hold the token, against the web flow of `gh` (NUC-main-only-via-pr §3).
- **`nuc` reads the host's answers from files a skill writes with `gh`** — no process at all. But
  the command's interface would differ from the script's, which
  NUC-template-bash-moves-into-nuc §2 keeps, and a session would run two steps for one report.
- **`gh` for every command that asks the host** — one rule for the host. But only this sensor asks
  it now, and each further one is a decision of its own.
- **The exception and this decision in SEC-checks-and-gh-spawned-directly** — one record less. But
  that ADR decides what `nuc gate` executes and how. Which rules `nuc` ports is a decision of its
  own.

## Sources / Prior art

- hivevm/nuc-tools#218, and the maintainer's answers of 2026-12-28.
- hivevm/nuc-tools#288 with the template's comment of 2026-12-30, and the maintainer's answers of
  that day.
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
- Negative: `nuc` starts a second program beside git, and reaches the network through it, for one
  sensor a maintainer runs by hand. A project without `gh` gets exit 2 from that sensor alone.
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
  `tests/functional_core.rs` checks clauses 8, 9, and 12:
  - only `src/shell/git.rs`, `src/shell/gate.rs`, and `src/shell/gh.rs` name
    `std::process::Command`;
  - `src/shell/git.rs` starts git alone;
  - `src/shell/gate.rs` starts only a name its function binds once to what `resolve` returned for
    the program of a declared check, and no shell's command option;
  - `src/shell/gh.rs` starts only a name it binds once to what it resolved for `gh`.
- The structural test `tests/functional_core.rs` refuses the word `unsafe` and the word `extern` in
  the code of every file of `src/` (clause 10).
- `tests/functional_core.rs` cites this ADR with a `Verifies:` marker.
- `Cargo.toml` sets the lint `unsafe_code` to `forbid`, so the compiler refuses `unsafe` as well
  (clause 10).
- `tests/tables.rs` checks that each case of `shell/bash-floor` and `shell/root` stands in
  `tests/tables.cases` as not ported (clause 7). It carries the `Verifies:` marker of
  TEST-copied-tables-record-the-bash, and cites this ADR in prose alone, as the reasons in
  `tests/tables.cases` do.
