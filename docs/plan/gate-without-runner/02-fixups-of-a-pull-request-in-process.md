# Ticket: `nuc gate --ci` judges the fixups of a pull request without bash

## What to build

The fixups check is a port, no longer a pass. With a pull request into `main`, it fails on each
commit of the range whose subject starts with a fixup prefix, as `scripts/check-fixups.sh` does. Its
finding has a key, the commit as its location, and an explanation (API-gate-runs-without-runner,
clauses 4 and 14).

## Acceptance criteria

- [ ] Given a range with a commit `fixup! x`, when `nuc gate --ci main <base> <head>` runs, then it
  exits 1 and the standard output holds one finding that ends in `[history/fixups:fixup]` and names
  the commit.
- [ ] Given `squash! x` and `amend! x`, when it runs, then each is a finding; given `fixup!x` and
  `a fixup! x`, then neither is.
- [ ] Given the same range and the target `feat/x`, or an empty target, when it runs, then the check
  passes.
- [ ] Given a `<base>` or `<head>` that names no commit, when it runs with the target `main`, then
  the check fails and names the ref.
- [ ] Given a subject that is no UTF-8, or a repository whose configuration asks for another log
  encoding, when it runs, then the verdict is that of the bash check.
- [ ] Given a `scripts/check-fixups.sh` the project changed, when it runs, then the script runs as
  bash with the three values.
- [ ] Given `nuc explain history/fixups`, when it runs, then it prints the reason and exits 0; and a
  `nuc.toml` that lists `history/fixups` is refused as an unknown rule.

## Read first

- Touches: `src/gate.rs`, `src/gate/tests.rs`, `src/shell/gate.rs`, `src/hook.rs`,
  `src/shell/hook.rs`, `src/shell/mod.rs`, `tests/contract.rs`, `tests/contract.rule-ids`,
  `tests/contract.rule-keys`, `docs/ARCHITECTURE.md`, `README.md`
- API-gate-runs-without-runner: clauses 4 and 14; API-hook-fixups-v0-14-2: *Decision*
- `scripts/check-fixups.sh`, whole
- The golden path: `hook/push-fixups`, which reads the subjects of a range already; one reading of a
  fixup subject serves both
- The seam: `tests/contract.rs`

## Blocked by

- docs/plan/gate-without-runner/01-tracer-ci-hands-the-range-on.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where `nuc explain`
cannot name a key that is no rule without a change to its contract, the session hands off with the
finding.
