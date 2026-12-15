# Spec: `nuc gate` runs the local gate without bash for what `nuc` ports

## Problem

A contributor commits and pushes through the git hooks, which are the shims of `nuc`. Where `nuc
hook` answers that a check runs, the shim runs the template's bash check runner, or its bash
documentation check on every commit off `main`. Both need bash 4.4. On macOS outside the Dev
Container, the contributor installs a current bash before the first commit, although `nuc` already
ports most of what the runner runs. The runner also runs the template's self-tests of every script
`nuc` ports, on every push of every project. These test the template, not the project.

## Solution

The hooks run `nuc gate`. It runs the list of the check runner, in the same order and with the same
options. It runs each script `nuc` ports in-process, as `nuc check` rules or a `nuc sense` sensor,
and leaves the self-test of that script to CI. It runs every other script of the list as bash, and
the checks the project declares in the configuration file of `nuc` as commands with arguments,
without a shell. A project whose list holds only ported scripts and declared commands commits and
pushes on macOS without bash. CI keeps running each script as a step of its own, so nothing a hook
skips goes unchecked before `main`.

## Existing behaviour

The check runner is a bash script, and its self-test pins its behaviour:

- Changed mode: a self-test runs only where its inputs line names a path the branch changed
  against the merge base with the remote's `main`, else the local one, untracked files included. A
  self-test without the line, or naming a path that does not exist, runs. Everything runs on
  `main` or without a merge base.
- Verbose mode: every check shows all it printed.
- Without it, a passing check shows its last line and each line that says it skipped something. A
  sensor shows its first line and how many more it has. A failing one shows everything. These
  lines and the summary stand on the standard output, the list of failed checks on the standard
  error.
- Each label carries the whole seconds it ran. The run names the slowest check and its own time,
  then that all checks passed, or which failed.
- Job control: as many checks at once as the machine has processors, or as the runner's job
  variable says; 1 runs them one after another. The output follows the order of the list.
- The lock: one run per user and machine, by default a directory under the system's temporary
  directory, or where the runner's lock variable names. A second run waits and says so. A lock
  whose run has ended is taken over. A run started beneath the holder inherits the holder's
  variable and takes no lock.
- Exit codes: 0 when every check passes, 1 when one fails, 2 on an unknown argument or a job count
  that is no number from 1 up.
- Lines marked as run on instruction name scripts that run only on a human's instruction, and
  lines marked as no gate name workflows that publish. Neither runs; the rule `docs/check-lists`
  reads both.

What must stay:

- The shims' answers, keys, and refusals, which the scenario harness of the hooks pins.
- The rule of the three lists: the runner's list, the jobs of the checks workflow, and the
  required checks of the contributing guide. `nuc gate` reads the runner's list and adds no list
  of scripts.
- CI: each script stays a step of its own, every self-test included.
- Every command of `nuc` other than `nuc gate` executes nothing but git. The canary tests of Q-7
  pin it.

How the switch reaches a project: a release of `nuc` brings `nuc gate`, a release of the shims
runs it, and a project moves its hooks to those shims. This repository switches its hooks first,
after the release, and CI stays as it is.

## Goals served

- A new goal of the specification, drafted by ticket 03: when a hook runs the checks, `nuc gate`
  runs the runner's list and passes or fails as the runner of the carried release does.
- G-2: the hooks hand over to `nuc`, now for the checks as well.
- Q-1: a `run` line it cannot read, and a check that cannot run, fail the run.
- Q-2: the parity harness compares `nuc gate` with the runner, by exit code and by each check's
  result.
- Q-4: on macOS and Windows, the hook needs bash only for a script `nuc` does not port.
- Q-7: the specification's change names `nuc gate` as the one command that executes, without a
  shell; every other command keeps executing nothing.

The Problem of the specification names two costs this work lowers: the checks are not portable,
and every project pays for the template's own tests.

## User stories

1. As a contributor on macOS outside the Dev Container, I want to commit and push without
   installing bash, so that the first commit needs only git and `nuc`.
2. As a contributor, I want the local gate to run the same checks in the same order with the same
   options as the runner, so that a green push still predicts a green pull request.
3. As a contributor, I want the local gate to skip the template's self-tests of the scripts `nuc`
   ports, and name CI as the place that runs them, so that my push waits only on what tests my
   project.
4. As a maintainer, I want to declare my project's own checks in the configuration file of `nuc`
   as commands with
   arguments, so that they run without a shell and without bash.
5. As a maintainer, I want a rule to fail where a declared check has no step in CI, so that no
   check runs in the local gate and nowhere else.
6. As a maintainer, I want `nuc gate` to run a ported check in-process only where the configuration
   file turns on every rule of it, so that an update of `nuc` alone turns no check on (Q-6).
7. As a contributor with two sessions, I want a second run of the gate to wait for the first, so
   that two runs at once do not overload the machine until timed tests fail.
8. As a contributor, I want `--changed` to skip a self-test whose inputs the branch left alone, as
   the runner does, so that a push after a small change stays quick.
9. As a reviewer, I want `--verbose` to show all each check printed, so that I read the run in
   full.
10. As a maintainer, I want the parity harness to hold `nuc gate` to the runner of each template
    release, so that the switch changes no verdict of the local gate.
11. As a maintainer, I want every command of `nuc` other than `nuc gate` to keep executing nothing,
    so that the boundary of Q-7 stays where it was for `nuc check`, `nuc hook`, `nuc sense`, and
    `nuc upgrade`.

## Implementation decisions

- **The command.** `nuc gate [--changed] [--verbose] [--only <label>]` is a new subcommand. Its core
  decides the plan of a run: the checks, how each runs, and which are skipped. Its shell reads the
  list and the inputs, spawns the processes, holds the lock, and prints. It follows the shape of
  ARCH-rules-hooks-and-command-plans: a core that returns a plan, the effects in the shell.
- **The list.** The `run` lines of the runner, read as the rule `docs/check-lists` reads them, plus
  the declared checks (API-gate-runs-check-all-list §1).
- **The mapping.** Each script of the list maps to how `nuc gate` runs it: in-process as `nuc
  check` rules or a `nuc sense` sensor, as bash, or not at all where its self-test goes to CI. The
  table `PORTED` of `src/gate.rs`, which ticket 02 built, names each script run in-process. In
  short:
  - in-process: the documentation, traceability, Dev Container, and hook-pin checks, and the
    eight sensors that need only git;
  - their self-tests, and those of the runner and of the readiness and drop scripts, go to CI;
  - as bash: the shell lint, the map script's self-test, the self-tests of the four sensors run on
    instruction, the self-test of the git hooks, and every check and self-test of this repository's
    own.
- **A check in-process.** It runs in-process only where the configuration file turns on every rule
  its bash script of the carried release has. A sensor needs no rule; it runs in-process where `nuc
  sense` ports it with the line's arguments. Either runs in-process only where the tree's script is
  the template's of the carried release, by its blob, which `nuc` carries per release, and so is
  each library under `scripts/lib/` that script sources. A script the project changed, or one whose
  library it changed, runs as bash, and its self-test with it. A README without a release line
  places only the documentation check, whose rule reports the line. Where `nuc check` or `nuc sense`
  cannot place the release of the tree, such as one before v0.11.0, the script runs as bash, and its
  self-test with it. Every other refusal, such as an unreadable configuration file, fails the check;
  nothing falls back to bash for it.
- **The self-tests skipped.** The self-test of a script pairs with it by name. A self-test whose
  script runs in-process, and the self-tests of the runner and of the two branch scripts, show as
  skipped with CI named. They run in every CI run. The self-test of the git hooks still runs
  locally: it tests the shims every commit runs.
- **The output.** Findings of in-process checks on the standard output, in the line form of
  API-command-line-declares-checks. Every check's line, the slowest, and the summary on the standard
  error, as the runner words them where it can. The runner prints these on the standard output;
  `nuc gate` moves them on purpose, since its standard output carries findings alone. Verbose mode
  adds each check's whole output.
- **Exit codes.** 0, 1, and 2, as every command of `nuc`. A check that cannot run fails the run. A
  `run` line `nuc gate` cannot read exits 2.
- **Job control and the lock.** `NUC_GATE_JOBS` names how many checks run at once.
  `NUC_GATE_LOCK_HOLDER` marks a run beneath the holder, which takes no lock. `nuc gate` reads none
  of the runner's variables. The lock lies in the git directory by default (Q-8).
  `NUC_GATE_LOCK` may name another place, which is then the user's own choice. A run of the runner
  and one of `nuc gate` no longer exclude each other, and both may run at once.
- **The declared checks.** The configuration file declares each with a label and an argument vector.
  Its keys and syntax are those of API-command-line-declares-checks, the superseding ADR of its
  contract. A rule of `nuc` holds each declared check to a step of the checks workflow with the same
  program and arguments; a step written with shell syntax matches none
  (SEC-gate-runs-declared-commands §8).
- **Trust.** `nuc gate` runs only on the call of a user or a shim. It trusts the repository as the
  shim that starts the runner trusts it today. Q-7 gets an exception for `nuc gate` alone, drafted
  by ticket 03.
- **The program of a process.** `nuc` refuses a declared program that names a path. `nuc gate`
  resolves each program itself, bash included, over the absolute entries of the `PATH` only, and
  spawns the absolute path it found. On Windows it accepts only an executable, never a batch file
  (SEC-gate-runs-declared-commands §3).
- **The processes.** Each runs from the root, with the environment `nuc gate` got, git's local
  variables unset, its output relayed, and no shell (SEC-gate-runs-declared-commands §4, §5).
- **The shims.** What they run on 3 and 4, and in the merge hook, is API-hook-contract-runs-gate's,
  the superseding ADR of the shim contract.

## Testing decisions

- The process seam of the contract tests, as `nuc sense` and `nuc branch` are tested: `nuc gate`
  on fixture repositories built through the real git CLI with a home of their own
  (TEST-fixtures-with-own-home). The fixtures carry a runner list whose scripts are stubs that
  pass, fail, print, or skip by design.
- The bash path needs bash on the `PATH` of `nuc gate` itself. Its tests run with bash there, on
  each platform of Q-4 where CI has it, Git Bash on Windows. Every other test keeps no bash on the
  `PATH` of the process under test. Q-4 changes to say so; ticket 03 drafts it. The parity harness,
  on Linux, holds the bash path in full.
- The parity harness gains a table of gate scenarios: `nuc gate` and the runner of each template
  release of the corpus on the same fixture repository, compared by exit code and by each check's
  result, pass, fail, or skipped. A self-test `nuc gate` leaves to CI agrees where the runner's run
  of it passes. Wording, order, and timings are left out. The prior art is the sensor and branch
  scenarios of the harness.
- The scenario harness of the hooks runs each hook through git with the new shims, against the
  bash hooks as it does now.
- The canary tests of Q-7 keep running every other command; a structural test holds that only the
  gate's module of the shell spawns a process other than git.

## Open questions

Left open by the maintainer's answers of 2026-12-13; the first three are settled.

1. The form in which the shims call the documentation check through `nuc gate` on answer 4 and in
   `pre-merge-commit`. Settled: `nuc gate --only <label>` runs the one check of its label
   (750530e), and the shims run it with the label `Documentation consistency` (57fe1ce).
2. Windows: a lock without a user id, and Git Bash for the lines run as bash. Settled: the lock is
   the platform's file lock, `LockFileEx` on Windows (e5841d7), and the bash is the first
   `bash.exe` on the absolute entries of the `PATH` (4082153). `nuc gate` installs no signal
   handler on any platform (API-gate-runs-check-all-list §6).
3. The revision ticket that lets the local checks run the parity only where a change can move it
   reads the same list as `nuc gate`. Settled: it landed first, in the parity harness itself, so
   `nuc gate` runs the line unchanged (6786173).
4. The source on hook runners that declare checks as entries and arguments, cited in
   SEC-gate-runs-declared-commands from memory. Read on 2026-12-15: pre-commit declares a hook's
   `entry` and `args` and spawns them, split by `shlex`, without a shell; lefthook runs its `run`
   through `sh`, prior art for the alternative the ADR does not take. Left open: the accepted ADR
   keeps its Sources line, since NUC-decisions-are-proposed-then-accepted §6 lets only a
   normalization or a successor correct it.

## Out of scope

- A port of a script `nuc` does not port yet, such as the shell lint or the map script.
- Moving this repository's own checks, such as the build, the parity, and the unrun lines, to
  declared checks. They stay in the runner's list and run as bash. The declared checks land with
  one example declaration, on a test fixture. Cargo stays behind the build script, as
  OPS-rust-stable-behind-scripts decides; a later change moves it, by an ADR that supersedes that
  one. Ticket 10 declares the example in this repository and adds its step to CI; it decides the
  step's conflict with OPS-rust-stable-behind-scripts with the maintainer, by an ADR that narrows
  that one or by another example.
- CI: it keeps every script as a step of its own and runs no `nuc gate` as a gate.
- The template's take-up of `nuc gate`; a finding about the template is drafted beside the ADRs.
- A sandbox for a declared check.
- Editing the specification; ticket 03 drafts the change, and the maintainer lands it.

## ADR impact

Bind this work, as the binding-ADRs sensor lists them for the runner, the hooks, the configuration
file of `nuc`, the parity harness, and the shell:

- NUC-checks-are-bash, NUC-hooks-run-nuc, NUC-main-only-via-pr;
- SEC-gates-switch-per-check, SEC-git-transport-on-users-route,
  SEC-repository-commands-neutralized-in-submodules, SEC-actions-pinned-by-sha,
  SEC-no-stored-secrets;
- API-hook-contract-runs-gate, API-command-line-declares-checks, API-config-refusals-keyed,
  API-releases-decided-from-v0-11, API-reads-outside-without-repo-links;
- ARCH-rules-hooks-and-command-plans, ARCH-rules-git-gate-runs-bash;
- TEST-parity-corpus-from-v0-11, TEST-hook-scenarios-on-bash-hooks, TEST-fixtures-with-own-home,
  TEST-copies-keep-old-identifiers, TEST-template-tables-alone;
- OPS-rust-stable-behind-scripts, OPS-coverage-names-unrun-lines,
  OPS-dev-container-carries-and-reaches.

Accepted on this branch, each proposed with this plan or a ticket of it:

- API-gate-runs-check-all-list: the command, its list, the mapping, the self-tests left to CI, the
  options, the output, the exit codes, and the parity. It narrows clauses 1, 2, 3, 6, and 8 of
  NUC-checks-are-bash.
- SEC-gate-runs-declared-commands: `nuc gate` alone executes, as argument vectors spawned directly
  over the absolute entries of the `PATH`, and each declared check stands in the checks workflow. It
  extends NUC-checks-are-bash §5, and waited on the specification's change of Q-7.
- ARCH-rules-git-gate-runs-bash, superseding ARCH-rules-need-only-git (ticket 05). It restates the
  decision unchanged and adds the one exception: the shell module of `nuc gate` starts bash and the
  programs of the declared checks, resolved as SEC-gate-runs-declared-commands §3 decides. The
  tests cite it.
- The superseding ADRs due before the switch (ticket 04):
  - API-hook-contract-runs-gate, of API-hook-contract-keyed-shims: what the shim runs on 3 and 4;
  - API-command-line-declares-checks, of API-command-line-with-sense: the keys of the
    configuration file for the declared checks;
  - SEC-gates-switch-per-check, of SEC-gates-run-released-nuc: its first clause held a narrowing
    back until a released `nuc` reached parity for every check the gates run, which a partial
    switch does not wait for.
