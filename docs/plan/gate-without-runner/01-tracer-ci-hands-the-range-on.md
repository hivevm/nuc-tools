# Ticket: `nuc gate --ci` hands the range of a pull request to each check

## What to build

`nuc gate --ci <target> <base> <head>` runs the runner's list for a pull request. Each script and
each ported sensor whose line names a range array gets its values, as the runner fills the array.
The command line, its refusals, and the usage follow API-gate-runs-without-runner, clauses 7, 9, and
14.

This is the tracer bullet: one range, from the command line to a sensor in-process and to a script
run as bash. The fixups check still runs as bash under `--ci` with a target, until ticket 02.
Every self-test runs under `--ci`, until ticket 03 selects them.

## Acceptance criteria

- [ ] Given a branch that deletes a test file, when `nuc gate --ci main <base> <head> --verbose`
  runs, then the tests-kept sensor reports it against `<base>`, in-process.
- [ ] Given a runner line with each of the three arrays on a script run as bash, when `nuc gate
  --ci` runs, then the script gets `<base>`; `<base> <head>`; and `<target> <base> <head>`.
- [ ] Given an empty `<target>`, when `nuc gate --ci "" "" ""` runs, then each script and sensor
  gets what it gets without `--ci`.
- [ ] Given a required sensor that fails on the range alone, when `nuc gate --ci` runs, then it
  exits 1, and `nuc gate` without it exits 0.
- [ ] Given `--ci` with fewer than three values, given twice, or beside `--changed` or `--only`,
  when `nuc gate` runs, then it exits 2 with the usage before any check runs.
- [ ] Given a runner whose array lines differ from the template's, when `nuc gate --ci` runs, then
  it exits 2.
- [ ] Given a ported script, when `nuc gate --ci` runs, then its self-test runs as bash.
- [ ] Given a tree with a runner, when `nuc gate` runs without `--ci`, then every existing contract
  test of the gate passes unchanged, but those that name the usage or refuse `--ci`.
- [ ] Given the README, when a reader looks up `--ci`, then it names the conditions of
  SEC-gate-may-judge-in-ci, clause 7: a released and verified `nuc`, no secret, no write access, and
  not `pull_request_target`.

## Read first

- Touches: `src/gate.rs`, `src/gate/tests.rs`, `src/runner.rs`, `src/runner/tests.rs`,
  `src/shell/gate.rs`, `src/shell/mod.rs`, `tests/contract.rs`, `README.md`
- API-gate-runs-without-runner: clauses 2, 4, 6, 7, 9, and 14
- `scripts/check-all.sh`: the options and the range arrays
- The golden path: how `--only` goes from the options of the shell to the plan of the core
- The seam: `tests/contract.rs`, the tests of `nuc gate`

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the arrays
cannot reach a port without a change to the arguments `nuc sense` takes, the session hands off.
