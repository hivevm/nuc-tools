# Ticket: Does `nuc measure --branch` count messages from before the branch

## What to build

Milestone 0.16.2, #236. Ticket 12 found out, with a fixture of transcripts, that `nuc measure
--branch` does not count the messages a session sent before the branch existed: it takes each line
of a transcript by its own `gitBranch`, which Claude Code writes from the branch checked out at that
line. Lines on the branch before its first commit count, as work on the branch. What makes a figure
too large is elsewhere: the current branch always counts, so a run on `main` adds every session on
`main`, and an earlier branch of the same name counts too. The maintainer decided no ADR: a test
pins what it counts, the README says that a run on `main` counts the sessions on `main` and that
`--since` cuts an earlier branch of the same name, and the answer goes on #236 as a status comment.

## Acceptance criteria

- [ ] Given a transcript with lines on `main` before a switch, lines on the branch before and after
      its first commit, and lines after a switch back, when `nuc measure` runs on the branch, then a
      test pins that it counts the lines on the branch, those before its first commit included, and
      no line on `main`.
- [ ] Given the README, when the ticket closes, then its section on `nuc measure` says that the
      current branch always counts and that `--since` cuts an earlier branch of the same name.
- [ ] Given the answer, when the ticket closes, then #236 carries it in a status comment.

## Read first

- Touches: `tests/measure.rs`, `README.md`
- ADRs: API-reads-outside-measure-alone,
  API-command-line-and-claim-exits (now API-command-line-explains-clauses)
- The seam: `tests/measure.rs`

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the fixture tests decide it, it reads no transcript
outside the fixture, and the stop is a change of what `nuc measure` prints that no accepted ADR
decides, which goes to the human first; this ticket changes no output.
