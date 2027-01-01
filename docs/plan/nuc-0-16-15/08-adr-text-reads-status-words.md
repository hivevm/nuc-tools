# Ticket: `nuc sense adr-text` reads the status words of an added line

## What to build

`nuc sense adr-text` also reports a line a commit adds to a project ADR whose sentence names
another ADR by a status that still moves: `proposed` or `accepted` as a word of its own. Once the
ADR is accepted, that sentence can no longer follow the other ADR's status. This is the second part
of this repository's ADR-text check, which the sensor then ports whole
(`API-adr-text-sensor-holds-accepted-text`).

The sentence is read across the lines of its paragraph, and the four forms the script passes
pass. The remaining rows of the script's fixture table become the sensor's cases. With both parts
in, the release chain can replace the script by the sensor.

## Acceptance criteria

- [ ] Given an added sentence with another ADR's identifier and the word `proposed`, when the
      sensor runs, then it reports the line of that word.
- [ ] Given each of the four forms the script passes, when it runs, then it reports nothing.
- [ ] Given `superseded` or `rejected`, or a status word inside an identifier, when it runs, then
      it reports nothing.
- [ ] Given every row of the fixture table of the ADR-text self-test, when the sensor's test runs
      them, then each result equals its row's.

## Read first

- Touches: `src/sense/`, `tests/contract.rs`
- The ADR drafted as `API-adr-text-sensor-holds-accepted-text`.
- `scripts/check-adr-text.sh`, the part after "It fails too", and
  `scripts/fixtures/check-adr-text.txt`.
- The seam: the sensor's unit tests, as ticket 07 left them.

## Blocked by

- docs/plan/nuc-0-16-15/07-tracer-adr-text-holds-accepted-text.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
