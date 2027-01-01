# Ticket: Tracer — `nuc sense adr-text` holds the text of an accepted ADR

## What to build

The tracer bullet of the sensor `adr-text`, a sensor of `nuc`'s own. `nuc sense adr-text` reads
each commit of a range. It reports each commit that changes an accepted project ADR beyond its
Status and Date lines, or deletes one. A commit whose message holds a line
`ADR map:` alone passes. Under `--require` a finding exits 1. This is the first part of check 3 of
#332, decided by the ADR drafted as `API-adr-text-sensor-holds-accepted-text`.

It ports the first part of this repository's ADR-text check. The range, the arguments, and the
report are the script's, as the ADR names them. The base defaults to the merge base with
`origin/main`. A `NUC-` ADR is not read. The core asks the history through a trait it declares
and the shell implements, as `review-binding` does (API-sensors-ported-pass-take-ups).

The rows of the script's fixture table for this part become the sensor's cases. The second part,
the status words, is ticket 08.

## Acceptance criteria

- [ ] Given a commit that changes the Decision of an accepted project ADR, when the sensor runs,
      then it reports the commit, the ADR, and the line. It exits 0.
- [ ] Given the same, when it runs with `--require`, then it exits 1.
- [ ] Given a flip that changes only the Status and Date lines, when it runs, then it reports
      nothing.
- [ ] Given a commit with a line `ADR map:`, or a change of a `NUC-` ADR, when it runs, then it
      reports nothing.
- [ ] Given each row of this part in the fixture table of the ADR-text self-test, when the test
      runs it, then the result equals the row's.
- [ ] Given `nuc explain adr-text`, when it runs, then it names the ADR, and the contract test of
      `nuc sense` knows the name.
- [ ] Given a base or head that does not resolve, when it runs, then it exits 2 with a key
      `[sense/adr-text:<reason>]`.

## Read first

- Touches: `src/sense.rs`, `src/sense/`, `src/shell/`, `tests/contract.rs`
- The ADR drafted as `API-adr-text-sensor-holds-accepted-text`; the successor of
  API-sensors-ported-pass-take-ups; API-command-line-explains-clauses for the keys and exits.
- `scripts/check-adr-text.sh`, `scripts/test-check-adr-text.sh`, and
  `scripts/fixtures/check-adr-text.txt`: the behaviour to port.
- The golden path: `src/sense/review_binding.rs` and its trait `review_binding::Repo`.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
