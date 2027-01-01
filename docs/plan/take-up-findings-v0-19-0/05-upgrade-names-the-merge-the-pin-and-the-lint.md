# Ticket: `nuc upgrade` names the merge, the pin, and the lint

## What to build

Three judgments of `nuc upgrade`, by the upgrade successor of ticket 01:

- **The merge** (hivevm/nuc#217). The message of each `upgrade/file:both` judgment names the
  `git merge-file` command that merges the project's file with the new release's, the old release's
  as its base. The session verifies the form against the git of the Dev Container, and the message
  names the git it needs.
- **The pin** (hivevm/nuc#213). A reference to `hivevm/nuc-tools` in a workflow, whose version
  comment is below the `minimum` the plan leaves in `nuc.toml`, is a judgment at its `file:line`.
  It is read only where the tree holds `.github/`.
- **The lint** (hivevm/nuc#214). A file may be kept because an own script sources it. Where a
  check table the plan drops named it, it is a judgment of its own reason, such as
  `upgrade/file:unlinted`.

The new keys join the key list beside the contract test, and `nuc explain` explains them. Where the
diff passes 400 lines, the pin goes into a ticket of its own, which this file then names.

## Acceptance criteria

- [ ] Given a `both` file, when `nuc upgrade` runs, then its judgment names the command. Run in the
      twin, the command merges the file with the old tag as its base.
- [ ] Given a workflow pin `hivevm/nuc-tools@<sha> # v0.16.10` and a new minimum 0.16.14, when
      `nuc upgrade` runs, then the line is a judgment.
- [ ] Given a pin at the new minimum, or a tree without `.github/`, when it runs, then no such
      judgment stands.
- [ ] Given a kept `.agents/lib/` file that the dropped table "ShellCheck" named, when it runs,
      then the file is a judgment of the new reason.
- [ ] Given every other case of the contract and table tests of `nuc upgrade`, when they run, then
      each passes, or the successor lists it.

## Read first

- Touches: `src/upgrade.rs`, `src/upgrade/checks.rs`, `src/upgrade/sourced.rs`,
  `src/upgrade/toml.rs`, `src/explain.rs`, `tests/contract.rs`, `tests/contract/upgrade_tables.rs`,
  `tests/support/upgrade.rs`, `tests/contract.rule-keys`, `tests/contract.rule-ids`
- The upgrade successor of ticket 01, its items *Output*, *Sourced files*, and the Action pin.
- API-tree-without-adapter-reports-nothing, for the read of `.github/`.
- Golden path: the reason `sourced` and its tests.
- Seam: the contract tests of `nuc upgrade` in `tests/contract.rs`.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/01-the-adrs-of-0-16-14.md

## Mode

with the human: it changes what every take-up lists, and DEV-one-agent-one-ticket allows no
unattended work.
