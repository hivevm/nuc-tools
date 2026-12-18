# API-gate-runs-check-all-list: `nuc gate` runs the list of `scripts/check-all.sh`, each script `nuc` ports in-process and every other one as bash, leaves the self-tests of the ported scripts to CI, and is what the hooks run in its place

- **Status:** ⚪ superseded by API-gate-reads-closed-runner-forms
- **Date:** 2026-12-17
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc gate` command and its source in the shell and in the core, the table of the scripts it runs in-process and of the self-tests it leaves to CI, the blobs of the template's scripts and of the libraries they source, which it carries per release, and their check in `scripts/check-parity.sh`, its options, its lock, and its job control, and the parity harness's comparison of `nuc gate` with `scripts/check-all.sh`
- **Narrows:** [NUC-checks-are-bash §1](NUC-checks-are-bash.md), [NUC-checks-are-bash §2](NUC-checks-are-bash.md), [NUC-checks-are-bash §3](NUC-checks-are-bash.md), [NUC-checks-are-bash §6](NUC-checks-are-bash.md), [NUC-checks-are-bash §8](NUC-checks-are-bash.md)

## Context

The git hooks of a project are the shims of `nuc`
([NUC-hooks-run-nuc](NUC-hooks-run-nuc.md)). On answer 3 the shims of `pre-commit` and `pre-push`
run `scripts/check-all.sh --changed`. On answer 4 that of `pre-commit` runs
`scripts/check-docs.sh`, and on answer 3 that of `pre-merge-commit` runs it as well
([API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md)). Both are bash 4.4 scripts.
A hook itself needs only a POSIX sh and `nuc`, but the checks it runs need a current bash. So a
contributor on macOS outside the Dev Container installs a bash before the first commit, the cost the
specification names under *The checks are not portable*.

`scripts/check-all.sh` has 60 `run` lines: the template's checks and sensors, their
self-tests, and the project's own build, test, lint, and parity. Much of it `nuc` already ports:

- the rules of `check-docs.sh`, `check-traceability.sh`, `check-devcontainer.sh`, and
  `check-hooks.sh` as `nuc check`, each rule held to its bash by the parity harness (G-1, Q-2);
- the eight sensors that need only git as `nuc sense <name>`, `--require` included (G-9);
- the readiness and drop scripts as `nuc branch ready` and `nuc branch drop`;
- the bash hooks as `nuc hook <name>` (G-2).

Every self-test of these scripts still runs in each project's local gate. The specification names
that cost as well: every project pays for the template's own tests.

The base binds this. [NUC-checks-are-bash §1](NUC-checks-are-bash.md) ships every check as a bash
script. [NUC-checks-are-bash §3](NUC-checks-are-bash.md) has a hook run those scripts.
[NUC-checks-are-bash §6](NUC-checks-are-bash.md) has `scripts/check-all.sh --changed` run in the
hooks. [NUC-checks-are-bash §8](NUC-checks-are-bash.md) lets a project run a binary in place of
the scripts only through an ADR that narrows clause 1. It speaks of the binary in place of the
scripts as a whole, held to the fixture tables. This ADR replaces part of them, held by the parity
harness. [NUC-checks-are-bash §9](NUC-checks-are-bash.md) needs no narrowing: `nuc gate` is no
script, and it runs each script it does not port as `scripts/check-all.sh` does. So that clause
still binds every script.

[NUC-hooks-run-nuc §1](NUC-hooks-run-nuc.md) is touched through clause 6: a hook runs the checks
as [NUC-checks-are-bash §6](NUC-checks-are-bash.md) decides. Its pin of the shims stays as it is.

Three decisions in force stand in the way of the switch, and each needs a superseding ADR before
the hooks switch. [API-hook-contract-runs-gate](API-hook-contract-runs-gate.md),
[API-command-line-declares-checks](API-command-line-declares-checks.md), and
[SEC-gates-switch-per-check](SEC-gates-switch-per-check.md) are proposed as those successors:

- [SEC-gates-run-released-nuc §1](SEC-gates-run-released-nuc.md) holds the narrowing ADR back
  until a released `nuc` reaches parity for every check the gates run. This ADR switches the
  ported checks alone.
- [API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md) names what the shim runs on 3
  and 4.
- [API-command-line-with-sense](API-command-line-with-sense.md), succeeded by
  API-command-line-declares-checks, fixes `nuc.toml` to two keys, which
  the declared checks of [SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md)
  widen.

Whatever `nuc gate` runs as a process is repository content. Q-7 forbids `nuc` to execute it, and
SEC-gate-runs-declared-commands decides how the two square. This ADR decides what the gate runs
and how; that one decides what it may execute.

## Decision

We will add `nuc gate`, which runs the list of `scripts/check-all.sh` in the hooks in its place,
each ported script in-process, and leaves their self-tests to CI. It runs every other script as
bash.

1. **The list.** `nuc gate` reads its list from the `run` lines of `scripts/check-all.sh`, in their
   order, as the rule `docs/check-lists` reads them. Each line is one check, with its label, its
   script, and its arguments. Besides it, `nuc gate` runs the checks `nuc.toml` declares, as
   SEC-gate-runs-declared-commands decides. It keeps no list of its own.
2. **In-process.** A table beside the source of `nuc gate` maps a script to `nuc check` rules or to
   a `nuc sense` sensor.
   - For a check, the table names the rules the bash script of each template release has. A rule
     the script of the carried release lacks is not named for that release.
   - `nuc gate` runs a check in-process only where `nuc.toml` turns on every rule the table names
     for the carried release. Otherwise it runs the script as bash.
   - A sensor has no rule ID. `nuc gate` runs a sensor in-process where `nuc sense` ports it with
     the arguments of the `run` line. `nuc.toml` turns nothing on for it.
   - Where `nuc check` or `nuc sense` cannot place the release of the tree, as before v0.11.0,
     `nuc gate` runs that script as bash instead. Its self-test runs with it.
   - A README without a release line places the tree only for a script whose rules include
     `docs/template-release`. That rule reports the missing line. Every other script with rules
     then runs as bash.
   - `nuc gate` runs a script in-process only where the tree's file is the template's own. Its
     blob must equal the template's blob of that script at the carried release.
   - The same holds for each library under `scripts/lib/` that the template's script of that
     release sources. A library that another library sources counts as well.
   - `nuc` carries these blobs for each template release from v0.11.0 to the newest it knows.
     For each script, it also carries the libraries the template's script of that release sources.
   - `nuc gate` reads those libraries from its own list, never from the tree's script.
   - A tree placed at the newest release compares with that release's blobs.
   - Where a blob differs, a file is missing, or git cannot hash a file, `nuc gate` runs the
     script as bash. It does so as well where `nuc` carries no blob for the release. Its self-test
     runs with it.
   - Every other refusal of `nuc check` or `nuc sense` is a check that cannot run, and it fails
     (clause 8). Such are a `nuc.toml` that is unreadable, a minimum above the running `nuc`, and
     an unknown rule. Each fails closed, and no script falls back to bash for it.
   - A script with a rule that `nuc` leaves to the bash never runs in-process.
     [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md), which supersedes
     [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md), leaves such a rule to the bash.
3. **As bash.** `nuc gate` runs every other `run` line as `scripts/check-all.sh` does: the script
   by bash with its arguments, from the root of the repository.
4. **The self-tests.** The self-test of a script `scripts/<name>.sh` is `scripts/test-<name>.sh`.
   `nuc gate` skips the self-test of each script it runs in-process. It skips the self-tests of
   the scripts `nuc branch` and `nuc gate` port as well. It reports each as
   skipped, with CI as the place that runs it. CI must still run every self-test. The self-test of
   the git hooks still runs locally, since it tests the shims that run on every commit.
5. **Options.** `nuc gate` takes `--changed` and `--verbose`, each as `scripts/check-all.sh` reads
   it. `--changed` reads the `# Inputs:` line of each self-test it runs as bash. It also takes
   `--only <label>`, which runs one check by its label, as
   [API-hook-contract-runs-gate](API-hook-contract-runs-gate.md) decides.
6. **Job control and lock.** `nuc gate` runs as many checks at once as `NUC_GATE_JOBS` names, by
   default as many as the machine has processors. It holds a lock while it runs, and a second run
   waits for it.
   - The lock lies in the git directory by default.
   - `NUC_GATE_LOCK` may name another place. That place is the user's own choice.
   - A run started beneath the holder inherits `NUC_GATE_LOCK_HOLDER` and takes no lock.
   - `nuc gate` reads none of the variables `CHECK_ALL_` of the runner.
   - The lock is released when its run ends. `nuc gate` must not delete the file it locks.
     Deleting it lets a second run lock a new file while the first holds the old one. Windows
     refuses the delete.
   - `nuc gate` must install no signal handler. A stop works without it:
     - Ctrl-C in a terminal reaches `nuc gate` and its scripts at once, as one foreground process
       group.
     - The operating system releases the lock when `nuc gate` ends, however it ends.
     - The next run takes over the `pid` file a run left behind, and says so.
   - A TERM sent to `nuc gate` alone, such as by `kill <pid>` or `timeout --foreground`, ends it
     alone. A forced end on Windows does the same.
   - On Unix, a script left running dies of SIGPIPE at its next write. A silent script runs on.
7. **Output.** Each finding of a check `nuc gate` runs in-process stands on the standard output, in
   the line form of [API-command-line-declares-checks](API-command-line-declares-checks.md).
   Everything else stands on the standard error: each check's line in the order of the list, the
   slowest check, and the summary. With `--verbose`, the whole output of each check stands there
   as well. The runner prints these lines on the standard output. `nuc gate` moves them on
   purpose, since its standard output carries findings alone.
8. **Exit codes.** `nuc gate` exits 0 when every check passes, 1 when one of them fails, and 2 when
   it cannot decide. It cannot decide in these cases:
   - an unknown argument;
   - an option without its value, or one given twice, such as `--only`;
   - a job count that is no number from 1 up;
   - no readable `scripts/check-all.sh`;
   - a `run` line it cannot read;
   - an `--only` label that no check or two checks carry;
   - an `--only` label while `nuc.toml` cannot be read;
   - a declared label equal to the label of a line of the runner's list.

   A check that cannot run is a check that fails.

   A `nuc.toml` that cannot be read fails a full run with exit 1, as clause 2 decides. One check
   fails there in place of the checks it declares. Under `--only` the same file is exit 2. It hides
   the labels it declares, so `nuc gate` cannot decide which check the label names.
9. **The hooks.** What the shims run, and when the hooks of this repository switch, the
   superseding ADRs of the Context decide. CI keeps each script as a step of its own.
10. **Parity.** The parity harness must compare `nuc gate` with `scripts/check-all.sh` of each
    template release of the corpus, on fixture repositories. The exit code and the result of each
    check must agree. A self-test `nuc gate` leaves to CI agrees where the runner's run of it
    passes, or where the runner skips it in changed mode. The wording, the order of the lines, and
    the timings may differ.
11. **The narrowings.** This ADR narrows the base as follows:
    - clause 1: a script `nuc` ports runs in the local gate as `nuc`, not as bash;
    - clause 2: the self-test of such a script runs in CI, not before its script in the local gate;
    - clause 3: a hook may run `nuc gate`, as the successor of the shim contract decides, and
      `nuc gate` runs the scripts or their ports;
    - clause 6: the local gate is `nuc gate`, with `--changed` as the runner reads it;
    - clause 8: the binary replaces part of the scripts, not all of them.

    The binary must still pass the fixture tables of clause 8: each ported rule passes them, as
    [TEST-template-tables-alone](TEST-template-tables-alone.md) holds. The parity harness adds the
    comparison of the runner of clause 10.

**Out of scope:**

- what `nuc gate` may execute, and how that squares with Q-7
  ([SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md));
- the shim contract, the keys of `nuc.toml`, and when the gates of this repository switch, each
  decided by the superseding ADRs the Context names;
- a port of a script `nuc` does not port yet, such as the shell lint;
- the gates of derived projects, which their own ADRs and the template decide.

## Latitude

None.

## Alternatives considered

- **Keep `scripts/check-all.sh` in the hooks.** No change, and a contributor on macOS keeps
  installing a bash. The template's self-tests keep running in each local gate.
- **A list of `nuc gate`'s own, kept in `nuc.toml`.** The local gate would read a fourth list, and
  the rule of the three lists would have to hold it as well. Reading the `run` lines keeps the
  three lists the only ones, and a project adds a check in one place.
- **A list compiled into `nuc` per template release.** It drops the project's own `run` lines, and
  a project could not add a check without a release of `nuc`.
- **Run every script by bash, and let `nuc gate` only replace the runner.** The runner would need
  no bash, but each check would. It removes the bash from the hook's own line and from nowhere
  else.
- **An opt-out in `nuc.toml` for a script the project changed.** The project would have to
  remember the line at each change of the script. A line it forgets runs the template's rules alone
  and passes where the runner fails, which fails open (Q-1). The blob decides it with no line to
  keep.
- **The template's rules alone, with CI to catch the rest.** A project's own rule in a ported
  script would run in CI and never in the local gate. The local gate would pass where the runner
  fails, against G-11's same verdict. The contributor would learn of it only after the push.
- **Compare the script alone, not the libraries it sources.** A project that changes a library,
  such as `scripts/lib/adr.sh`, changes what the template's script checks. `nuc gate` would run the
  template's rules where the runner runs the project's library. The local gate would pass where the
  runner fails, which fails open (Q-1).
- **Read the libraries from the `source` lines of the tree's script.** Where the script is the
  template's, its lines are the template's, so the list knows them already. Parsing bash at run
  time adds code and decides nothing more.
- **Compare with the project's own `scripts/template.blobs`.** The project writes that list itself,
  so it vouches for nothing. Not every tree carries it, and a stale list goes unnoticed.
- **Run in-process wherever `nuc` ports a rule, whatever `nuc.toml` turns on.** A project whose
  `nuc.toml` keeps a rule off would get a check the template release has not turned on, against
  Q-6.
- **Move the self-tests of the ported scripts out of `scripts/check-all.sh`.** The rule of the
  three lists needs each script the workflows run in `scripts/check-all.sh`. Skipping them in
  `nuc gate` keeps the list whole and still spares the local gate.
- **Catch TERM, INT, and HUP through FFI (`signal` and `kill`), and stop each script as the
  runner's trap does.** It closes the gap of a TERM to `nuc gate` alone. But it puts `unsafe` and a
  foreign block into `src/`. A crate such as `libc` or `signal-hook` reaches a process, which
  [OPS-crates-pass-deny-and-audit §1](OPS-crates-pass-deny-and-audit.md) refuses. A handler set
  by `signal` also catches a signal ignored at the start, as under `nohup`. The runner's trap
  leaves such a signal ignored, so that run goes on.
- **Compare by the existing parity harness alone.** It compares each rule, not the runner. The
  selection by `--changed`, the skips, and the exit code are the runner's, and only a comparison
  of the runner holds them.

## Sources / Prior art

- [NUC-checks-are-bash](NUC-checks-are-bash.md): the checks, the local gate, and the binary in
  place of the scripts.
- [TEST-parity-corpus-from-v0-11](TEST-parity-corpus-from-v0-11.md) and
  [TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md): how this repository
  holds a port to its bash.
- POSIX, *Shell Command Language*, `trap`: a signal ignored on entry to a non-interactive shell
  cannot be trapped or reset.
- `scripts/check-all.sh` of template release v0.12.3: its options, its lock, its job control, and
  its summary lines, which `nuc gate` follows.

## Consequences

- Positive: a contributor on macOS commits and pushes without bash wherever the list runs only
  ported checks and declared commands (Q-4).
- Positive: the local gate no longer runs the template's self-tests of the scripts `nuc` ports,
  which tested the template and not the project.
- Positive: a rule `nuc` ports reaches the local gate by the release of `nuc` and a line of
  `nuc.toml`, with no change to `scripts/check-all.sh`.
- Positive: a project that changes a ported script or a library it sources, such as by a rule of
  its own, keeps the runner's verdict. Its script runs as bash, never as the template's rules
  alone.
- Negative: a project that changes a ported script, or a library it sources, needs bash for that
  script in the hooks.
- Negative: a template release that changes a ported script or one of its libraries needs a release
  of `nuc` that carries their blobs. Until then, that script runs as bash on trees of the new
  release.
- Negative: a blob is what git would store, after the tree's attributes convert the line endings.
  A script with CRLF line endings in a tree that normalizes them has the template's blob, while bash
  fails on it. The template's `.gitattributes` checks every text file out with LF, so only an edit
  after the checkout leaves such a script.
- Negative: the hooks and CI no longer run the same code for a ported check. CI runs the bash and
  the hooks run `nuc`, so their agreement rests on the parity harness (Q-2).
- Negative: a self-test of a ported script runs in CI alone, so a change that breaks it is found
  only after the push.
- Negative: `nuc gate` reads a bash file for its list. A `run` line it cannot read fails the run,
  never skips the line.
- Negative: the bash stays where the list names a script `nuc` does not port, the shell lint and
  this repository's build and parity among them.
- Negative: a run of `scripts/check-all.sh` and a run of `nuc gate` no longer exclude each other.
  Their locks lie in different places, so both may run at once and overload the machine.
- Negative: the lock is per repository, where the runner's lock is per user and machine. Two
  clones, or two repositories, run their gates at once and may overload the machine.
- Negative: `nuc gate` installs no signal handler. A TERM sent to it alone, as `kill <pid>` or
  `timeout --foreground` sends, ends it alone. A script it left running dies at its next write,
  of SIGPIPE, and a silent one runs on.
- Negative: `nuc gate` prints its check lines and its summary on the standard error, where the
  runner prints them on the standard output. A caller that reads the runner's standard output
  reads the standard error of `nuc gate`.
- Follow-ups: the superseding ADRs the Context names; a port of the shell lint; the take-up of
  `nuc gate` by the template.

## Enforcement

- A contract test runs `nuc gate` on fixture repositories (clauses 1 to 8). It covers a tree that
  `nuc check` cannot decide, on which the script runs as bash. It holds the
  in-process mapping, the skipped self-tests, the options, the output streams, and the exit codes.
  It cites this ADR.
- The parity harness compares `nuc gate` with `scripts/check-all.sh` of each template release of
  the corpus on fixture repositories (clause 10). It compares the exit code and the result of each
  check, and cites this ADR.
- The test of the table holds each rule it names to a rule `nuc` knows, and each sensor to a name
  `nuc sense` knows (clause 2).
- `scripts/check-parity.sh` holds each blob `nuc` carries to the template's tag of its release
  (clause 2). It fails on a blob the tag does not bear out.
- `scripts/check-parity.sh` holds the libraries `nuc` carries for each script to the `source`
  lines of the file at the template's tag (clause 2). It fails on a library the file sources and
  the list lacks, and on one the list names and the file does not source.
- A contract test runs a ported script that differs from the template's as bash, with its
  self-test (clause 2). It does the same for a script whose library differs. Another holds that
  a README without a release line runs as bash every script with rules but the documentation
  check.

**Not mechanically decidable:** the review holds these judgements:

- whether the table of clause 2 names every rule of a script for each release, against the
  script's own list of rules;
- whether a narrowing of clause 11 goes no further than it says.
