# OPS-parity-skips-a-stamped-tree: CI runs `scripts/check-all.sh` in the one job of `checks.yml`, and the parity shards and the platforms of Q-4 as required jobs of a second workflow; outside CI, the parity line leaves out a comparison whose inputs equal those of the last full comparison that passed on the machine

- **Status:** ⚪ superseded by OPS-macos-tests-before-a-release
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** `.github/workflows/checks.yml`, `.github/workflows/parity-and-platforms.yml`, the `# Not a gate:` lines of `scripts/check-all.sh`, the parity line of `scripts/check-all.sh` where CI is set and outside it, the stamp of the last full comparison under `.scratch/`, the required checks of `CONTRIBUTING.md`, and the ruleset on `main`
- **Supersedes:** [OPS-parity-and-platforms-run-apart](OPS-parity-and-platforms-run-apart.md)
- **Narrows:** [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md), [NUC-checks-are-bash §5](NUC-checks-are-bash.md)

## Context

This ADR carries every clause of OPS-parity-and-platforms-run-apart and changes one: the parity
line outside CI.

Outside CI, the parity line compares the whole corpus on every run that is not documentation
alone. On 2026-12-23, a run of the gate took 966 seconds, of which the comparison took 965. The
next longest checks were two self-tests of about 600 seconds, which run in changed mode only where
their inputs changed, and the build with its tests, 57 seconds.

A session runs `scripts/check-all.sh` in full before it hands off a ticket. The push of the same
commits then runs the pre-push hook, whose gate compares the same tree a second time. That second
run decides nothing new, and it cost about 16 minutes per push.

The maintainer weighed two ways on 2026-12-23:

- the hooks' changed mode leaves the comparison to CI, which needs a new feature of `nuc gate` and
  moves a difference to CI;
- the harness remembers the inputs of its last full comparison that passed, and skips a run whose
  inputs are the same.

The maintainer chose the second. It needs no change of `nuc`, and every push stays compared.

The rest of this section is the context of OPS-parity-and-platforms-run-apart, as it stood.

Template release v0.13.1 runs a project's checks in one job of CI, which calls
`scripts/check-all.sh` ([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md)). The required
checks name that job alone ([NUC-checks-are-bash §5](NUC-checks-are-bash.md)). This repository ran
each group of checks in a job of its own until it took up v0.13.3.

Two kinds of its work do not fit one job on Linux:

- **The parity comparison.** [TEST-parity-corpus-pinned](TEST-parity-corpus-pinned.md) has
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
`.github/workflows/parity-and-platforms.yml`. Outside CI, the parity line skips a tree whose inputs
equal those of the last full comparison that passed.

1. **The one job.** `checks` calls `scripts/check-all.sh` with the range of the pull request. It
   first sets up the tools the checks need. It also runs each check `nuc.toml` declares, as a step
   of its own.
2. **The second workflow.** It holds two jobs and no other.
   - `parity` runs `scripts/check-parity.sh --shard <k>/<n>`, one matrix entry per shard.
   - `portability` runs `scripts/check-build.sh`, one matrix entry per platform of Q-4.

   Linux x64 has no entry, since `checks` runs there.
3. **The parity line.** Where `CI` is set, `scripts/check-parity.sh` without options leaves the
   comparison out and says that the shards make it. Its self-test runs in `checks`. Outside CI, the
   line compares as before, but for the stamp of clause 6.
4. **The exemption.** `scripts/check-all.sh` names the second workflow on a `# Not a gate:` line.
   The rule `github/check-lists` then lets its jobs run their script themselves. It still fails
   where the workflow runs a script that `scripts/check-all.sh` does not.
5. **The required checks.** The ruleset on `main` requires `checks` and every check run of the
   second workflow. `CONTRIBUTING.md` names `checks` between its `required-checks` markers, and the
   others in the text after them.
6. **The stamp.** Outside CI, the harness remembers the inputs of its last full comparison that
   passed.
   - The inputs are each file the comparison reads from this repository, by its content, tracked or
     untracked and not ignored. They are the files the change of documentation alone leaves out of
     account, read the other way round. The versions of bash and git count among them.
   - After a run without options that compares the whole corpus and passes, the harness writes the
     stamp, a hash of the inputs, under `.scratch/`. A run with `PARITY_ALWAYS` set writes it too.
   - A run without options outside CI whose inputs hash to the stamp leaves the comparison out. It
     says so and passes.
   - A run that fails removes the stamp. A run of a shard, of the hooks' scenarios, or with another
     option writes none and reads none.
   - `PARITY_ALWAYS` set to any value runs the comparison whatever the stamp says.
   - CI reads no stamp. The shards compare every push, as clause 2 says.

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
  first, which Q-2 and TEST-parity-corpus-pinned rule out.
- **The hooks leave the comparison to CI** — every push would save the comparison. But it needs a
  new feature of `nuc gate`, works only from a later release of `nuc` on
  (SEC-gates-switch-per-check), and moves a difference from the push to CI.
- **A stamp in the git directory** — out of every checkout's tree. But `.scratch/` already holds the
  harness's cache, and a stamp beside it is cleared with it.
- **A stamp of the commit, not of the inputs** — simpler. But it misses an untracked file and an
  uncommitted edit, which the comparison reads.

## Sources / Prior art

- Template release v0.13.3: the rule `github/check-lists` of
  [`scripts/host/github/check-github.sh`](../../scripts/host/github/check-github.sh), and its table.
- CI run 50526055989 of this repository: the times of the six shards.

## Consequences

- Positive: a new check is one `run` line or one file in the adapter, and CI runs it. The next
  take-up of a release changes `checks.yml` in its setup steps alone.
- Positive: a push after a full run that passed skips the second comparison of the same tree, about
  16 minutes of each such push (clause 6).
- Negative / trade-offs: the stamp trusts the machine it lies on. A stamp copied from elsewhere, or
  an input the harness does not count, could skip a comparison that would fail. CI still compares
  every push.
- Negative / trade-offs: a push of a change the full run never saw, such as an ADR written after
  it, still runs the whole comparison.
- Negative / trade-offs: the checks of `scripts/check-all.sh` share one runner, so the job takes
  longer than each old job did. The words "Not a gate" name a workflow whose jobs do gate. Nothing
  compares the required checks of the second workflow with its jobs: an entry of a matrix that
  changes needs the list and the ruleset changed with it.

## Enforcement

The rule `github/check-lists` of `scripts/host/github/check-github.sh` holds clauses 1 and 4, and
the part of clause 5 between the markers. The rule `checks/declared` of `nuc` holds that each
declared check has its step. `scripts/test-check-parity.sh` holds clauses 3 and 6 and cites this
ADR. For clause 6 it checks each of the following:

- a full run that passes writes the stamp, and a second run on the same inputs leaves the
  comparison out;
- an edit of a tracked input, a new untracked input, and another version of bash each run it;
- an edit of documentation the comparison does not read leaves it out;
- a run that fails removes the stamp;
- a shard and a run in CI read no stamp, and `PARITY_ALWAYS` compares whatever it says.

**Not mechanically decidable:** the review holds that the second workflow has no third job, and that
the list after the markers matches its matrices. A maintainer holds the ruleset against
`CONTRIBUTING.md`, since no test of this repository reaches it.
