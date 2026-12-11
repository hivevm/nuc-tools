# Spec: the lines a change adds that no test runs

## Problem

A session hands a change to review without knowing which of the branches it added no test runs.
In the work on `nuc upgrade` and in the design revision of 2026-11-22, the first round of review of
three tickets out of five found such branches: refusals no run of the binary decided, a plan
deleting the README, the failure branches of the replay. Each such finding cost a second round, and
each round a full run of the checks.

## Solution

Each run of the checks ends with a report of the lines of the Rust sources the change adds that no
test runs, one `file:line` each and a count. The session reads it before it asks for a review and
writes the tests it lacks then. The report never fails the checks on what it names; it fails them
only where it cannot decide: the tool missing or the instrumented test run red.

## Existing behaviour

- The checks run the test suite once, uninstrumented, in the build, test, and lint check. That stays
  as it is; the report is one more run in a target of its own.
- The contract tests run the built `nuc` under a cleared environment that passes `PATH` and
  `SystemRoot` alone, as `tests/support/` holds. A build without coverage keeps exactly that.
- The Dev Container and the shell job of CI install ShellCheck by a pinned installer with its
  self-test. The coverage tool is installed the same way, beside it.
- No coverage tool is in place, and no test pins coverage behaviour.

## Goals served

None of `docs/SPECIFICATION.md` directly: the report serves the cost of the work, the rounds of
review the design revision measured. Its refusal where it cannot decide follows Q-1.
OPS-coverage-names-unrun-lines records the decision; the maintainer accepted it on 2026-11-22.

## User stories

1. As a session working a ticket, I want the checks to name the lines my change adds that no test
   runs, so that I write those tests before the review rather than after it.
2. As a reviewer, I want the report in the hand-off's checks, so that I spend my round on what a
   report cannot decide: lines a test runs and does not assert on.
3. As the maintainer, I want the tool pinned by checksum in the Dev Container and in CI, so that the
   report is the same in both and no unverified binary runs in the checks.
4. As the maintainer, I want to know what the instrumented run costs each run of the checks and each
   push, so that I can judge the trade the ADR made.
5. As a contributor outside the Dev Container, I want the checks to name the missing tool and how to
   install it, rather than pass without the report.

## Implementation decisions

- The installer of cargo-llvm-cov pins one version and the SHA-256 of its Linux archives for
  x86_64 and aarch64, refuses any other, installs `llvm-tools-preview` through rustup, and has a
  `--verify` and a `--version` as the ShellCheck installer does. The Dev Container runs it on
  creation; the `sensors` job runs it before the sensor.
- The crate names `cfg(coverage)` in the `check-cfg` of its `unexpected_cfgs` lint.
- Built with `cfg(coverage)`, the fixtures' cleared environment passes `LLVM_PROFILE_FILE` where it
  is set, so that the binary a test runs writes its profile where cargo-llvm-cov reads it, not into
  the fixture.
- The sensor takes the diff against the merge base with the remote's `main`, or a base it is given,
  runs the instrumented test suite into `lcov`, and names the added lines under `src/` the report
  counts zero times. `--lcov <file>` reads a given report instead of running the suite, for its
  self-test.
- The sensor is a `run` line of `scripts/check-all.sh`, after the build, test, and lint check, and
  a step of the `sensors` job. The job's timeout grows by what the first ticket measures.

## Testing decisions

- The installer's self-test copies `scripts/test-install-shellcheck.sh`: a served archive whose
  checksum differs is refused and nothing is installed; the Dev Container and the `sensors` job
  install it.
- A test of `tests/support/` decides the environment of a build without `cfg(coverage)`.
- The sensor's self-test copies the fixtures of `scripts/test-sensor-tests-kept.sh`: a repository
  with a change, an `lcov` report handed by `--lcov`, and stand-ins of `cargo` on `PATH` for the
  missing tool and the red run.
- The build with `cfg(coverage)` is decided by the sensor's own run in the checks: a profile lost
  to a fixture fails the instrumented run.

## Out of scope

- Coverage of the bash under `scripts/`, and of what the parity harness runs outside `cargo test`.
- A threshold or a gate on the count.
- Mutation testing.
- Naming the sensor in OPS-rust-stable-behind-scripts; that waits for its next supersession.

## ADR impact

OPS-coverage-names-unrun-lines decides this work; it flips to accepted, on the maintainer's
acceptance of 2026-11-22, in the commit of the first test that cites it. Bound besides:
NUC-checks-are-bash, by its clauses on the run lines, on CI running the same checks, and on what
stays out of the checks; OPS-dev-container-carries-and-reaches; OPS-rust-stable-behind-scripts; and
TEST-fixtures-with-own-home, which the fixtures' variable departs from only as the ADR says. No new
ADR.
