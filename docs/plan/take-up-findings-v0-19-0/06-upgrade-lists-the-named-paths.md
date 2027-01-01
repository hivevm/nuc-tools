# Ticket: `nuc upgrade` lists each line that names a deleted path

## What to build

hivevm/nuc#222 and #224, by the upgrade successor of ticket 01. After the plan, `nuc upgrade`
reads each file that neither release holds. Each line that names a path the release deletes is a
judgment at its `file:line`, under one new key, such as `upgrade/path:named`. A move is a deletion
here. The lines of an accepted project ADR are listed apart, and their message says that the ADR
changes only by a successor.

The base, a hook the blob list pins, and each file the plan deletes are not read. A file with a NUL
byte is not read either.

## Acceptance criteria

- [ ] Given a take-up of v0.19.0, and an own script whose header names
      `.github/scripts/sensor-repo-settings.sh`, when `nuc upgrade` runs, then that line is a
      judgment.
- [ ] Given an accepted project ADR whose *Enforcement* names the same path, when it runs, then its
      line is listed apart.
- [ ] Given a file of the template that names the path, such as `CONTRIBUTING.md`, when it runs,
      then the new key lists nothing there.
- [ ] Given a release that deletes no path, when it runs, then the output keeps its bytes.
- [ ] Given the key list beside the contract test, when it is read, then it holds the new key.

## Read first

- Touches: `src/upgrade.rs`, `src/explain.rs`, `tests/contract.rs`, `tests/support/upgrade.rs`,
  `tests/contract.rule-keys`, `tests/contract.rule-ids`
- The upgrade successor of ticket 01, its rule for a named path.
- Golden path: the item *Citations* of API-upgrade-drops-unchanged-template-tables, which reads the
  tree as the plan leaves it.
- Seam: the contract tests of `nuc upgrade` in `tests/contract.rs`.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/05-upgrade-names-the-merge-the-pin-and-the-lint.md

## Mode

with the human: it changes what every take-up lists, and DEV-one-agent-one-ticket allows no
unattended work.
