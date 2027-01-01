# Ticket: The markers of one test name each identifier once

## What to build

`traceability/citations` fails a test whose `Verifies:` markers name one identifier twice, where
the markers stand in one comment block, one on each line. Today it fails only a marker that names
one identifier twice on its own line. Clause 4 of API-citations-refuse-a-repeated-identifier
passes two markers that each name an identifier once.

On 2027-01-01 the acceptance of the five successors of take-up-findings-v0-19-0 (e4d382d8) moved
the markers by its map. Where a test held a marker of a predecessor on its own line beside a
combined marker, the map left two markers that name the successor:

```rust
/// Verifies: API-review-binding-passes-take-ups
/// Verifies: API-review-binding-passes-take-ups, API-sensors-ported-pass-take-ups
```

The predecessor markers stood beside the successor's because `decides` of a rule may name only an
accepted ADR (fd91fe42). The gate passed. The review of the whole branch found three such tests,
and be2c31ae fixed them. Three more stand on `main` at 76c96d7d, in `tests/contract.rs`. Two came
from that acceptance, and one from the batch acceptance of 2026-12-28 (8ab72340). They are the
tests `the_usage_names_gate_as_gate_names_itself`,
`upgrade_keeps_a_file_an_own_script_sources_and_lists_each_line`, and
`upgrade_names_the_hooks_it_writes_beside_a_blob_list_judged`.

A check is the fix, not the map. The case arises from any map and from a hand edit alike.

The change turns a green tree red, so an ADR of this repository decides it first (Q-6). It may
supersede API-citations-refuse-a-repeated-identifier, or add a reason of its own, off until
`nuc.toml` names it. The ADR chooses, and the human accepts it.

## Acceptance criteria

- [ ] Given a test whose comment block holds `Verifies: A` and `Verifies: A, B` on two lines, when
      `nuc check` runs under the rule as the ADR turns it on, then it reports the identifier `A`
      at the second marker's line, with a reason the ADR names.
- [ ] Given two tests in one file that each cite `A` once, when `nuc check` runs, then it passes,
      as today.
- [ ] Given one comment block with `Verifies: A §2` and `Verifies: A §4`, when `nuc check` runs,
      then the ADR decides whether it passes. Two such blocks stand at 76c96d7d:
      `src/rules/docs_adr_clauses.rs` lines 137 and 138, and `tests/contract.rs` lines 13458 and
      13459. Where the ADR fails them, the ticket rewrites both.
- [ ] Given the three tests of `tests/contract.rs` named above, when the ticket lands, then each
      names every identifier once, and `nuc gate` passes from the repository root.
- [ ] Given the change, when it lands, then an accepted ADR of this repository decides it, and the
      copied tables list each case it moves (Q-2).

## Read first

- Touches: `src/rules/traceability_citations.rs`, `src/traceability.rs`, `tests/contract.rs`,
  `tests/check.rs`
- ADRs: API-citations-refuse-a-repeated-identifier, DEV-checks-change-here-against-copies,
  DEV-own-clauses-change-by-supersession (proposed).
- Skill: `propose-adr` for the ADR.

## Blocked by

- None (can start immediately)

## Mode

with the human: the change needs an ADR, which only the human accepts.
