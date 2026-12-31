# Ticket: The two findings of the cut: `nuc budget --lower` and review-binding

## What to build

The two findings that the cut of v0.19.0 left for nuc-tools:

- **`nuc budget --lower` cites the home in force.** Its findings on the standard output pass through
  the same citation step as `nuc check`'s.
  - On the template's tree without NUC-rule-text-is-budgeted, a leftover rise cites
    `(OPS-template-rule-text-is-budgeted)`.
  - On a tree that holds that ADR, every byte stays.
  - The refusals `[budget/run:…]` stay.
- **`nuc sense review-binding` passes the template's removal of a `NUC-` ADR.** On the template's
  tree, consider a commit that deletes a `NUC-` ADR accepted before it, together with the ADR's
  lines of the budget list and the blob list. The sensor reads it as a correction and does not
  list it, as the ADR of ticket 01 decides. Commits bd21c2a and de10b75 of the cut are the cases.

Where the human answered the spec's question 5 with an ADR, this ticket implements that ADR.

## Acceptance criteria

- [ ] Given the template's tree without NUC-rule-text-is-budgeted and with a budget line below its
      count, when `nuc budget --lower` runs, then its finding cites
      `OPS-template-rule-text-is-budgeted` and exits 1. The test fails before the fix.
- [ ] Given the same tree with NUC-rule-text-is-budgeted, when `nuc budget --lower` runs, then its
      output stays byte for byte as 0.16.10 prints it.
- [ ] Given a history whose commit deletes an accepted `NUC-` ADR with its budget line, on a tree
      with `TEMPLATE-SETUP.md`, when `nuc sense review-binding` runs, then the commit is not
      listed.
- [ ] Given a commit that deletes a `NUC-` ADR and changes a path outside the record and its
      lists, or one on a tree without `TEMPLATE-SETUP.md`, when the sensor runs, then the commit
      is listed as before.
- [ ] Given the existing cases of the template's correction, when the unit tests run, then each
      passes unchanged.

## Read first

- Touches: `src/shell/budget.rs`, `src/shell/mod.rs` (`cited`), `src/budget.rs`,
  `src/sense/review_binding.rs`, `src/sense/review_binding/tests.rs`, `tests/contract.rs`
- API-budget-silent-on-derived-trees §15 and §18; API-citations-follow-the-clause-home §6 and §7;
  the ADR of ticket 01 on review-binding; OPS-template-corrects-in-place §1.
- `.scratch/cut-v0-19-0-handoff.md`, *Findings for nuc-tools* and the *Doubts* of PR 1.
- Golden path: `cited` on the findings of `nuc check`. The case
  `a_correction_of_the_template_s_adrs_with_their_budget_lines_is_not_listed`.

## Blocked by

- docs/plan/take-up-v0-19-0/01-the-adrs-of-0-16-11.md

## Mode

with the human: both change output that every template session reads, and DEV-one-agent-one-ticket
allows no unattended work.
