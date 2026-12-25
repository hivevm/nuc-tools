# Ticket: the project's guides name nuc

## What to build

The project's own text names the commands in place of the runner and the template's scripts:
the contributing guide's own parts, the architecture overview, the conventions, the comments of
the workflows and of the own scripts, and the README's layout lines of the project's own
directories. Text the template ships and still names its scripts stays as the release has it,
until v0.15.1. The findings of the take-up about `nuc upgrade` go to the backlog as entries for
nuc 0.14.0, each with the step it concerns.

Two more findings of ticket 01 go to the backlog, each an entry of its own:

- the sentence of SEC-gate-judges-in-ci §7 on this repository's CI. It says that clause 1 of the ADR
  SEC-gates-run-a-released-nuc superseded keeps the bash runner there, which the take-up ends. The
  maintainer decided on 2026-12-25 that it gets no successor, and that a later normalization
  restates it;
- `nuc gate` shows a declared check never as a sensor, so the sensor of unrun lines reports as a
  check. That one is for nuc 0.14.0.

Three issues that a derived project filed on 2026-12-25 go to the backlog as well, each an entry
for nuc 0.14.0 that links its issue:

- nuc-tools#218, the shell lint of v0.14.5 beyond ShellCheck, and `shell/mode` on
  `.github/scripts/`;
- nuc-tools#219, the forms of `#[ignore]` that `nuc sense tests-kept` misses;
- nuc-tools#220, the scripts a workflow under `not_gates` runs, which nothing holds. Once nuc
  holds them, a successor of OPS-toolchain-checks-declared-for-gate takes the rule back into its
  enforcement.

## Acceptance criteria

- [ ] Given the project's own text, when it is searched for the runner and the template's scripts,
      then each hit is text the template ships, history, or a fixture, and the hand-off says which.
- [ ] Given the findings of ticket 02, when the backlog is listed, then each finding about
      `nuc upgrade` is one entry. So is each of the two findings of ticket 01, and each of
      nuc-tools#218 to #220.
- [ ] Given the branch, when `nuc gate` runs, then it passes.

## Read first

- Touches: `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`, `docs/CONVENTIONS.md`, `README.md`,
  `.github/workflows/`, `scripts/`, `docs/backlog/`
- The hand-off of ticket 02, its findings.
- The release notes of template v0.15.0, step 5 and *What leaves without a successor*.

## Blocked by

- docs/plan/take-up-v0-15-0/02-tracer-the-gate-is-nuc.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: text whose owner is
unclear, the template or the project, goes to the human rather than being rewritten.
