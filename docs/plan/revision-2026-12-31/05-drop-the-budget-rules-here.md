# Ticket: Drop the budget rules from this repository's nuc.toml

## What to build

The drop proposal of the design revision of take-up-v0-19-0
([`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done)).

This repository's `nuc.toml` turns on `budget/list` and `budget/size`. They read nothing here:

- since the pin of `nuc` 0.16.10 (#310), they are silent on a tree without `TEMPLATE-SETUP.md`
  (API-budget-silent-on-derived-trees);
- since the take-up of v0.19.0 (#318), this tree holds no `docs/budget.txt`.

The gate's entry *Budget check* runs them in 0 s and reports "nuc check passed (2 rules)". They
prevented nothing since the line of the last revision. A trial on 2026-12-31 left both out: `nuc
check` passed with 41 rules, and `nuc gate --only "Budget check"` printed "skipped — nuc.toml leaves
off budget/list, budget/size".

Remove the two lines and the words of the comment above `minimum` that name the budget, where
they speak of this tree. The rules stay in `nuc`, which runs them on the template's tree.

## Acceptance criteria

- [ ] Given the change, when `nuc gate` runs, then it passes, and *Budget check* reads skipped.
- [ ] Given the change, when CI runs `nuc gate --ci`, then it passes.

## Read first

- Touches: `nuc.toml`
- ADRs: API-budget-silent-on-derived-trees, API-gate-runs-lists-per-release,
  API-toml-minimum-rules-workflows, OPS-template-rule-text-is-budgeted.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human decides each drop (NUC-design-is-revised §7).
