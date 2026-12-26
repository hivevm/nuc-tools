# Ticket: `nuc sense tests-kept` reports every form of a Rust `ignore`

## What to build

On a tree held to the list, the `rs` marker of `nuc sense tests-kept` reports an added
`#[ignore = "<reason>"]` and an added `#[cfg_attr(<predicate>, ignore)]`, beside the bare
`#[ignore]` (#219). The sensor's report has the form it has today. A tree of a release with bash
reports as its bash does. The branch deletes the backlog entry tests-kept-misses-forms-of-ignore.

## Acceptance criteria

- [ ] Given a change that adds `#[ignore = "timed"]` on a tree of v0.15.0, when
      `nuc sense tests-kept` runs, then its report lists the line as an added skip marker.
- [ ] Given a change that adds `#[cfg_attr(windows, ignore)]`, and one that adds
      `#[cfg_attr(windows, ignore = "reason")]`, when it runs, then both are listed.
- [ ] Given the same changes on a tree of v0.14.5, when it runs, then the report is byte for byte
      that of the bash sensor of v0.14.5 (a pin).
- [ ] Given the backlog entry, when the branch lands, then the entry is gone, and #219 is closed
      with a comment after the merge.

## Read first

- Touches: `src/sense/tests_kept.rs`, `docs/backlog/tests-kept-misses-forms-of-ignore.md`
- API-tests-kept-reads-every-ignore, API-sensors-ported-to-the-list, API-sensors-ported-by-git
- The seam: the sensor's tests and the parity rows the ADR names

## Blocked by

- docs/plan/nuc-0-14-0/01-the-adrs-of-0-14-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause.
