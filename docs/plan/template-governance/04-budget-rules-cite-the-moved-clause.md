# Ticket: The budget rules cite a moved clause, end to end

## What to build

The tracer bullet of the moved clauses. First `propose-adr` drafts how `nuc` cites a clause that
moved to an ADR of another record. The proposal on the table supersedes
API-own-citations-follow-the-successor, since it widens that ADR's table:

- the explain module holds a table of moved clauses: the `NUC-` ADR, the clause number, its bold
  title, and the `OPS-` home;
- a finding cites the `NUC-` clause where the tree's ADR holds that clause under that title;
- otherwise it cites the `OPS-` home;
- `nuc explain` lists the rule under either identifier.

The ADR also decides the budget message, which cites NUC-rule-text-is-budgeted without a clause.
The successor table moves only a citation with a clause. Then `budget/list` and `budget/size` name
both homes in `decides` and cite as the ADR says.

## Acceptance criteria

- [ ] Given a fixture tree of template release v0.18.0, when `nuc check` runs the budget rules,
      then each finding is byte for byte what 0.16.9 prints.
- [ ] Given a twin without NUC-rule-text-is-budgeted, when `nuc check` runs, then each finding
      cites the `OPS-` home of ticket 02.
- [ ] Given a twin whose NUC-rule-text-is-budgeted holds clause 1 under another title, when
      `nuc check` runs, then the finding cites the `OPS-` home.
- [ ] Given `nuc explain` with the `NUC-` clause or with its `OPS-` home, when it runs, then both
      list `budget/list` and `budget/size` with their keys.
- [ ] Given the copied tables and the contract fixtures, when the suite runs, then every case that
      passed with 0.16.9 passes (Q-6).

## Read first

- Touches: `src/explain.rs`, `src/budget.rs`, `src/rules/budget_list.rs`,
  `src/rules/budget_size.rs`, `src/shell/mod.rs` (the call of `cite_in_force` in `cited`),
  `src/rules/traceability_coverage.rs` (its reading of the successor table), `tests/contract.rs`,
  `docs/adr/`,
  `docs/ARCHITECTURE.md` (the explain paragraph of *Building blocks*)
- API-own-citations-follow-the-successor, API-command-line-explains-clauses, and the `OPS-` ADRs of
  tickets 01 and 02.
- `src/rules/traceability_coverage.rs`: it reads the successor table, and its set of ADRs cited by
  `nuc` holds NUC-releases-are-semver-tags, whose clause 8 moves.
- The golden path: the table of successors and its tests, and the move of 0.15.0 for the
  template's bash ADR.
- The seam: the contract tests of `nuc check` and `nuc explain`.
- Skill: `propose-adr`.

## Blocked by

- docs/plan/template-governance/02-the-homes-of-the-moved-clauses.md

## Mode

with the human: the ADR needs the human's acceptance, the tracer bullet is new ground, and
DEV-one-agent-one-ticket allows no unattended work.
