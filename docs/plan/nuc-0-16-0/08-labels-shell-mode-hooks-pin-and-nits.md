# Ticket: The gate's labels, the citation of shell/mode, hooks/pin, and the nits of 0.15.0

## What to build

The small fixes, as the ADRs of ticket 01 say:

- the gate entries `github: check-github.sh` and `github: sensor-action-refs.sh` take the labels
  the ADR names, with no script in them;
- `shell/mode` cites, for a project's own `scripts/*.sh`, a clause that binds them, and
  `NUC-checks-run-by-nuc` only for the paths its clause 6 binds;
- `hooks/pin` fails a pin whose `release` line does not match its blobs, and one whose
  `rule hook/…` lines do not match that release;
- the review nits of 0.15.0 land as tests:
  - the contract test of the pin's judgment of `nuc upgrade` asserts the whole output;
  - a case pins that a `linguist-generated` file is still read for `upgrade/citation`;
  - a case pins the filter of the pin list to regular files.

## Acceptance criteria

- [ ] Given a tree of v0.16.0, when `nuc gate` runs, then no entry's label names a script.
- [ ] Given a project's own `scripts/x.sh` at mode 100644, when `nuc check` runs, then `shell/mode`
      fails it and cites a clause that binds it.
- [ ] Given a pin of `release v0.11.0` with the blobs of v0.16.0, when `nuc check` runs, then
      `hooks/pin` fails it; given a pin with one rule line deleted, it fails too.
- [ ] Given the pin of the shims of v0.16.0 as `nuc upgrade` leaves it, when `nuc check` runs, then
      `hooks/pin` reports nothing.
- [ ] Given the three tests of the nits, when they run against the code before the fix of 0.15.0,
      then each fails.

## Read first

- Touches: `src/gate/lists.rs`, `src/check_lists.rs`, `src/rules/shell_mode.rs`,
  `src/rules/hooks_pin.rs`, `src/pin.rs`, `src/upgrade.rs`, `src/shell/upgrade.rs`,
  `tests/contract.rs`, `tests/tables.cases`
- The ADRs ticket 01 lands for the labels and `hooks/pin`, and API-shell-mode-holds-adapter-scripts
- The review of the take-up of 0.15.0, in the hand-off of #238 and in #240
- The seam: the gate's list tests, the rule tests, and the upgrade module's tests

## Blocked by

- docs/plan/nuc-0-16-0/07-measure-form-and-explain-of-sensors.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.
