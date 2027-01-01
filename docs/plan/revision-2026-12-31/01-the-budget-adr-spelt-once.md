# Ticket: The budget ADR is spelt once, in one part

## What to build

The source names the template's budget ADR in three constants:

- `budget::ADR` in `src/budget.rs`, spelt `concat!("NUC-", "rule-text-is-budgeted")`;
- `upgrade::BUDGET_ADR` in `src/upgrade.rs`, the path of its file, spelt in two parts again;
- `close::BUDGET_ADR` in `src/setup/close.rs`, the same path a third time.

`upgrade::BUDGET_LIST` and `close::BUDGET_LIST` each restate `budget::LIST`.

Question 1 of the plan take-up-v0-19-0 chose
API-adrs-moved-whole-stay-named (now API-adr-refs-reads-qualified-homes) for a reason it named: the
sources and tests then need no spelling in two parts for the ADRs moved whole.
`explain::BASH_ADR` is spelt in one part since. `budget::ADR` and the two path constants stayed in
two parts, as the hand-off of its ticket 04 named under *Doubts*. Ticket 02 of that plan added the
two path constants.

Spell the budget ADR in one part, once, and have the upgrade and the close build its path and
the list's from `budget::ADR` and `budget::LIST`. Correct the doc comment of `budget::ADR`, which
gives the two parts a reason that no longer holds. What each command prints, refuses, or plans
stays as it is.

`explain::HOOKS_RUN_NUC` and `hooks_run_nuc!` stay in two parts: their ADR is deleted here, not
moved whole, and `docs/adr-refs` fails a mention of it.

## Acceptance criteria

- [ ] Given the source, when it is read, then `budget::ADR` spells `NUC-rule-text-is-budgeted`
      without `concat!`, `src/upgrade.rs` and `src/setup/close.rs` build its file's path from
      `budget::ADR`, and neither declares a constant equal to `budget::LIST`.
- [ ] Given the change, when `nuc gate` runs, then it passes, and the tests of `nuc upgrade`,
      `nuc setup`, `nuc budget`, and `nuc check` pass unchanged.
- [ ] Given `docs/ARCHITECTURE.md`, when the change lands, then its paragraph on the two-part
      spellings names only the old ADR of the hooks.

## Read first

- Touches: `src/budget.rs`, `src/upgrade.rs`, `src/setup/close.rs`, `src/shell/setup.rs`,
  `src/explain.rs`, `docs/ARCHITECTURE.md`
- ADRs: API-adr-refs-reads-qualified-homes, API-citations-name-the-clause-home,
  TEST-copies-keep-foreign-identifiers.
- Conventions: *Prose names the constant, not its value*.
- Overlaps revision-2026-12-30/01-one-list-of-the-setup-parts, whose list of the close's removals
  holds `docs/budget.txt`. Whichever ticket runs first takes `BUDGET_LIST`; the other reads it.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
