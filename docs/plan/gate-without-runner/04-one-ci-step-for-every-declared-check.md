# Ticket: A step `nuc gate --ci` counts for every declared check

## What to build

The rule `checks/declared` takes a step that runs `nuc gate --ci` as one that runs every check
`nuc.toml` declares (SEC-gate-may-judge-in-ci §8). The README says so.

## Acceptance criteria

- [ ] Given two declared checks and one step `nuc gate --ci "$INTO" "$BASE" "$HEAD_SHA"`, when
  `nuc check` and `nuc gate` run, then `checks/declared` reports nothing, and both checks run.
- [ ] Given the same step with `--verbose` before `--ci` or at the end, when `nuc check` runs, then
  it reports nothing.
- [ ] Given a step `nuc gate`, one with `--only`, one with a range word that is no variable in
  double quotes, or one that ends in `|| true`, when `nuc check` runs, then each declared check is a
  finding.
- [ ] Given the step with an `if:`, a `continue-on-error:`, a `shell:`, or a `working-directory:`,
  or in a job with an `if:` or a `continue-on-error:`, when `nuc check` runs, then each declared
  check is a finding.
- [ ] Given a `uses:` step of the Action with `args: gate --ci …`, when `nuc check` runs, then each
  declared check is a finding.
- [ ] Given a declared check with a step of its own, when `nuc check` runs, then its verdict is the
  one of `nuc` 0.9.0, an `if:` on the step included.
- [ ] Given the step in a job with `defaults:` or on Windows, in a workflow with `defaults:`, as a
  `run: |`, or with `"$base"`, when `nuc check` runs, then each declared check is a finding.
- [ ] Given the README, when a reader looks up who calls `nuc gate`, then it names a job of CI
  beside a user and a shim, and says that one step counts for every declared check.

## Read first

- Touches: `src/rules/checks_declared.rs`,  `tests/contract.rs`,
  `README.md`
- SEC-gate-may-judge-in-ci: clause 8
- The golden path: the reading of the workflow in `checks/declared`
- The seam: the unit tests of the rule, and one contract test for the gate

## Blocked by

- docs/plan/gate-without-runner/01-tracer-ci-hands-the-range-on.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and this one changes a parser of
repository content. The stop: where the reading of a job's keys has to change for a check with a
step of its own, the session hands off.
