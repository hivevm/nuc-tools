# Ticket: The other citers of moved clauses follow

## What to build

The rest of step 5 of #300, on the mechanism the tracer bullet proved:

- `docs/template-release` names NUC-releases-are-semver-tags §8 and its `OPS-` home in
  `decides`, and its message on a proposed `NUC-` ADR cites as the ADR of ticket 04 decides.
  Clause 4 stays and keeps its citation;
- `nuc sense review-binding` keeps citing NUC-decisions-are-proposed-then-accepted §4, since only
  its third bullet moves and the clause keeps its number and title. The table of moved clauses
  cannot switch it. The sensor only adds the `OPS-` home as a second entry of `decides`, which
  holds one clause per entry, and `nuc explain` names it under that home;
- the contract test of `decides` holds that each rule of the table of moved clauses, and
  `nuc sense review-binding` by name, names both homes.

`docs/opens-no-issue`, `github/opens-no-issue`, and `github/template-identity` cite clauses that
stay, so they do not change. The hand-off says so.

## Acceptance criteria

- [ ] Given a fixture tree of v0.18.0 with a proposed `NUC-` ADR and a moved release line, when
      `nuc check` runs, then the finding is byte for byte what 0.16.9 prints.
- [ ] Given a twin without clause 8 under its title, when `nuc check` runs, then the finding cites
      the `OPS-` home.
- [ ] Given `nuc sense review-binding` on the template's correction, when it runs on any tree, then
      its report text is byte for byte that of 0.16.9. The new part is `decides` and `nuc explain`.
- [ ] Given `nuc explain` with the `OPS-` home of the moved bullet, when it runs, then it lists
      `nuc sense review-binding`.
- [ ] Given a rule of the table of moved clauses, or `nuc sense review-binding`, whose `decides`
      lacks the `OPS-` home, when the contract test runs, then it fails and names it.

## Read first

- Touches: `src/rules/docs_template_release.rs`, `src/sense/review_binding.rs`,
  `src/sense/review_binding/tests.rs`, `src/rules/traceability_coverage.rs`, `tests/contract.rs`,
  `tests/contract.nuc-decides`
- The ADR ticket 04 lands, and the `OPS-` ADRs of ticket 02.
- `src/rules/traceability_coverage.rs`: its set of ADRs cited by `nuc` holds
  NUC-releases-are-semver-tags, whose clause 8 moves.
- The unit test `every_entry_of_decides_is_an_adr_with_at_most_one_clause` of `src/explain.rs`.
- The golden path: the budget rules as ticket 04 left them.
- The seam: the contract tests of `nuc check`, `nuc sense`, and `decides`.

## Blocked by

- docs/plan/template-governance/04-budget-rules-cite-the-moved-clause.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and `nuc sense review-binding`
parses ADR files, a protected part.
