# Ticket: the parity harness compares `nuc gate` with the runner

## What to build

A table of gate scenarios in the parity harness. Each scenario builds a fixture repository on each
template tree of the corpus, with the runner of that release and stubs or the real ported scripts,
and runs the runner and `nuc gate` on it. A stub of a ported script is not the template's blob, so
`nuc gate` runs it as bash. It compares the exit code and each check's result: pass,
fail, or skipped. A self-test `nuc gate` leaves to CI counts as agreeing where the runner runs it
green. Wording, order, and timings are left out. Scenarios cover `--changed` on and off, a failing
ported check, a failing bash check, a `nuc.toml` that keeps a rule off, and a ported script the
project changed.

## Acceptance criteria

- [ ] Given each template tree of the corpus, when the harness runs the gate scenarios, then the
  runner and `nuc gate` agree on the exit code and on each check's result.
- [ ] Given a stand-in `nuc gate` that passes a failing check, when the harness runs, then it fails
  and names the scenario and the check.
- [ ] Given a scenario that names a tree the corpus lacks, when the harness runs, then it fails.
- [ ] The harness's header and its self-test cite API-gate-runs-check-all-list.

## Read first

- Touches: `scripts/check-parity.sh`, `scripts/test-check-parity.sh`, `scripts/lib/`,
  `tests/parity/`, `.github/workflows/checks.yml` (its shard costs)
- TEST-parity-corpus-from-v0-11, API-gate-runs-check-all-list §10, SEC-gates-switch-per-check §5
- The golden path: the sensor scenarios and the branch scenarios of the harness

## Blocked by

- docs/plan/nuc-gate/06-jobs-and-lock.md

## Mode

with the human: it changes a required check and CI, protected parts, and DEV-one-agent-one-ticket
allows no unattended work. The stop: a difference the runner's own nondeterminism causes is written
here, never retried away.
