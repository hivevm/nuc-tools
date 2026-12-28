# Ticket: A sensor lists the files that cite each accepted ADR

## What to build

Milestone 0.16.2, #236 point 2. As the accepted successor of
API-sensors-ported-to-the-list (now API-sensors-ported-or-own) decides,
a sensor of `nuc sense` lists, for each accepted ADR, the files whose `Verifies:` markers cite it,
so a reviewer sees which decision rests on a single file. `nuc explain` knows it. It reports and
fails nothing, and writes its report on the standard output alone.

## Acceptance criteria

- [ ] Given a tree with an ADR cited by one self-test, when the sensor runs, then that ADR's line
      names the one file.
- [ ] Given an ADR with the exemption of NUC-decisions-cite-tests, when the sensor runs, then its
      line says so.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/sense.rs`, `src/sense/`, `src/traceability.rs`, `tests/contract.rs`
- ADRs: the successor of API-sensors-ported-to-the-list (now API-sensors-ported-or-own) from ticket
  12,
  API-command-line-and-claim-exits (now API-command-line-explains-clauses), NUC-decisions-cite-tests
- The golden path: the sensor `tests-kept`

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the contract tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
