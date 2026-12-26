# Ticket: The declared checks split across gate jobs of the checks workflow

## What to build

A project may run the declared checks in several gate jobs of its checks workflow (#227):

- `nuc gate --ci` takes a subset of the checks by label;
- `checks/declared` counts a declared check as run when a job of the checks workflow runs it, by
  the whole list or by its label, under today's conditions;
- `github/check-lists` accepts such jobs, and the required checks name each.

The ticket proposes its ADR through `propose-adr` first, and builds only after the acceptance.
0.15.0 is released without it if it is not done when tickets 01 to 06 are.

## Acceptance criteria

- [ ] Given a checks workflow with two gate jobs that together run every declared check, when
      `nuc check` runs, then `checks/declared` and `github/check-lists` pass.
- [ ] Given one declared check that no job runs, when `nuc check` runs, then `checks/declared`
      fails it as today.
- [ ] Given `nuc gate --ci` with a subset, when it runs, then it runs those checks alone and says
      which it left to other jobs.

## Read first

- Touches: `src/shell/gate.rs`, `src/rules/checks_declared.rs`, `src/rules/github_check_lists.rs`,
  `src/check_lists.rs`
- SEC-gate-executes-declared-checks, API-command-line-and-check-keys, #227 and hivevm/nuc#174
- The seam: the gate's contract tests and the two rules

## Blocked by

- docs/plan/nuc-0-15-0/06-shim-tests-and-files-of-the-work-tree.md

## Mode

with the human: its ADR is the human's to accept, and the session stops after the proposal until
the human says "<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-15-0,
pushes free under the standing approval of 2026-12-26, the stop two red runs of the gate on one
cause.
