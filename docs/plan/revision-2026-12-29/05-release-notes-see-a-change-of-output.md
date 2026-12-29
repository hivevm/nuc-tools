# Ticket: The release notes sensor names a merge that changes nuc's output and says "none"

## What to build

`nuc sense release-notes` lists, for each merge since the last release, the field *A derived
project acts on* of its hand-off. The notes of a release are written from that list. The
normalization of 2026-12-29 (#281) renamed `API-` ADRs that the messages of `nuc` cite, changed 24
files under `src/`, and said "A derived project acts on: none". The draft notes of 0.16.5 (#284)
left the renamed citations out and claimed no change on a tree of v0.18.0; its review round found
both. The sensor showed "none" for #281, as the hand-off said.

The sensor could also name each merge that changes a file under `src/` beyond its tests while its
field reads "none" or "nothing", so that the author of the notes reads that merge. The convention
*A hand-off names what `nuc` prints differently*, added by this revision, asks the author of the
hand-off; this check would hold it.

An ADR is due before the code: `nuc sense release-notes` is a ported sensor that prints its report
as the bash did (API-sensors-ported-or-own), and naming more changes that. The ADR decides where
the sensor reads which paths are the product: from a project's own configuration, or for this
repository alone.
Draft the ADR with the human through `propose-adr`. The backlog entry *The release notes sensor
misses a release tag off main* touches the same sensor; the ADR may decide both.

## Acceptance criteria

- [ ] Given a merge since the last release that changes a line under `src/` outside its tests and
      whose hand-off says "A derived project acts on: none", when the sensor runs, then it names
      that merge as one whose change of output the field does not state.
- [ ] Given a merge that changes only `docs/`, `tests/`, or `.github/`, when the sensor runs, then
      it reports it as today.

## Read first

- Touches: `src/sense/release_notes.rs`, `src/sense/release_notes/`, `tests/contract.rs`
- ADRs: API-sensors-ported-or-own, NUC-handoff-has-five-sections, NUC-releases-are-semver-tags
- Backlog: `docs/backlog/release-notes-miss-a-tag-off-main.md`

## Blocked by

- None (can start immediately); its ADR comes first.

## Mode

with the human: the ADR is the human's to accept.
