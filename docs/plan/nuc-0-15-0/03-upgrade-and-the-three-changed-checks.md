# Ticket: nuc upgrade leaves the template's own work out, and three checks change

## What to build

On a tree of v0.15.0 or later, as the ADRs of ticket 01 say:

- `nuc upgrade <tag>` writes no path under `docs/plan/` or `docs/backlog/` of the release,
  whether the release adds, changes, or deletes it, and lists each with `[upgrade/file:template]`
  (#231);
- `traceability/sensor-tests` accepts a self-test that cites the successor of NUC-checks-are-bash
  on a tree where the old ADR reads superseded by it, and the old one where it is in force (#229,
  point 1);
- `budget/list` asks `docs/budget.txt` for a line only of each `NUC-` ADR in force, so that the
  line of a superseded one can go and `docs/adr-refs` fails nothing there (#229, point 2);
- `shell/mode` holds `.github/scripts/*.sh` to mode 100755 too (#229, point 4).

The maintainer accepted API-sensor-tests-cite-successor, API-budget-holds-adrs-in-force, and
API-shell-mode-holds-adapter-scripts on 2026-12-26. Each stays proposed until its first test lands,
so this ticket flips each to accepted with the test that cites it.

## Acceptance criteria

- [ ] Given a project on v0.15.0 and a release that adds an ADR, a plan, and a backlog entry, when
      `nuc upgrade` runs, then it writes the ADR and lists the other two with
      `upgrade/file:template`, writing neither.
- [ ] Given a release that changes or deletes a path under `docs/plan/` or `docs/backlog/`, when
      `nuc upgrade` runs, then it lists that path with the same key and changes nothing there. The
      case the template meets next: v0.17.0 deletes `docs/plan/v0-16-0-checks-run-by-nuc/spec.md`.
- [ ] Given a tree of v0.16.0 with `scripts/sensor-x.sh` and a self-test that cites
      `NUC-checks-run-by-nuc`, when `nuc check` runs, then `traceability/sensor-tests`,
      `traceability/citations`, and `docs/adr-refs` report nothing on it.
- [ ] Given a tree as v0.17.0 lays it out, without `docs/adr/NUC-checks-are-bash.md` and with
      `docs/adr/NUC-checks-run-by-nuc.md`, and a self-test that cites `NUC-checks-run-by-nuc`, when
      `nuc check` runs, then `traceability/sensor-tests` reports nothing on it (#229).
- [ ] Given a tree of v0.15.0 whose self-test cites NUC-checks-are-bash, when `nuc check` runs, then
      the verdict is the one of today.
- [ ] Given a tree whose `docs/budget.txt` has no line for a superseded `NUC-` ADR, when
      `nuc check` runs, then `budget/list` and `docs/adr-refs` report nothing; a `NUC-` ADR in
      force without its line still fails.
- [ ] Given `.github/scripts/x.sh` at mode 100644, when `nuc check` runs, then `shell/mode`
      fails it; at 100755 it passes.

## Read first

- Touches: `src/upgrade.rs`, `src/upgrade/`, `src/shell/upgrade.rs`,
  `src/rules/traceability_sensor_tests.rs`, `src/rules/budget_list.rs`,
  `src/rules/shell_mode.rs`, `tests/tables.cases`
- The ADRs ticket 01 lands for them
- The golden path: the upgrade module's tests, and the rule tests with a case each in the copied
  tables
- The seam: the upgrade module and the three rules

## Blocked by

- docs/plan/nuc-0-15-0/02-the-floor-at-v0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
