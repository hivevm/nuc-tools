# Ticket: nuc measure prints the hand-off's form, and nuc explain knows each sensor

## What to build

Points 8 and 9 of #236:

- `nuc measure` prints by default the form the hand-off's Measures line takes,
  `tokens <n> + <n> cached`, as clause 4 of API-command-line-and-claim-exits decides;
- `nuc explain <name>` answers for each sensor `nuc sense` ports, under the name `nuc sense` takes.
  It says what the sensor reads and what it reports, as clause 10 of that ADR decides.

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
- API-command-line-and-claim-exits, clauses 4 and 10
- #236, points 8 and 9, with the correction to point 8
- The seam: the measure tests, and the contract tests of `nuc explain`

## Blocked by

- docs/plan/nuc-0-16-0/06-branch-exits-and-the-release-first.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

The maintainer took this ticket back into 0.16.0 on 2026-12-27, after #249. Its ADR is accepted
before the work starts, and flips with the first test that cites it.
