# Ticket: nuc measure prints the hand-off's form, and nuc explain knows each sensor

## What to build

Points 8 and 9 of #236:

- `nuc measure` prints by default the form the hand-off's Measures line takes,
  `tokens <n> + <n> cached`. Or it says which form the hand-off takes: the successor of the
  command line's ADR decides which;
- `nuc explain <name>` answers for each sensor `nuc sense` ports, under the name `nuc sense` takes.
  It says what the sensor reads and what it reports, in the form ticket 01 decides.

## Acceptance criteria

- [ ] Given a branch with sessions, when `nuc measure --branch <name>` runs without options, then
      the line to paste has the form the ADR decides. The measure tests pin the whole output.
- [ ] Given each sensor name `nuc sense` lists, when `nuc explain` runs on it, then it exits 0 and
      names what the sensor reads and what it reports.
- [ ] Given a name that is neither a rule nor a sensor, when `nuc explain` runs, then it refuses as
      today.

## Read first

- Touches: `src/measure.rs`, `src/shell/measure.rs`, `tests/measure.rs`, `src/shell/mod.rs`,
  `src/sense.rs`, `src/sense/`, `tests/contract.rs`
- API-command-line-and-claim-exits, the successor of API-command-line-remap-and-lanes that
  ticket 01 proposes, and what ticket 01 says of `nuc explain`
- #236, points 8 and 9, with the correction to point 8
- The seam: the measure tests, and the contract tests of `nuc explain`

## Blocked by

- docs/plan/nuc-0-16-0/06-branch-exits-and-the-release-first.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

This ticket belongs to 0.17.0: the maintainer cut 0.16.0 to tickets 02 to 05 and 12 on
2026-12-27. Its ADRs stay proposed until then.
