# Ticket: budget/list counts the ADRs in force, and shell/mode holds .github/scripts/

## What to build

- `budget/list` asks `docs/budget.txt` for a line only of each `NUC-` ADR in force, so that the
  line of a superseded one can go and `docs/adr-refs` fails nothing there (#229, point 2);
- `shell/mode` holds `.github/scripts/*.sh` to mode 100755 too (#229, point 4).

## Acceptance criteria

- [ ] Given a tree whose `docs/budget.txt` has no line for a superseded `NUC-` ADR, when
      `nuc check` runs, then `budget/list` and `docs/adr-refs` report nothing.
- [ ] Given a `NUC-` ADR in force without its line, when `nuc check` runs, then `budget/list`
      fails as today.
- [ ] Given `.github/scripts/x.sh` at mode 100644, when `nuc check` runs, then `shell/mode`
      fails it; at 100755 it passes.

## Read first

- Touches: `src/rules/budget_list.rs`, `src/rules/shell_mode.rs`, `tests/tables.cases`
- The ADRs ticket 01 lands for both
- The seam: the rules, with a case each in the copied tables

## Blocked by

- docs/plan/nuc-0-15-0/03-the-floor-at-v0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
