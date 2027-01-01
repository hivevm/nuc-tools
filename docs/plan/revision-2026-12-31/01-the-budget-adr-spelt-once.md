# Ticket: The budget ADR is spelt once, in one part

## What to build

The source named the template's budget ADR in three constants. nuc 0.19.0 (#337) removed
`upgrade::BUDGET_ADR` with its condition (API-upgrade-takes-up-from-floor). Two are left:

- `budget::ADR` in `src/budget.rs`, spelt `concat!("NUC-", "rule-text-is-budgeted")`, which
  `explain::MOVED_WHOLE` reads;
- `close::BUDGET_ADR` in `src/setup/close.rs`, the path of its file, spelt in two parts again.

`upgrade::BUDGET_LIST` and `close::BUDGET_LIST` each restate `budget::LIST`.

Question 1 of the plan take-up-v0-19-0 chose
API-adrs-moved-whole-stay-named (now API-adr-refs-reads-qualified-homes) for a reason it named: the
sources and tests then need no spelling in two parts for the ADRs moved whole.
`explain::BASH_ADR` is spelt in one part since. `budget::ADR` stayed in two parts, as the hand-off
of its ticket 04 named under *Doubts*.

Since the floor of nuc 0.19.0, the close's constant decides nothing. Template release v0.19.0
deleted `docs/adr/NUC-rule-text-is-budgeted.md`, and `nuc` refuses every earlier tree
(API-floor-at-v0-19-0). So `Inputs::budget_adr` is false on every tree `nuc setup --close` runs
on, and the close removes the budget list wherever it stands. The condition is a clause of
API-setup-close-removes-budget-list (its item on `docs/budget.txt`). The floor did not void it,
since it reads the tree, not a release, as the hand-off of #337 says under *Doubts*.

Two ways, the human chooses:

- **Spell it once.** Spell `budget::ADR` in one part. Have the close build its path from
  `budget::ADR` and read `budget::LIST`, and have the upgrade read `budget::LIST`. What each
  command prints, refuses, or plans stays as it is. No ADR changes.
- **Drop the condition.** A successor of API-setup-close-removes-budget-list has the close remove
  the budget list wherever it stands. `close::BUDGET_ADR`, `BUDGET_ADR_DIR`, and
  `Inputs::budget_adr` go, with the read of the shell. `budget::ADR` is spelt in one part as in
  the first way. The successor restates its predecessor whole
  (DEV-own-clauses-change-by-supersession).

Correct the doc comment of `budget::ADR`, which gives the two parts a reason that no longer holds.

The source no longer names the old ADR of the hooks: `explain::HOOKS_RUN_NUC` and
`hooks_run_nuc!` are gone (API-citations-name-homes-in-force).

## Acceptance criteria

- [ ] Given the source, when it is read, then `budget::ADR` spells `NUC-rule-text-is-budgeted`
      without `concat!`, and neither `src/upgrade.rs` nor `src/setup/close.rs` declares a
      constant equal to `budget::LIST`. Under the first way, `src/setup/close.rs` builds the
      path of the ADR's file from `budget::ADR`. Under the second, it names no such path, and an
      accepted successor of API-setup-close-removes-budget-list decides that.
- [ ] Given the change, when `nuc gate` runs, then it passes, and the tests of `nuc upgrade`,
      `nuc setup`, `nuc budget`, and `nuc check` pass unchanged.
- [ ] Given `docs/ARCHITECTURE.md`, when the change lands, then its paragraph on the two-part
      spellings names only the old ADR of the hooks.

## Read first

- Touches: `src/budget.rs`, `src/upgrade.rs`, `src/setup/close.rs`, `src/shell/setup.rs`,
  `src/explain.rs`, `docs/ARCHITECTURE.md`
- ADRs: API-adr-refs-reads-qualified-homes, API-citations-name-homes-in-force,
  API-floor-at-v0-19-0, API-setup-close-removes-budget-list,
  DEV-own-clauses-change-by-supersession, TEST-copies-keep-foreign-identifiers.
- Conventions: *Prose names the constant, not its value*.
- Overlaps revision-2026-12-30/01-one-list-of-the-setup-parts, whose list of the close's removals
  holds `docs/budget.txt`. Whichever ticket runs first takes `BUDGET_LIST`; the other reads it.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the human chooses
between the two ways.
