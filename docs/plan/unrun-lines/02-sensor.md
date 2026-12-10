# Ticket: the sensor names the unrun lines of a change, in the checks and in CI

## What to build

`scripts/sensor-unrun-lines.sh` names each line a change adds under `src/` that the `lcov` report
of the instrumented suite counts zero times, one `<file>:<line>` each and a count, and exits 0
whatever it names. It exits 2, naming the cause, where the tool or `llvm-tools-preview` is missing
or the instrumented run fails. It runs as a line of `scripts/check-all.sh` and as a step of the
`sensors` job, after the job installs the pinned tool.

## Acceptance criteria

- [ ] Given a change with one added line a test runs and one no test runs, and an `lcov` report
      handed by `--lcov`, when the sensor runs, then it names the second alone, counts one, and
      exits 0.
- [ ] Given a base named as an argument, when the sensor runs, then the change is the diff against
      that base; without one, against the merge base with the remote's `main`.
- [ ] Given a `cargo` on `PATH` that lacks `llvm-cov`, when the sensor runs, then it exits 2 and
      names how to install the tool; given one whose test run fails, then it exits 2 and names the
      failed run.
- [ ] Given `scripts/check-all.sh` and `checks.yml`, when `docs/check-lists` runs, then both run the
      sensor and its self-test; the `sensors` job installs and verifies the tool first, and its
      timeout covers the cost ticket 01 measured.
- [ ] The overview names the sensor among the sensors of the checks, and the header of `checks.yml`
      names the tool the `sensors` job installs.

## Read first

- Touches: `scripts/sensor-unrun-lines.sh`, `scripts/test-sensor-unrun-lines.sh`,
  `scripts/check-all.sh`, `.github/workflows/checks.yml`, `docs/ARCHITECTURE.md`
- The golden path: `scripts/sensor-tests-kept.sh` and its self-test, for the base and the diff.
- The seam: the self-test, with `--lcov` and stand-ins of `cargo` on `PATH`.

## Blocked by

- docs/plan/unrun-lines/01-tool-and-cost.md

## Mode

unattended. Its stop: where the report of the instrumented run names lines the diff does not add,
or `docs/check-lists` cannot be satisfied without changing a clause of NUC-checks-are-bash, the
session writes what it found here and hands off.
