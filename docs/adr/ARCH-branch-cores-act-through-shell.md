# ARCH-branch-cores-act-through-shell: Each subcommand of `nuc branch` is a core that asks and acts only through a trait it declares and the shell alone implements

- **Status:** 🟢 accepted
- **Date:** 2026-12-11
- **Deciders:** Markus Brigl
- **Applies to:** the core module of `nuc branch` and its submodules, the trait each declares, the shell's implementation of it, their tests, and the structural test that holds them

## Context

[API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md) ports the
template's three git workflow scripts as `nuc branch ready`, `drop`, and `claim`. Each script
alternates between reading the git state and changing it. The drop script reads the branch, the
working tree, and the remote, fetches, reads again whether `origin/main` contains the branch,
switches to `main`, merges by a fast-forward, deletes the branch, and reads once more whether the
remote still has it. Each read after a write depends on that write. Each message it prints on the
standard output stands between two steps.

[ARCH-rules-hooks-plans-with-findings](ARCH-rules-hooks-plans-with-findings.md) decides three kinds
of pure decision in the library: rules, hooks, and commands that return a plan of files. Its shell
gathers every input before the decision and carries out what the decision returns. It leaves the
cores of `nuc sense` to [API-sensors-ported-while-git-only](API-sensors-ported-while-git-only.md),
whose cores may ask the shell through a trait where a value returned first cannot tell the shell
what to read. A subcommand of `nuc branch` meets that condition and one more: it writes between its
reads. No ADR decides where the decision of such a command stands.

The forces are those of the functional core. The decisions must be tested without git, on values
or fakes. That must be cheap enough to cover every case of the scripts' self-tests (Q-2). Every
effect must stay in `src/shell/`, which the threats aim at and the maintainer reviews whole (Q-7 to
Q-12). The
code should read as the script reads, so that a difference in parity points at one line.

The maintainer chose the form on 2026-12-11, from three: a core that asks and acts through a trait,
a core that returns its steps in phases, and a state machine.

## Decision

We will decide each subcommand of `nuc branch` in a core that asks and acts only through its own
trait, which the shell alone implements.

- **Trait:** the core of a subcommand declares one trait. Its methods are the questions the script
  asks of git, such as the current branch or whether one commit contains another. They are also
  the steps it takes, such as a fetch, a switch, a merge, or the deletion of a branch. A step
  returns whether git did it, and nothing the core has to parse.
- **Core:** the core calls the questions and the steps in the order the script takes them. It
  returns the lines of the standard output and, where it refuses or a step fails, the refusal. It
  reads no file, spawns no process, and prints nothing. It never takes a step after a refusal.
- **Before the step it guards:** some refusals come before a write, as
  [API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md) decides; the
  filter and the release are among them. Each is a question the core asks before the step that would
  write what it guards. The release is asked before every step. A filter is asked before the first
  step for the paths the index tracks. It is asked again before the first step that writes the
  working tree. Then it covers every path those steps write, by the attributes of each tree they
  check out, which a fetch may have brought. A write here is a write of a path of the working tree;
  a fetch writes none. A refusal after a fetch leaves the remote-tracking refs the fetch moved, as
  the script's own refusals after its fetch do.
- **Shell:** the shell implements the trait through `shell::git`, under the guards of
  [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md). It decides nothing of the
  order or the outcome. It prints the lines the core returns, then the refusal, and exits with the
  code the core decides.
- **Fakes:** outside `src/shell/`, the trait is implemented only in the core's test code, a
  `tests.rs` or a `#[cfg(test)]` module. There a fake answers the questions and records the steps.

**Out of scope:** which git commands answer a question or take a step; the shell chooses them under
SEC-git-transport-on-users-route. Also the module layout inside the core beyond one module per
subcommand.

## Latitude

None.

## Alternatives considered

- **The core returns its steps in phases** — the core returns a list of git steps, the shell carries
  them out and calls the core again with the new state, a fetch phase first and then the rest. It
  is the purest form, but each script would split into several rounds and as many types of state,
  and a step that fails midway would need a phase of its own.
- **A state machine** — a function from the state to the next step or the end, which the shell
  loops over. It is easy to test, but three short linear scripts become a loop whose order no
  longer reads as the script's.
- **Every input gathered up front, as a rule's** — the shell cannot read the state after a fetch or
  a switch before it takes them, so this collapses into the phases above.
- **The decisions in the shell** — the shape the design revision of 2026-11-22 removed from
  `nuc upgrade`: branches tested only through the binary, which the reviews found untested.
- **A superseding ADR of ARCH-rules-hooks-plans-with-findings with a fourth kind** — one record of
  every kind. That ADR already leaves the sensors' cores, which ask the shell, to an ADR of their
  own, and this decision stands beside them in the same way.

## Sources / Prior art

- The catalogue entry
  [*Functional core, imperative shell*](../../.agents/skills/propose-adr/concepts/functional-core.md).
- [API-sensors-ported-while-git-only](API-sensors-ported-while-git-only.md), whose trait
  `review_binding::Repo` this copies, and its enforcement in `tests/functional_core.rs`.
- Gary Bernhardt, *Boundaries* — <https://www.destroyallsoftware.com/talks/boundaries>.
- The scripts `scripts/drop-merged-branch.sh` and `scripts/ready-for-main.sh`, and the claim script
  of the work-tickets skill.

## Consequences

- Positive: each case of the scripts' self-tests becomes a unit test of the core on a fake, with no
  repository and no process (Q-2). Every effect stays in `src/shell/` (Q-7 to Q-12). The core reads
  as the script reads, question by question and step by step.
- Negative / trade-offs: a fake that answers differently from git tests a path git never takes;
  the contract tests and the parity harness on real repositories catch it. The trait grows with
  each question a script asks. A step's failure is a boolean, so git's own message reaches the user
  only through the standard error the shell passes on.
- Follow-ups: whether the cores of `nuc sense` and of `nuc branch` share one rule for traits at a
  later normalization.

## Enforcement

`tests/functional_core.rs` must cite this ADR with `Verifies: ARCH-branch-cores-act-through-shell`.
It must hold the core of `nuc branch` to no effect outside the shell, as it holds every module of
the library. It must check where each trait of that core is implemented: only in `src/shell/` or in
the core's test code. It checks the traits of the sensors' cores the same way.
