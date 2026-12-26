# Ticket: nuc upgrade leaves the template's own work out, and a sensor's self-test cites the successor

## What to build

The tracer bullet of the plan, through `nuc upgrade` and one rule:

- `nuc upgrade <tag>` writes no path under `docs/plan/` or `docs/backlog/` of the release,
  whether the release adds, changes, or deletes it, and lists each with `[upgrade/file:template]`
  (#231);
- `traceability/sensor-tests` accepts a self-test that cites the successor of NUC-checks-are-bash
  on a tree where the old ADR reads superseded by it, and the old one where it is in force (#229,
  point 1).

## Acceptance criteria

- [ ] Given a project on v0.15.0 and a release that adds an ADR, a plan, and a backlog entry, when
      `nuc upgrade` runs, then it writes the ADR and lists the other two with
      `upgrade/file:template`, writing neither.
- [ ] Given a release that changes or deletes a path under `docs/backlog/`, when `nuc upgrade`
      runs, then it lists that path with the same key and changes nothing there.
- [ ] Given a tree of v0.16.0 with `scripts/sensor-x.sh` and a self-test that cites
      `NUC-checks-run-by-nuc`, when `nuc check` runs, then `traceability/sensor-tests`,
      `traceability/citations`, and `docs/adr-refs` report nothing on it.
- [ ] Given a tree of v0.15.0 whose self-test cites NUC-checks-are-bash, when `nuc check` runs, then
      the verdict is the one of today.

## Read first

- Touches: `src/upgrade.rs`, `src/upgrade/`, `src/shell/upgrade.rs`,
  `src/rules/traceability_sensor_tests.rs`, `tests/tables.cases`
- The ADRs ticket 01 lands for both
- The golden path: the upgrade module's tests and the rule tests of `traceability/sensor-tests`
- The seam: the upgrade module and the rule

## Blocked by

- docs/plan/nuc-0-15-0/01-the-adrs-of-0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
