# ARCH-rules-git-gate-runs-bash: `nuc` ports no bash rule whose decision needs a process other than git and leaves such a rule to the bash; besides git, `nuc gate` alone starts bash and the declared checks' programs

- **Status:** 🟢 accepted
- **Date:** 2026-12-14
- **Deciders:** Markus Brigl
- **Applies to:** which rules of the template's checks `nuc` ports, the rule IDs it knows, the processes `src/shell/` spawns, `unsafe` and foreign functions in `src/`, and the cases `tests/tables.cases` lists as not ported
- **Supersedes:** [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md)

## Context

The strategy ports the template's bash scripts one by one, each proved by the parity harness
(*Strategy*, Q-2). The constraints name the git CLI as the runtime dependency of `nuc`. They name
bash and the programs of the declared checks for `nuc gate` alone (*Constraints*).

Q-7 forbids every command of `nuc` but `nuc gate` to execute repository content. `nuc gate` runs
the list of the runner the tree carries (G-11). It executes the scripts of that list it does not
run in-process, and the checks `nuc.toml` declares
([SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md)). Q-4 asks the suite to pass
with no bash on the `PATH` of the process under test. It makes one exception: the tests of the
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

[ARCH-rules-need-only-git](ARCH-rules-need-only-git.md) decided this before `nuc gate`. Its
decision still holds, since a script that `nuc gate` runs whole as bash ports no rule. Three of its
statements no longer do:

- its *Context* says that `nuc` spawns no process but git;
- its *Enforcement* says that the one place `src/` starts a process is the spawn of git;
- its rejected alternative of running the scripts from `nuc` weighs against Q-7 and Q-4 as they
  stood before G-11.

An accepted ADR changes only by a successor
([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)). This
ADR restates its decision unchanged and adds the one exception that `nuc gate` makes.

## Decision

We will port no bash rule whose decision needs a process other than git, and leave each such rule
to the bash.

1. **Not ported.** `nuc` must not port `shell/bash-floor` and `shell/root`, which run the project's
   scripts. It must not port ShellCheck, which runs a tool beside git. A rule of a later release
   that needs such a process joins them.
2. **Unknown to `nuc`.** A rule left to the bash has no rule ID in `nuc`.
   - `nuc` must refuse a `nuc.toml` that lists one as naming an unknown rule
     ([API-version-coupling-hook-defaults](API-version-coupling-hook-defaults.md)).
   - The template keeps such rules in its bash, beside the checks it switches to `nuc`.
3. **No approximation.** `nuc` must not read a script's text in place of running it, under the bash
   rule's name or another. Such a reading can decide otherwise than the bash (Q-2).
4. **The tables.** Each case of a rule left to the bash must stand in `tests/tables.cases` as not
   ported. Its reason names this ADR ([TEST-template-table-cases](TEST-template-table-cases.md)).
5. **Git alone for every port.** Where `nuc` decides a rule it ports, it decides it in-process.
   The shell then starts no process but git, and only `src/shell/git.rs` starts git.
6. **The one exception.** The shell module of `nuc gate`, `src/shell/gate.rs`, is the one other
   place in `src/` that starts a process. It may start two kinds of program:
   - bash, for each line of `scripts/check-all.sh` that `nuc gate` does not run in-process;
   - the program of each check `nuc.toml` declares.

   It must start only a program it resolved, as
   [SEC-gate-runs-declared-commands §3](SEC-gate-runs-declared-commands.md) decides. A script that
   `nuc gate` runs whole as bash ports no rule, so the bash keeps deciding it.
7. **No foreign function.** No module of `src/` may use `unsafe` or declare an `extern` block.
   A foreign `system`, `execve`, or `posix_spawn` would start a process past clauses 5 and 6.

**Out of scope:**

- the rules of `check-shell.sh` that read text only, `sed -i` and the pipe into `grep -q`, which
  carry no key and wait on one;
- which checks the template switches to `nuc`;
- the checks of the project's own, which run in its bash;
- what `nuc gate` executes, and the environment and the output of each process it starts, which
  [SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md) decides.

## Latitude

None.

## Alternatives considered

- **Running the scripts from `nuc` for every rule, as the bash does** — parity by construction.
  Every command that decides such a rule would execute repository content and need bash. Q-7 allows
  that for `nuc gate` alone, and Q-4 for the scripts `nuc gate` runs as bash.
- **Porting the run-based rules into `nuc gate`** — the gate already starts bash. It would still
  decide the rule in `nuc` by running a script, which `nuc check` cannot do under Q-7. The rule
  would then decide differently in the two commands.
- **A static approximation** — read a script for the line that sources the floor and for a call of
  `enter_root`, run nothing. It would decide otherwise than the bash where a script sources the
  floor through another file, or sets its root by its own means (Q-2). A finding of `nuc`
  would then be one the bash does not report.
- **ShellCheck spawned from a rule of `nuc`** — one tool for the whole check, but a process beside
  git that no rule of `nuc` may start. Its findings move with its version, which `nuc` does not pin.
  A project may still declare `shellcheck` as a check in `nuc.toml`
  ([SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md)). That runs it as a
  check, not as a port.
- **Leaving the gap unrecorded** — nothing to write, but a later session would port the rules,
  taking the gap for unfinished work.
- **A note in the text of SEC-gate-runs-declared-commands, this decision's old record left as it
  stands** — no new record. But the old record would keep its false *Context* and *Enforcement*,
  and nothing in it would point to the exception. The record has no way to narrow an accepted
  project ADR.
- **SEC-gate-runs-declared-commands superseding the old record itself** — one record less. But that
  ADR decides what `nuc gate` executes and how. Which rules `nuc` ports is a decision of its own.

## Sources / Prior art

- The template's `scripts/check-shell.sh` at v0.10.0 and v0.11.0, and its
  `scripts/fixtures/check-shell.txt`, whose header says which cases run a script.
- The specification: *Strategy*, *Constraints*, G-11, Q-2, Q-4, and Q-7.
- [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md), whose decision this ADR restates.

## Consequences

- Positive: each rule `nuc` ports decides with git alone, as the bash does (Q-2, Q-7). A reader sees
  why the two rules are missing.
- Positive: the record names the one place besides git where `src/` starts a process, and a test
  holds it.
- Negative / trade-offs: the template cannot drop its `check-shell.sh`, and keeps bash for it on
  every platform where those rules run. A project that wants every check from `nuc` gets the shell
  rules only from the bash, `nuc gate` among the ways to run it.
- Negative: the structural test reads the gate's shell module as text. It accepts a start only of
  a name bound to what `resolve` returned.
- Follow-ups: the text rules of `check-shell.sh`, once the template keys them.

## Enforcement

- `tests/contract.rs` checks that `nuc` refuses a `nuc.toml` listing `shell/bash-floor` or
  `shell/root` as naming an unknown rule (clause 2).
- The structural test `tests/functional_core.rs` checks clauses 5 and 6:
  - only `src/shell/git.rs` and `src/shell/gate.rs` name `std::process::Command`;
  - `src/shell/git.rs` starts git alone;
  - `src/shell/gate.rs` starts only a name its function binds once to what `resolve` returned.
- The structural test `tests/functional_core.rs` refuses the word `unsafe` and the word `extern`
  in the code of every file of `src/` (clause 7). It cites this ADR before its acceptance, since
  no other ADR states the clause.
- `Cargo.toml` sets the lint `unsafe_code` to `forbid`, so the compiler refuses `unsafe` as well
  (clause 7).
- `tests/tables.rs` checks that each case of `shell/bash-floor` and `shell/root` stands in
  `tests/tables.cases` as not ported (clause 4).
- `tests/contract.rs` and `tests/functional_core.rs` cite this ADR with a `Verifies:` marker from
  its acceptance on. Until then, they cite [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md).
- `tests/tables.rs` carries the `Verifies:` marker of
  [TEST-template-tables-alone](TEST-template-tables-alone.md). It cites the record of this
  decision in prose alone, as the reasons in `tests/tables.cases` do.
