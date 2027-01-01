# Ticket: A marker reads each identifier after a clause

## What to build

The readers of the `Verifies:` markers in `src/traceability.rs` end a marker where the grep of the
bash ends it, at the first ` §`. So only the last identifier read can name clauses, and an
identifier after a clause is not read at all. The hand-off of nuc 0.16.15 named it under
*Doubts* ("a marker still ends at ` §`, so an identifier after a clause is not read").

The design revision of nuc-0-16-15 tried it on this tree at ed0b9f5b, with nuc 0.19.0:

- `Verifies: API-citations-name-homes-in-force §1, G-99` on a test passes `nuc check`.
  `traceability/citations` does not read `G-99`, and no other rule reads a criterion.
- The same marker with an ADR that does not exist fails only under `docs/adr-refs`, not under
  `traceability/citations`.
- With `API-no-such-adr-at-all` first and the clause after it, `traceability/citations` fails it as
  `missing`.

Eight markers of this form stand on `main`, among them `tests/contract.rs` line 13477
(`API-citations-name-homes-in-force §1, G-6`), whose `G-6` no reader counts, and the two markers of
API-index-driver-folds-rows in `src/hook.rs` and `tests/hooks.rs` that #342 added. The sessions
write the form because one marker `A §2, A §4` passes by
API-citations-refuse-repeats-per-block §4; it passes because the second `A` is not read.

Read every identifier of a marker, each with the clauses after it, in `cited` and `marked`. The
citations, the coverage of the criteria, the repeats, and the clauses then read the same
identifiers. The bash never met a `§` in a marker, so no copied case should move, but the ADR
must say so. Draft an ADR through `propose-adr`: the reading of the marker is nuc's own since
API-clause-citations-name-held-clauses, and the change turns a tree red where a marker names an
unknown identifier after a clause (Q-1, Q-6). The alternative is a reason that fails an identifier
after a clause, so that the sessions write two markers.

## Acceptance criteria

- [ ] Given a test with `Verifies: A §1, G-99`, where `G-99` is no criterion, when `nuc check`
      runs, then `traceability/citations` fails it.
- [ ] Given a test with `Verifies: A §1, G-6`, when `nuc check` runs, then the criterion G-6
      counts as cited by it.
- [ ] Given `Verifies: A §2, A §2` in one marker, when `nuc check` runs, then it fails as
      `repeated`, and `Verifies: A §2, A §4` still passes.
- [ ] Given the copied fixture tables, when the suite runs, then no case moves, or the ADR lists
      each that does (Q-2).
- [ ] Given the change, when it lands, then an accepted ADR decides it, and `nuc gate` passes from
      the repository root.

## Read first

- Touches: `src/traceability.rs`, `src/rules/traceability_citations.rs`,
  `src/rules/traceability_coverage.rs`, `tests/check.rs`, `tests/contract.rs`
- ADRs: API-citations-refuse-repeats-per-block, API-clause-citations-name-held-clauses,
  TEST-copied-tables-record-the-bash, DEV-checks-change-here-against-copies,
  DEV-own-clauses-change-by-supersession.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the change of a default output is decided by an ADR the human accepts (Q-6).
