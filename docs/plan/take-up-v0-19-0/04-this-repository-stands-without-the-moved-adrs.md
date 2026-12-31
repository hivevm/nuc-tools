# Ticket: This repository's record, sources, and tests stand without the removed ADRs

## What to build

The preparation of the take-up, which needs no tag. The ticket implements the ADR of ticket 01 on
the ADRs moved whole. Afterwards, the take-up deletes NUC-rule-text-is-budgeted and
NUC-template-bash-moves-into-nuc from `docs/adr/`, and also the old ADR of the hooks
(`NUC-hooks-run-nuc`, superseded by NUC-hooks-and-index-run-nuc). That leaves the gate red only on
the base files that the take-up replaces. It does three things:

- `docs/adr-refs` passes a mention of an ADR moved whole where the tree holds its `OPS-` home. The
  list of ADRs moved whole holds the bash ADR too.
- The explain unit test reads its copies of NUC-rule-text-is-budgeted and
  NUC-releases-are-semver-tags from copies of v0.18.0 under the tests. The tests write them through
  the support of the tests (TEST-copies-keep-foreign-identifiers §5), not from `docs/adr/`.
- The contract of `decides` holds a `NUC-` half to the row of the table of moved clauses and to
  that copy. It holds every other clause to an accepted ADR of the tree, as today.

## Acceptance criteria

- [ ] Given a tree with `docs/adr/OPS-template-rule-text-is-budgeted.md` and without
      NUC-rule-text-is-budgeted, when `docs/adr-refs` reads a mention of the removed ADR, then it
      passes. On a tree without the `OPS-` home, the same mention fails `unmatched` as today.
- [ ] Given the copied tables and every contract fixture, when `nuc check` runs, then every
      finding stays byte for byte (Q-6).
- [ ] Given the explain unit test, when it runs, then it reads no file under `docs/adr/`, and it
      fails a copy that drops a moved clause's title.
- [ ] Given the contract test of `decides`, when a `NUC-` half has a row and its copy holds the
      clause, then it passes. When it has no row, then it fails as today.
- [ ] Given a clone of the branch with the three `NUC-` files deleted, when `nuc check` runs, then
      no finding remains outside the base files, `docs/adr/NUC.blobs`, `docs/budget.txt`, and the
      one line on `NUC-hooks-run-nuc` that the map moves (`API-citations-follow-the-clause-home`).
      The files of `docs/plan/template-governance/` pass under the ADR of ticket 01. The hand-off
      names what remains.

## Read first

- Touches: `src/rules/docs_adr_refs.rs`, `src/explain.rs`, `tests/contract.rs`, `tests/check.rs`,
  `tests/support/`,
  `src/testing.rs`, `tests/tables.cases` (where a case of `docs/adr-refs` moves)
- The ADR of ticket 01 on the ADRs moved whole; API-citations-follow-the-clause-home §4, §5, and
  clause 11; TEST-copies-keep-foreign-identifiers; DEV-checks-change-here-against-copies, for a
  change of `docs/adr-refs`.
- The test `the_template_copy_holds_each_moved_clause_by_its_title`, and the contract tests
  `every_clause_a_rule_decides_is_a_clause_of_an_accepted_adr` and
  `a_rule_that_decides_a_moved_clause_names_both_homes`.
- Golden path: the copies of v0.18.0 in the contract tests of the moved citations.

## Blocked by

- docs/plan/take-up-v0-19-0/01-the-adrs-of-0-16-11.md

## Mode

with the human: it changes a rule that every derived project runs, even if no derived verdict
moves, and DEV-one-agent-one-ticket allows no unattended work. The stop: if the dry run still fails
on lines that the ADR does not cover after two attempts, the session lists them here and hands off.
