# Ticket: `nuc upgrade` writes no setup parts into a project without a setup guide

## What to build

Milestone 0.16.2. As the accepted ADR of ticket 12 on `nuc upgrade` decides, it leaves the setup
parts, a fixed class of paths, out of a tree that has no `TEMPLATE-SETUP.md`, and lists each the
release adds or changes as `upgrade/file:setup`. The
backlog entry `upgrade-writes-setup-parts-without-template-setup.md` goes.

The entry `upgrade-moves-no-host-scripts-or-not-gates.md` asks for a move across the runner's cut,
which no tree from the floor on has. This ticket deletes it as overtaken by the floor, and the
hand-off says so.

## Acceptance criteria

- [ ] Given a project without `TEMPLATE-SETUP.md`, when it takes up a release that ships the setup
      parts, then none is written, and each is listed as `upgrade/file:setup`.
- [ ] Given the backlog, when the ticket closes, then both entries are gone.

## Read first

- Touches: `src/upgrade.rs`, `tests/contract.rs`, `tests/support/upgrade.rs`, `docs/backlog/`
- ADRs: the ADR of `nuc upgrade` from ticket 12

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md
- docs/plan/nuc-0-16-1/17-upgrade-writes-the-rules-list.md

## Mode

unattended once the batch of ADRs is accepted: the upgrade tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
