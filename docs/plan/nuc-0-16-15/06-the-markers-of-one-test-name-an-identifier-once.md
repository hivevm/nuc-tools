# Ticket: The markers of one test name each identifier once

## What to build

`traceability/citations` fails a test whose `Verifies:` markers name one identifier twice, where
the markers stand in one comment block, one on each line. Today it fails only a marker that names
one identifier twice on its own line. This ticket replaces ticket 01 of the design revision of
2027-01-01, whose file the plan commit deleted.

On 2027-01-01 the acceptance of the five successors of take-up-findings-v0-19-0 (e4d382d8) moved
the markers by its map. Where a test held a marker of a predecessor beside a combined marker, the
map left two markers that name the successor:

```rust
/// Verifies: API-review-binding-passes-take-ups
/// Verifies: API-review-binding-passes-take-ups, API-sensors-ported-pass-take-ups
```

The gate passed. The review of that branch found three such tests, and be2c31ae fixed them. Three
more stand in `tests/contract.rs` at 4e6841f8: `the_usage_names_gate_as_gate_names_itself`,
`upgrade_keeps_a_file_an_own_script_sources_and_lists_each_line`, and
`upgrade_names_the_hooks_it_writes_beside_a_blob_list_judged`.

A check is the fix, not the map: the case arises from any map and from a hand edit alike. The
successor of API-citations-refuse-a-repeated-identifier, drafted in ticket 02, decides it.

## Acceptance criteria

- [ ] Given a comment block with `Verifies: A` and `Verifies: A, B` on two lines, when
      `nuc check` runs, then it reports `A` at the second marker's line, with the reason the
      successor names.
- [ ] Given two tests in one file that each cite `A` once, when `nuc check` runs, then it passes.
- [ ] Given one block with `Verifies: A §2` and `Verifies: A §4`, when `nuc check` runs, then the
      successor decides the result. Where it fails them, the ticket rewrites the two such blocks
      in `src/rules/docs_adr_clauses.rs` and `tests/contract.rs`.
- [ ] Given the three tests of `tests/contract.rs` named above, when the ticket lands, then each
      names every identifier once. `nuc gate` passes from the repository root.
- [ ] Given the copied tables, when the ticket lands, then each case it moves is listed as decided
      by the successor (Q-2).

## Read first

- Touches: `src/rules/traceability_citations.rs`, `src/traceability.rs`, `tests/contract.rs`,
  `tests/check.rs`, `tests/tables.cases`
- The successor of API-citations-refuse-a-repeated-identifier;
  DEV-checks-change-here-against-copies.
- The seam: the check suite, beside the tests of the reason `repeated`.

## Blocked by

- docs/plan/nuc-0-16-15/02-the-adrs-of-the-cleanup.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
