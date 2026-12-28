# Ticket: `nuc explain` names the rules that decide an ADR or a clause

## What to build

Milestone 0.16.2, #236 point 3. As the accepted successor of
API-command-line-and-claim-exits (now API-command-line-explains-clauses)
decides, each rule's metadata names the clauses it decides, and `nuc explain <ADR>` and `nuc explain
<ADR> §n` list the rules, their keys, and the sensors that decide it. A test holds that each clause
a rule names exists in the ADR the tree carries.

## Acceptance criteria

- [ ] Given `nuc explain NUC-main-only-via-pr §4`, when it runs, then it lists the hook rules of
      that clause with their keys.
- [ ] Given a rule whose metadata names a clause the ADR lacks, when the tests run, then a test
      fails.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/rules/mod.rs`, `src/hook.rs`, `src/shell/mod.rs`, `tests/contract.rs`,
  `tests/contract.rule-keys`
- ADRs: the successor of API-command-line-and-claim-exits (now API-command-line-explains-clauses)
  from ticket 12, NUC-rule-text-is-budgeted

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the contract tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
