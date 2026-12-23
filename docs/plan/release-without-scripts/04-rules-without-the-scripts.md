# Ticket: the rules that read the scripts decide on a tree without them

## What to build

On the pinned tree without `scripts/`, `docs/check-lists`, `budget/list`, and
`traceability/coverage` decide as the ADR of ticket 01 says, in place of a finding for a missing
file. The fix texts and explanations that name a script, such as that of `docs/base-blobs` and of
the hooks, name what replaces it from v0.15.0.

## Acceptance criteria

- [ ] Given the pinned tree without `scripts/`, when `nuc check` runs, then none of these rules
  reports `absent`, and each reports what its ADR decides.
- [ ] Given the same tree with `scripts/check-all.sh` removed but a project's `budget.txt` kept,
  when `budget/list` runs, then it decides as the ADR says.
- [ ] Given an accepted `NUC-` ADR whose only citing test was a self-test under `scripts/`, when
  `traceability/coverage` runs at v0.15.0, then it decides as the ADR says, and on v0.14.5 as
  before.
- [ ] Given a tree of v0.14.5 with `scripts/check-all.sh` missing, when `nuc check` runs, then it
  still reports `absent`.
- [ ] Given `nuc explain` of each rule touched, when it prints, then it names no script the release
  does not ship.

## Read first

- Touches: `src/rules/docs_check_lists.rs`, `src/rules/budget_list.rs`,
  `src/rules/traceability_coverage.rs`, `src/rules/docs_base_blobs.rs`, `src/hook.rs`,
  `src/shell/tree.rs`
- The ADR of ticket 01 on the rules that read the runner or the scripts
- The golden path: a rule that reads the release, as `github/check-lists` does
- The seam: each rule's unit tests on a tree with and without the scripts

## Blocked by

- docs/plan/release-without-scripts/01-the-adrs-of-the-cut.md
- docs/plan/release-without-scripts/02-tracer-the-list-of-v0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
