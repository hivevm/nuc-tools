# Ticket: `nuc gate` runs a list of its own on a release without a runner

## What to build

The core of `nuc gate` knows for each release whether it ships a runner, and plans the list `nuc`
carries where it ships none (API-gate-runs-without-runner §13). The shipped binary carries no such
list yet, so on every tree without a runner it exits 2 as today, with a message that names the
release. The tests hand the core a fixture list, cut from the runner of template release v0.14.3.

## Acceptance criteria

- [ ] Given a fixture list for a later release and a tree that names it, when the core plans the
  gate, then every entry is planned in-process, without a script, a blob, or bash. Given a tree that
  names a release newer than any the core knows, then the list of the newest release is planned.
- [ ] Given the fixture list and `--ci main <base> <head>`, when the core plans, then each sensor
  entry gets the words its runner line names, the fixups entry gets all three, and an entry of rules
  gets none; given an empty target, then no entry gets a range.
- [ ] Given that release and a runner in the tree, when the core plans, then the run is not decided;
  and so is a release with a runner whose tree has none.
- [ ] Given `unreleased`, when a runner lies in the tree, then it is read; when none does, then the
  newest list is planned.
- [ ] Given a README that is missing, cannot be read, names no release, or names a tag `nuc` cannot
  place, when no runner lies in the tree, then the run is not decided.
- [ ] Given a rule of an entry `nuc.toml` leaves off, when the core plans, then the line of the
  entry names it; given all of them off, then the entry is skipped with that reason.
- [ ] Given a `nuc.toml` that is missing, unreadable, too new, or names an unknown rule, when the
  core plans, then each entry of rules is planned to run or to fail, and none is skipped; and when
  the shell runs a planned entry with that `nuc.toml`, then the entry fails.
- [ ] Given a label of an entry and `--only`, when the core selects, then that entry alone is
  planned; given a declared check with the label of an entry, then the run is not decided.
- [ ] Given the fixture list, when its test runs, then each rule that reports at that release stands
  in exactly one entry, but `checks/declared` and the `hook/` rules; each label but that of
  `shell/mode` is the runner's; and each check of the runner the list lacks is named with its
  reason.
- [ ] Given the binary and a tree of v0.14.3 without a runner, when `nuc gate` runs, then it exits 2
  and names the release.

## Read first

- Touches: `src/gate.rs`, `src/gate/tests.rs`, `src/placement.rs`, `src/catalogue.rs`,
  `src/shell/gate.rs`, `tests/contract.rs`, `tests/runners/`, `tests/support/gate.rs`,
  `docs/ARCHITECTURE.md`
- API-gate-runs-without-runner: clauses 1, 4, 9, and 13
- The golden path: `gate::plan`, which plans the runner's list
- The seam: `src/gate/tests.rs`, with the lists as a parameter of the core

## Blocked by

- docs/plan/gate-without-runner/02-fixups-of-a-pull-request-in-process.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and this one is a fail-closed
path. The stop: where a list cannot be a parameter of the core without a way for a caller to hand
the binary one, the session hands off.
