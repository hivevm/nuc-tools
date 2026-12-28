# Ticket: `nuc budget --lower` lowers the budget lines after a cut

## What to build

Milestone 0.16.2, #236 point 1. As its accepted ADR decides, `nuc budget --lower` rewrites each line
of `docs/budget.txt` whose text is now shorter to the new count, and leaves every line that would
rise; it names each rise for the hand-off. `budget/size` passes after it where the change only cut
text.

## Acceptance criteria

- [ ] Given a cut of a `NUC-` ADR, when `nuc budget --lower` runs, then its line falls to the new
      count, and `budget/size` passes.
- [ ] Given a rise and a cut in one change, when it runs, then only the cut's line moves, and the
      rise is named.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/budget.rs`, `src/rules/budget_size.rs`, `src/shell/mod.rs`, `src/main.rs`,
  `tests/contract.rs`
- ADRs: the ADR of the command from ticket 12,
  API-command-line-and-claim-exits (now API-command-line-explains-clauses),
  API-budget-counts-adrs-in-force, NUC-rule-text-is-budgeted

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the contract tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
