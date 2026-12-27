# Ticket: hooks/pin and the nits of 0.15.0

## What to build

The small fixes, as API-hooks-pin-matches-its-release says:

- `hooks/pin` fails a pin whose `release` line does not match its blobs, and one whose
  `rule hook/…` lines do not match that release;
- the review nits of 0.15.0 land as tests:
  - the contract test of the pin's judgment of `nuc upgrade` asserts the whole output;
  - a case pins that a `linguist-generated` file is still read for `upgrade/citation`;
  - a case pins the filter of the pin list to regular files.

## Acceptance criteria

- [ ] Given a pin of `release v0.11.0` with the blobs of v0.16.0, when `nuc check` runs, then
      `hooks/pin` fails it; given a pin with one rule line deleted, it fails too.
- [ ] Given the pin of the shims of v0.16.0 as `nuc upgrade` leaves it, when `nuc check` runs, then
      `hooks/pin` reports nothing. The table carries the row of 0.16.0, since its shims changed
      after v0.15.0, and the row of each earlier release that ships `shims/`.
- [ ] Given the three tests of the nits, when they run against the code before the fix of 0.15.0,
      then each fails.

## Read first

- Touches: `src/rules/hooks_pin.rs`, `src/pin.rs`, `src/upgrade.rs`, `src/shell/upgrade.rs`,
  `tests/contract.rs`, `tests/tables.cases`
- API-hooks-pin-matches-its-release, and API-index-driver-is-nuc §2 for a pin of four hooks
- The review of the take-up of 0.15.0, in the hand-off of #238 and in #240
- The seam: the gate's list tests, the rule tests, and the upgrade module's tests

## Blocked by

- docs/plan/nuc-0-16-0/07-measure-form-and-explain-of-sensors.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

The maintainer took this ticket back into 0.16.0 on 2026-12-27, after #249. Its ADR is accepted
before the work starts, and flips with the first test that cites it. The gate's labels went to
ticket 04, since a job of a split gate writes them, and the citation of `shell/mode` per path to
ticket 03, as the maintainer decided on 2026-12-27.
