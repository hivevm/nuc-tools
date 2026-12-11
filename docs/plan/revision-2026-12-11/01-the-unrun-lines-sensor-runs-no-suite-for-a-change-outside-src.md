# Ticket: The unrun lines sensor runs no suite for a change that adds no line under `src/`

## What to build

`scripts/sensor-unrun-lines.sh` runs the whole test suite instrumented on every run of
`scripts/check-all.sh`, in the pre-push hook, and in the `sensors` job, whatever the change
touches. Where the change adds no line under `src/`, the report cannot name a line, so the run
decides nothing and only costs time and the chance of a flaky test. The evidence:

- the run of `scripts/check-all.sh` for the take-up of template release v0.12.3 (pull request
  #128) adds no line under `src/`; it ended red after 796 s, because a test of the instrumented
  run failed once with `Text file busy`, and the sensor had to be run again;
- the sensor took 28 s to 42 s in each of the runs of `scripts/check-all.sh` since it landed;
- four of the eleven merges into `main` since the `Last design revision` line changed nothing
  under `src/`.

The sensor first reads what the change adds under `src/`: the lines the diff adds and the files
git does not track yet. Where that is nothing, it says so and exits 0 without running cargo. It
still checks that cargo-llvm-cov is installed first, so that it exits 2 where the tool is missing,
as OPS-coverage-names-unrun-lines decides. A change that adds a line under `src/` runs as before.

## Acceptance criteria

- [ ] Given a change that adds no line under `src/` and a stand-in of `cargo` that records each
  call and fails its test run, when the sensor runs, then it exits 0, says that the change adds no
  line under `src/`, and the stand-in recorded no instrumented test run.
- [ ] Given a change that adds no line under `src/` and a `cargo` without `llvm-cov`, when the
  sensor runs, then it exits 2 and names the installer, as before.
- [ ] Given a file under `src/` that git does not track yet and no other change, when the sensor
  runs with the failing stand-in, then it runs the suite and exits 2.
- [ ] Given the existing cases of `scripts/test-sensor-unrun-lines.sh`, when the self-test runs,
  then each passes; a case of the red run whose change adds no line under `src/` gains one, with
  the reason in the hand-off.

## Read first

- Touches: `scripts/sensor-unrun-lines.sh`, `scripts/test-sensor-unrun-lines.sh`
- OPS-coverage-names-unrun-lines (*Decision*, *What it reports*), NUC-checks-are-bash §4
- The backlog entry `docs/backlog/stand-in-scripts-race-a-fork.md`, the flaky test this ticket
  runs less often but does not fix
- The seam: the self-test's stand-ins of `cargo` on `PATH`

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where skipping the
run would need a reading of OPS-coverage-names-unrun-lines its *Decision* does not give, the
session writes what it found here and hands off.
