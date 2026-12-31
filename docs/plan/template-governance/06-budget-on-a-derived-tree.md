# Ticket: The budget rules stay silent on a derived tree

## What to build

On a tree without `TEMPLATE-SETUP.md`, a derived project, `budget/list` reports no missing list,
and `budget/size` counts nothing. The template's tree keeps every finding of both rules. First
`propose-adr` drafts the successor of API-budget-counts-and-lowers. It restates clauses 3, 4, and 9
and its Enforcement for a derived tree. The plan recommends that a derived tree gets no
`budget/list` finding at all, a malformed line included: a red case turns green, which Q-6 allows.
Growth on a derived project is measured by Q-13 through `nuc sense rule-load` instead.

The explain texts of both rules say what they decide on each kind of tree. `nuc budget --lower`
keeps refusing a derived tree.

## Acceptance criteria

- [ ] Given a derived tree without a list, when `nuc check` runs, then neither budget rule reports
      a finding.
- [ ] Given a derived tree whose list holds a line that rose, when `nuc check` runs, then
      `budget/size` reports nothing.
- [ ] Given the template's tree, when `nuc check` runs the copied budget table, then every case of
      the template passes as before.
- [ ] Given a derived tree whose list holds a malformed line, when `nuc check` runs, then it
      reports what the ADR decides, no finding as the plan recommends.
- [ ] Given the case of a listed item that grew in a project, line 69 of the copied budget table,
      when the suite runs, then it moves to a pass. The case of line 68 stays as it is.
- [ ] Given each derived-project case of the copied budget table that moves, when the suite runs,
      then it is listed as decided by the successor, with its cause (Q-2).
- [ ] Given a green tree of v0.16.0 to v0.18.0, when 0.16.10 runs, then it stays green (Q-6).

## Read first

- Touches: `src/rules/budget_list.rs`, `src/rules/budget_size.rs`, `src/budget.rs`,
  `tests/tables/check-budget.txt` (the derived-project cases), `tests/tables.cases`,
  `tests/check.rs` (the budget tests), `docs/adr/`, `docs/ARCHITECTURE.md` (*Budget*)
- API-budget-counts-and-lowers, TEST-copied-tables-record-the-bash, and the `OPS-` home of the
  budget from ticket 02.
- The golden path: API-budget-counts-and-lowers §3 and §6, which listed the moved cases last time.
- The seam: the copied budget table and the unit tests of `budget/size`.
- Skill: `propose-adr`.

## Blocked by

- docs/plan/template-governance/04-budget-rules-cite-the-moved-clause.md

## Mode

with the human: the ADR needs the human's acceptance, and DEV-one-agent-one-ticket allows no
unattended work.
