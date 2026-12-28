# Ticket: `boundary/core` decides input outside ASCII

## What to build

Milestone 0.16.2. As the accepted ADR of ticket 12 on the locale decides, `boundary/core` decides a
Unicode space and a byte of no UTF-8, and the copied cases that move are listed. From the floor on,
the template ships no bash, so `budget/size` stays as it is: its gap lies on v0.13.1 to v0.13.3
alone. The backlog entry `ported-checks-decide-in-the-c-locale.md` goes.

## Acceptance criteria

- [ ] Given `gh<U+2003>api` in a guarded file, when `boundary/core` runs, then it decides as the ADR
      says.
- [ ] Given `budget/size` on a tree of v0.16.0 or later, when it counts a rule text with a space
      outside ASCII, then its verdict is that of 0.16.1.

## Read first

- Touches: `src/rules/boundary_core.rs`, `tests/tables.cases`, `tests/check.rs`, `docs/backlog/`
- ADRs: the ADR of the locale from ticket 12, DEV-checks-change-here-against-copies,
  TEST-copied-tables-record-the-bash

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the rule tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
