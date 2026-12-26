# Ticket: A declared check runs as a sensor, or alone

## What to build

Two optional keys of a `[[check]]` table:

- `sensor = true`: `nuc gate` shows the check as a sensor, as the runner showed a sensor. Its exit
  decides as any other check's does, as under the runner.
- `alone = true` (#221): `nuc gate` starts the check only after every other check has ended, and
  starts nothing beside it. Two such checks run one after the other, in the order of the file.
  `--only` and the hooks keep it alone too.

A value other than `true` or `false` refuses `nuc.toml` as unreadable. The branch deletes the
backlog entry the-gate-shows-a-declared-check-never-as-a-sensor.

## Acceptance criteria

- [ ] Given a table with `sensor = true` whose program exits 0 with three lines, when `nuc gate`
      runs, then it shows `sensor: <label> — <first line> (+2 lines; --verbose shows them)`.
- [ ] Given the same table whose program exits 1, when the gate runs, then the gate fails.
- [ ] Given three checks, one with `alone = true`, each recording its start and end, when the
      gate runs, then no other check's interval overlaps the alone check's.
- [ ] Given two alone checks, when the gate runs, then they run one after the other, in the order
      of the file.
- [ ] Given `alone = "yes"` or `sensor = 1`, when any command reads `nuc.toml`, then it refuses
      with exit 2 and `[config/toml:unreadable]`.
- [ ] Given a table of only `label` and `run`, when the gate runs, then it runs side by side and
      as a check, as today (a pin).
- [ ] Given #221, when the branch is merged, then it is closed with a comment.

## Read first

- Touches: `src/config.rs`, `src/gate.rs`, `src/runner/` if the display lives there,
  `tests/check.rs`, `tests/contract.rs`,
  `docs/backlog/the-gate-shows-a-declared-check-never-as-a-sensor.md`
- API-command-line-and-check-keys clause 9, API-gate-runs-runner-lists
- The golden path: ticket 05's reading of an optional key; the runner's display of a sensor
- The seam: `tests/check.rs`, the gate module's tests

## Blocked by

- docs/plan/nuc-0-14-0/05-a-declared-check-takes-files.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause, or an alone check whose test is not stable in three runs.
