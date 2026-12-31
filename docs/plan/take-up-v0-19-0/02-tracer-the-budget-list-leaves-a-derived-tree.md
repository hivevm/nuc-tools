# Ticket: tracer — the budget list leaves a derived tree

## What to build

A derived project keeps no copy of the template's budget list:

- `nuc setup --close` removes `docs/budget.txt` with the rest of the template setup, where the tree
  holds no `docs/adr/NUC-rule-text-is-budgeted.md`, and prints no line for it.
- `nuc upgrade <tag>` on a tree without `TEMPLATE-SETUP.md`, to a release without
  `docs/adr/NUC-rule-text-is-budgeted.md` (v0.19.0 on), deletes `docs/budget.txt`, writes none,
  and lists no judgment for it.
- On a tree with `TEMPLATE-SETUP.md`, the template's tree or a project in its setup, both commands
  leave the list as today.

The explain texts of `upgrade/file` and of the setup say so. It implements the ADR of ticket 01 on
the budget list.

## Acceptance criteria

- [ ] Given a project in its setup with `docs/budget.txt` and no
      `docs/adr/NUC-rule-text-is-budgeted.md`, when `nuc setup --close` runs, then the list is gone
      and the output stays byte for byte as on a tree without the list. Where the budget ADR
      stands, the list stays.
- [ ] Given a closed project, or one whose list is missing, when `nuc setup --close` runs or is
      refused, then nothing about the list is written or printed beyond what the ADR names.
- [ ] Given a derived tree on v0.18.0 whose list equals the old release's, when `nuc upgrade` takes
      up a release without `docs/adr/NUC-rule-text-is-budgeted.md`, then the plan deletes the
      list. A take-up to a release that still ships the budget ADR replaces the list as before.
- [ ] Given a derived tree whose list the project changed or deleted, when `nuc upgrade` runs, then
      the list is deleted or stays absent, and no `upgrade/file` judgment names it.
- [ ] Given a tree with `TEMPLATE-SETUP.md`, when `nuc upgrade` runs, then the list is decided as
      every other path, as today.
- [ ] Given the functional-core and isolation tables, when they run, then they hold the new
      removal and no write outside the repository (Q-8).

## Read first

- Touches: `src/setup/close.rs`, `src/setup.rs`, `src/upgrade.rs`, `src/shell/` (the writes of
  the close and the upgrade), `tests/contract.rs`, `tests/functional_core.rs` and its tables,
  `tests/isolation.rs`, `docs/ARCHITECTURE.md`
- The ADR of ticket 01 on the budget list; API-setup-close-names-side-effects, clauses 6 to 10;
  API-upgrade-merges-rules-and-setup, *The base* and *Every other path*.
- Golden path: the setup parts of `nuc upgrade` (`is_setup_part`) and the removal of the
  `setup-project` skill by the close.

## Blocked by

- docs/plan/take-up-v0-19-0/01-the-adrs-of-0-16-11.md

## Mode

with the human: it changes what `nuc` writes into every derived project, and
DEV-one-agent-one-ticket allows no unattended work.
