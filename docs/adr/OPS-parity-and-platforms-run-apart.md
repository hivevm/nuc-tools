# OPS-parity-and-platforms-run-apart: CI runs `scripts/check-all.sh` in the one job of `checks.yml`, and the parity shards and the platforms of Q-4 as required jobs of a second workflow

- **Status:** 🟡 proposed
- **Date:** 2026-12-19
- **Deciders:** Markus Brigl
- **Applies to:** `.github/workflows/checks.yml`, `.github/workflows/parity-and-platforms.yml`, the `# Not a gate:` lines of `scripts/check-all.sh`, the parity line of `scripts/check-all.sh` where CI is set, the required checks of `CONTRIBUTING.md`, and the ruleset on `main`
- **Narrows:** [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md), [NUC-checks-are-bash §5](NUC-checks-are-bash.md)

## Context

Template release v0.13.1 runs a project's checks in one job of CI, which calls
`scripts/check-all.sh` ([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md)). The required
checks name that job alone ([NUC-checks-are-bash §5](NUC-checks-are-bash.md)). This repository ran
each group of checks in a job of its own until it took up v0.13.3.

Two kinds of its work do not fit one job on Linux:

- **The parity comparison.** [TEST-parity-corpus-from-v0-11](TEST-parity-corpus-from-v0-11.md) has
  it as a required job. It runs in six shards of 9 to 19 minutes each (CI run 50526055989), so one
  runner would need about 90 minutes a push.
- **The platforms.** Q-4 asks for the full test suite on Linux arm64, macOS, and Windows too.
  macOS ships bash 3.2, below the bash 4.4 that `scripts/check-all.sh` needs, and the template
  does not write its scripts for Windows. A matrix of the one job would fail there.

Both must stay required, since a check that no merge waits for lets a difference or a red platform
through (Q-1, Q-2, Q-4).

## Decision

We will run every check of `scripts/check-all.sh` in the one job `checks` of `checks.yml`, but for
the parity comparison. The comparison and the platforms run as required jobs of
`.github/workflows/parity-and-platforms.yml`.

1. **The one job.** `checks` calls `scripts/check-all.sh` with the range of the pull request. It
   first sets up the tools the checks need. It also runs each check `nuc.toml` declares, as a step
   of its own.
2. **The second workflow.** It holds two jobs and no other.
   - `parity` runs `scripts/check-parity.sh --shard <k>/<n>`, one matrix entry per shard.
   - `portability` runs `scripts/check-build.sh`, one matrix entry per platform of Q-4.

   Linux x64 has no entry, since `checks` runs there.
3. **The parity line.** Where `CI` is set, `scripts/check-parity.sh` without options leaves the
   comparison out and says that the shards make it. Its self-test runs in `checks`. Outside CI, the
   line compares as before.
4. **The exemption.** `scripts/check-all.sh` names the second workflow on a `# Not a gate:` line.
   The rule `github/check-lists` then lets its jobs run their script themselves. It still fails
   where the workflow runs a script that `scripts/check-all.sh` does not.
5. **The required checks.** The ruleset on `main` requires `checks` and every check run of the
   second workflow. `CONTRIBUTING.md` names `checks` between its `required-checks` markers, and the
   others in the text after them.
6. **Old names.** An accepted ADR may still name a job of the old `checks.yml`: `docs`,
   `traceability`, `devcontainer`, `sensors`, `shell`, `gates`, `build`, or `deps`. It means the job
   `checks`. `parity` and `portability` in `checks.yml` mean the jobs of the second workflow.

   Such an ADR may also name a script that moved from `scripts/` to `scripts/host/github/` under its
   old path: `check-gates.sh`, `check-workflows.sh`, `check-macos-floor.sh`, their self-tests,
   `sensor-action-refs.sh`, or `sensor-repo-settings.sh`. It means the script at its new path.
   `check-action-refs.sh` there runs `sensor-action-refs.sh --require sha`.

   Such an ADR may also have CI run each check as a step of its own. It means the one step that
   calls `scripts/check-all.sh`.

**Out of scope:**

- the number of shards and how the comparisons are dealt to them;
- which platforms Q-4 names;
- the workflows that publish or measure, which are no gates.

## Latitude

None.

## Alternatives considered

- **Everything in the one job** — it follows the template without a narrowing. A push would wait
  about 90 minutes for the comparison, and Q-4 would hold on one platform.
- **The one job as a matrix over platforms and shards** — the template allows a matrix. But each
  entry would run every check again, and `scripts/check-all.sh` does not run on macOS or Windows.
- **The old jobs kept, the rule `github/check-lists` left out** — no change of CI. But every later
  take-up would merge the workflow and the runner by hand again.
- **The comparison nightly, not required** — the shortest wait. But a difference would reach `main`
  first, which Q-2 and TEST-parity-corpus-from-v0-11 rule out.

## Sources / Prior art

- Template release v0.13.3: the rule `github/check-lists` of
  [`scripts/host/github/check-github.sh`](../../scripts/host/github/check-github.sh), and its table.
- CI run 50526055989 of this repository: the times of the six shards.

## Consequences

- Positive: a new check is one `run` line or one file in the adapter, and CI runs it. The next
  take-up of a release changes `checks.yml` in its setup steps alone.
- Negative / trade-offs: the checks of `scripts/check-all.sh` share one runner, so the job takes
  longer than each old job did. The words "Not a gate" name a workflow whose jobs do gate. Nothing
  compares the required checks of the second workflow with its jobs: an entry of a matrix that
  changes needs the list and the ruleset changed with it.
- Follow-ups: the next normalization writes the new names into the ADRs of clause 6.

## Enforcement

The rule `github/check-lists` of `scripts/host/github/check-github.sh` holds clauses 1 and 4, and
the part of clause 5 between the markers. `scripts/test-check-parity.sh` holds clause 3 and cites
this ADR. The rule `checks/declared` of `nuc` holds that each declared check has its step.

**Not mechanically decidable:** the review holds that the second workflow has no third job, and that
the list after the markers matches its matrices. A maintainer holds the ruleset against
`CONTRIBUTING.md`, since no test of this repository reaches it.
