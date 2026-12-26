# Ticket: `traceability/citations` fails a marker that names one identifier twice

## What to build

On a tree held to the list, v0.15.0 on, `traceability/citations` fails a `Verifies:` marker that
names one identifier twice (#224). It reads the marker as it does today: the rest of the line after
its last marker, and a list that goes on over the next lines of the same comment opener. The
finding names the file, the line the marker starts on, and the identifier. Two markers that each
name an identifier once pass. A tree of a release with bash decides as its bash does.

## Acceptance criteria

- [ ] Given a tree of v0.15.0 with `// Verifies: G-1, G-1`, when `nuc check` runs, then it fails
      with `traceability/citations` at that line, naming G-1, under its own reason key.
- [ ] Given a marker whose list goes on over the next comment line and repeats an identifier there,
      when `nuc check` runs, then it fails at the line the marker starts on.
- [ ] Given two markers that each name G-1 once, when `nuc check` runs, then it passes.
- [ ] Given the same repeated marker on a tree of v0.14.5, when `nuc check` runs, then it decides
      as the bash of v0.14.5 does (a pin).
- [ ] Given the case in `tests/tables.cases`, when `tests/tables.rs` runs, then the row carries
      "decided by <ADR>" with the ADR of ticket 01.
- [ ] Given the issue #224, when the branch is merged, then it is closed with a comment.

## Read first

- Touches: `src/rules/traceability_citations.rs`, `src/traceability.rs`, `tests/tables.cases`
- The ADR of ticket 01 for #224, and DEV-checks-change-here-after-bash
- The golden path: `traceability/coverage`, `held_to_list()` of the rules' inputs
- The seam: the rule's unit tests and the copied tables

## Blocked by

- docs/plan/nuc-0-14-0/01-the-adrs-of-0-14-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause, or a parity row the ADR does not name.
