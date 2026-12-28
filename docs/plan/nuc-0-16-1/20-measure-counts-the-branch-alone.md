# Ticket: Does `nuc measure --branch` count messages from before the branch

## What to build

Milestone 0.16.2, #236. Ticket 12 found out, with a fixture of transcripts, whether `nuc measure
--branch` counts the messages a session sent before the branch existed. Where it does, it counts
only those from the branch's first commit on, as the ADR of ticket 12 decides; a change of what `nuc
measure` prints waits for that ADR of the 0.16.2 batch. Where it does not, a test pins that. The
answer goes on #236 as a status comment.

## Acceptance criteria

- [ ] Given a transcript with messages before and after the branch's first commit, when `nuc measure
      --branch` runs, then a test pins which it counts.
- [ ] Given the answer, when the ticket closes, then #236 carries it in a status comment.

## Read first

- Touches: `src/measure.rs`, `src/measure/`, `src/shell/measure.rs`, `tests/measure.rs`
- ADRs: API-reads-outside-measure-alone, API-command-line-and-claim-exits, and the ADR of ticket 12
  on `--branch` where there is one
- The seam: `tests/measure.rs`

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the fixture tests decide it, it reads no transcript
outside the fixture, and the stop is a change of what `nuc measure` prints that no accepted ADR
decides, which goes to the human first.
