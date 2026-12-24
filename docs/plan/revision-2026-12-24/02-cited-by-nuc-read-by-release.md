# Ticket: The NUC- ADRs nuc's tests cite, read by the release a tree is read as

## What to build

`traceability_coverage::CITED_BY_NUC` holds a set per release, but `cited_by_nuc` looks a set up by
`== WITHOUT_SCRIPTS`, whatever release the tree names. `tests/releases.rs` holds every set to the
markers of today's tests, so two releases cannot hold different sets either. A second entry,
v0.15.1, where the template adds an ADR that its checks are run by `nuc` (hivevm/nuc-tools#203),
would never be read.

Either the set is read by the release the tree is read as, the latest entry at or before it, and
the test holds each set to the markers that stand for that release; or the key goes and one set
stands, as Simplicity asks while one release holds a list. The ticket decides which, before the
take-up of v0.15.1.

Evidence: the take-up of v0.15.1 that NUC named on #203; no review finding yet.

## Acceptance criteria

- [ ] Given `CITED_BY_NUC` with entries for v0.15.0 and v0.15.1, when a tree of v0.15.1 without the
      runner is checked, then `traceability/coverage` counts the set of v0.15.1; or, where the key
      goes, one set stands and no lookup by release remains.
- [ ] Given a tree of v0.15.0, then it counts the set of v0.15.0 as before (a pin).

## Read first

- Touches: `src/rules/traceability_coverage.rs`, `tests/releases.rs`
- ADRs: API-rules-read-list-without-scripts §5
- Convention: Prose names the constant, not its value.

## Blocked by

- docs/plan/revision-2026-12-24/01-one-reading-of-held-to-the-list.md

## Mode

with the human: which form fits depends on what v0.15.1 ships.
