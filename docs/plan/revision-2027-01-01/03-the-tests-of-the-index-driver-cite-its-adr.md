# Ticket: The two tests API-index-driver-folds-rows names cite it

## What to build

The *Enforcement* of API-index-driver-folds-rows, accepted on 2027-01-01 (#342), says that the
tests `nuc_as_the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed` and
`the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed` of `tests/hooks.rs` pin its
clause 4. Neither test carries a marker that cites the ADR. The first cites
API-index-driver-is-nuc alone, the second nothing.

`traceability/named-tests` fails both as `unmarked`, which the design revision of nuc-0-16-15
saw with the rule turned on in a copy of `nuc.toml` at ed0b9f5b. The rule is off here since the pin
of 0.16.15, for one finding in an accepted ADR that ticket 08 of revision-2026-12-29 lists. So the
gate passed the change that the rule would have failed.

Add `Verifies: API-index-driver-folds-rows §4` to each test.

## Acceptance criteria

- [ ] Given the change, when `nuc check` runs with `traceability/named-tests` named in a copy of
      `nuc.toml`, then it reports no finding in `tests/hooks.rs`, and only the line of
      API-budget-silent-on-derived-trees that the normalization ticket lists.
- [ ] Given the change, when `nuc gate` runs from the repository root, then it passes.

## Read first

- Touches: `tests/hooks.rs`
- ADRs: API-index-driver-folds-rows, API-named-tests-exist-and-cite, NUC-decisions-cite-tests.

## Blocked by

- None (can start immediately)

## Mode

unattended:

- a test decides its criteria: `traceability/named-tests` on a copy of `nuc.toml`, and the gate;
- its scope is two comment lines of one file, and a wrong result costs one revert;
- it touches nothing the harness ADR keeps with the human, and it is one branch;
- a wrong marker fails `traceability/citations` or `docs/adr-clauses`, and the review reads the
  two lines;
- stop after one review round without a must-fix, or hand off after the second.
