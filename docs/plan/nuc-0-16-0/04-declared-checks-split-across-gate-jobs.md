# Ticket: The declared checks split across gate jobs of the checks workflow

## What to build

A project may run the declared checks in several gate jobs of its checks workflow (#227,
hivevm/nuc#174), as the ADR of ticket 01 says:

- `nuc gate --ci` takes a subset of the declared checks by label;
- `checks/declared` counts a declared check as run when a job of the checks workflow runs it, by
  the whole list or by its label. The conditions of today hold: no `if:`, `continue-on-error:`, or
  `needs:`;
- `github/check-lists` accepts such jobs, and the required checks name each;
- the gate entries `github: check-github.sh` and `github: sensor-action-refs.sh` take the labels
  `github: adapter check` and `github: action refs sensor`, with no alias. A job of a split gate
  writes these labels after `--only`, so they change before a project writes them, not in 0.17.0.
  The maintainer moved them here from ticket 08 on 2026-12-27.

## Acceptance criteria

- [ ] Given a checks workflow with two gate jobs that together run every declared check, when
      `nuc check` runs, then `checks/declared` and `github/check-lists` pass.
- [ ] Given one declared check that no job runs, when `nuc check` runs, then `checks/declared`
      fails it as today.
- [ ] Given a job whose subset step has an `if:`, when `nuc check` runs, then the checks of its
      subset count as run by no job.
- [ ] Given `nuc gate --ci` with a subset, when it runs, then it runs those checks alone and says
      which it leaves to other jobs.
- [ ] Given a tree of v0.16.0, when `nuc gate` runs, then no entry's label names a script.

## Read first

- Touches: `src/shell/gate.rs`, `src/gate.rs`, `src/gate/lists.rs`, `src/rules/checks_declared.rs`,
  `src/rules/github_check_lists.rs`, `src/check_lists.rs`, `tests/declared_steps.rs`
- The ADR ticket 01 lands for the split, SEC-gate-runs-checks-on-files, and
  API-command-line-and-check-keys
- #227 and hivevm/nuc#174
- The seam: the gate's contract tests, the declared steps' tests, and the two rules

## Blocked by

- docs/plan/nuc-0-16-0/03-the-old-adr-goes.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

The maintainer accepted SEC-gate-jobs-split-declared-checks with the batch on 2026-12-27, and it
flips with this ticket's first test. The same commit maps SEC-gate-runs-checks-on-files to it, and
gives back a marker to the two tests the flip with ticket 12 left without one, since they still
assert the old behaviour: the test of `--ci` beside `--only` in `tests/contract.rs` and the test of
the labels of the last runner in `src/gate/lists/tests.rs`. Once they assert this ticket's
behaviour, they cite API-gate-runs-the-carried-list.
