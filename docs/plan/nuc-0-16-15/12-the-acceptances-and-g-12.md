# Ticket: The acceptances and G-12

## What to build

The human accepts the ADRs of tickets 01 and 02, one by one, by an explicit word for each. This
ticket then lands them on `feat/nuc-0-16-15`:

- It flips each ADR the human accepted, and each old ADR its successor replaces.
- It moves the citations of each replaced ADR by a map, through `nuc remap`. The commit carries
  its `ADR map:` line.
- It adds API-adr-text-holds-accepted-text to the `decides` of `src/sense/adr_text.rs` in the
  commit that flips it, and drops the comment that waits for it.
- It lands the human's text of G-12 in `docs/SPECIFICATION.md`. The draft of ticket 01 is its
  start; the human writes or approves the words.

The map moves citations across many files, so the diff may pass 400 lines. Its lines are
mechanical, and the review reads the map and `nuc remap --check`.

An ADR the human does not accept stays a draft, and the hand-off names it. Its ticket's code then
waits, or goes, as the human decides.

## Acceptance criteria

- [ ] Given the human's word for each ADR, when the ticket lands, then each named ADR carries the
      new status. Each replaced ADR carries the successor's link.
- [ ] Given the map, when `nuc remap --check` runs, then it lists no citation left.
- [ ] Given `docs/SPECIFICATION.md`, when it is read, then G-12 names the two Dependabot points,
      in the human's words.
- [ ] Given the change, when `nuc gate` runs from the repository root, then it passes.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`, `docs/SPECIFICATION.md`, `tests/`, `src/`
- NUC-decisions-are-proposed-then-accepted; NUC-documents-are-fixed for the specification.
- The golden path: the acceptance commit e4d382d8 and its map.

## Blocked by

- docs/plan/nuc-0-16-15/03-applies-paths-stand-in-backticks.md
- docs/plan/nuc-0-16-15/04-cited-commits-are-reachable.md
- docs/plan/nuc-0-16-15/05-named-tests-exist-and-cite.md
- docs/plan/nuc-0-16-15/06-the-markers-of-one-test-name-an-identifier-once.md
- docs/plan/nuc-0-16-15/08-adr-text-reads-status-words.md
- docs/plan/nuc-0-16-15/09-action-refs-takes-forms-and-owners.md
- docs/plan/nuc-0-16-15/10-review-binding-requires-and-settings-read-dependabot.md
- docs/plan/nuc-0-16-15/11-the-bash-this-repository-no-longer-needs.md

## Mode

with the human: only the human accepts an ADR and changes the specification.
