# Ticket: `nuc gate --ci` runs the self-tests the runner runs, and the parity harness holds it

## What to build

With a target, `nuc gate --ci` selects the self-tests by the runner's rules: by the paths the pull
request changes, all of them where a script, a skill, or a hook changed, and by its inputs alone for
one that repeats the others. The gate scenarios of the parity harness compare `nuc gate --ci` with
`scripts/check-all.sh --ci` (API-gate-runs-without-runner, clauses 11 and 14).

## Acceptance criteria

- [ ] Given a pull request that changes one input of a self-test and nothing under `scripts/`,
  `.agents/skills/`, or `.githooks/`, when `nuc gate --ci` runs, then each self-test that names that
  input runs, and each other one whose `# Inputs:` line names only paths that exist is shown as
  skipped, in the runner's words for a pull request.
- [ ] Given a pull request that changes a path under `scripts/`, `.agents/skills/`, or `.githooks/`,
  when it runs, then every self-test runs, but one with the line `# Repeats the others:` whose
  inputs did not change.
- [ ] Given a checkout that merges `<head>` into the target, when it runs, then the changed paths
  are those against the first parent, not against `<base>`.
- [ ] Given a checkout that is no merge of `<head>`, when it runs, then the changed paths are those
  against the merge base of `<base>` and `HEAD`; given no such merge base, then every self-test runs
  and a notice says why.
- [ ] Given an empty target, when it runs, then every self-test runs.
- [ ] Given rows of the gate scenarios with `--ci` for a merge checkout, a fixup into `main`, a
  push, and a change under `scripts/`, when `scripts/check-parity.sh` runs, then the exit code and
  the result of each check agree on every tree of the template the rows name.
- [ ] Given `nuc gate --ci` made to skip one self-test it must run, when the parity harness runs,
  then it fails and names the row.

## Read first

- Touches: `src/gate.rs`, `src/gate/tests.rs`, `src/shell/gate.rs`, `tests/contract.rs`,
  `tests/parity/gates.tsv`, `tests/parity/gate-scenarios.sh`, `scripts/lib/gate-parity.sh`,
  `scripts/test-check-parity.sh`
- API-gate-runs-without-runner: clauses 6, 11, and 14
- `scripts/check-all.sh`: the changed paths under `--ci`, and `needs_run`
- The golden path: `--changed` of `nuc gate`, and its rows in `tests/parity/gates.tsv`
- The seam: `tests/contract.rs` and the gate scenarios

## Blocked by

- docs/plan/gate-without-runner/02-fixups-of-a-pull-request-in-process.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the selection
and its contract tests fill the session, the harness rows become a ticket of their own; and where
the scenarios lengthen the parity run by more than a minute, the session asks before it adds more
rows.
