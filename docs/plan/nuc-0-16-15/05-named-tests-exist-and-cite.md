# Ticket: The tests an *Enforcement* names exist and cite their ADR

## What to build

A rule `traceability/named-tests`, off until `nuc.toml` names it, holds each test that an accepted
project ADR's *Enforcement* names. The test must exist, in the file the text names where it names
one. A Rust test must carry a `Verifies:` marker that cites the ADR. This is check 2 of #332, part
five of the template's old traceability check, decided by the ADR drafted as
`API-named-tests-exist-and-cite`.

The rule reads names and files as the two scripts of mbrigl/opamp-fleet read them. Their
self-tests' cases become its cases, where the ADR takes them.

The diff may pass 400 lines: the reading of the file a sentence names is one grammar, and its cases
come from the scripts whole. Where it does, the reason stands in the hand-off.

## Acceptance criteria

- [ ] Given an *Enforcement* that names `` `a_named_test_here` `` and no file defines it, when the
      rule runs, then it fails `traceability/named-tests:undefined` at the ADR's line.
- [ ] Given a text that names `` `a_named_test_here` in `tests/x.rs` `` and only `tests/y.rs`
      defines it, when it runs, then it fails `traceability/named-tests:elsewhere`.
- [ ] Given a Rust `#[test]` of that name without the ADR's marker, when it runs, then it fails
      `traceability/named-tests:unmarked` at the test's line.
- [ ] Given a draft, superseded, or rejected ADR, or a name of fewer than three underscores, when
      it runs, then it passes.
- [ ] Given a `nuc.toml` that does not name the rule, when `nuc check` runs, then no finding of the
      rule stands, and `tests/tables.cases` is unchanged.
- [ ] Given this repository's tree, when the built `nuc` runs the rule, then the hand-off names
      what it finds. The ticket fixes each test that lacks its marker.

## Read first

- Touches: `src/rules/`, `src/rules/mod.rs`, `src/traceability.rs`, `tests/check.rs`,
  `tests/contract.rule-keys`
- The ADR drafted as `API-named-tests-exist-and-cite`; NUC-decisions-cite-tests.
- mbrigl/opamp-fleet `scripts/check-named-tests.sh`, `scripts/check-named-test-markers.sh`, and
  their self-tests.
- The golden path: `src/rules/traceability_coverage.rs` for how markers are read.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
