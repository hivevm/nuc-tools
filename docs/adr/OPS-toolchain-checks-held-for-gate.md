# OPS-toolchain-checks-held-for-gate: Rust stable pinned and run behind `scripts/check-build.sh` and `scripts/check-deps.sh` as checks `nuc.toml` declares, CI's checks in `nuc gate --ci` of the one job of `checks.yml`, the parity shards and the platforms Linux arm64 and Windows as required jobs of a second workflow, macOS in the build of a release and of its test, the scripts of the workflows that are no gate held to a declared check; outside CI, the parity check skips a stamped tree

- **Status:** ⚪ superseded by OPS-toolchain-checks-held-without-parity
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `scripts/check-build.sh`, `scripts/check-deps.sh`, their tables `[[check]]` in `nuc.toml`, `.github/workflows/checks.yml`, `.github/workflows/parity-and-platforms.yml`, the macOS step of the build job of the release workflow and of `.github/workflows/release-test.yml`, the `not_gates` of `nuc.toml`, the parity check `nuc.toml` declares where CI is set and outside it, the stamp of the last full comparison under `.scratch/`, the checks `nuc.toml` declares whose program is `cargo` and the step of `.github/workflows/checks.yml` that runs them, the benchmark workflow, the Build, Test & Run section of `README.md`, the required checks of `CONTRIBUTING.md`, and the ruleset on `main`
- **Supersedes:** [OPS-toolchain-checks-declared-for-gate](OPS-toolchain-checks-declared-for-gate.md)
- **Narrows:** [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md), [NUC-checks-are-bash §5](NUC-checks-are-bash.md)
- **Role:** toolchain

## Context

This ADR carries every clause of OPS-toolchain-checks-declared-for-gate. It gives clause 9 back the
guarantee that record lost at the take-up of template release v0.15.0. From `nuc` 0.14.0 on,
`github/check-lists` holds each script that a workflow under `not_gates` runs. A table `[[check]]`
of `nuc.toml` or an entry of the list `nuc` carries holds it, or the rule fails
([API-not-gates-scripts-held](API-not-gates-scripts-held.md)). This repository's `nuc.toml` names
`minimum` 0.14.0, so the rule holds its four workflows under `not_gates`.

The rest of this section is the context of OPS-toolchain-checks-declared-for-gate, as it stood.

That record carried every clause of OPS-macos-tests-before-a-release and changed what the take-up of
template release v0.15.0 moves. That release drops `scripts/check-all.sh` and its
`# Not a gate:` lines. `nuc gate` runs the list `nuc` carries and the tables `[[check]]` of
`nuc.toml`. The job `checks` runs `nuc gate --verbose --ci` in place of the runner
([SEC-gate-judges-in-ci §8](SEC-gate-judges-in-ci.md)). A step `nuc gate --ci` runs every declared
check, so a declared check needs no step of its own. The key `not_gates` of `nuc.toml` names the
workflows that are no gate
([API-toml-names-no-gate-workflows](API-toml-names-no-gate-workflows.md)).

So clauses 4, 5, 8, and 9 name the tables `[[check]]`, `nuc gate --ci`, and `not_gates` in place
of the runner's lines. Clause 9 loses one guarantee. `github/check-lists` failed where a workflow
that is no gate ran a script the runner's list did not. The list `nuc` carries names no script of
the project, so the rule no longer holds that.

This ADR also restores three parts the two records before OPS-macos-tests-before-a-release had:

- the workflows that publish or measure, out of scope;
- the `Verifies:` marker by which the golden path's tests cite this ADR;
- the platforms of the matrix `os`, among what the review holds.

The rest of this section is the context of OPS-macos-tests-before-a-release, with the names of the
runner moved.

That record carried every clause of OPS-parity-skips-a-stamped-tree and of
OPS-rust-through-the-runner. It changed one thing: macOS no longer runs on every pull request.

**What macOS cost.** The two ADRs made `portability (macos-latest)` a required check of every pull
request. GitHub's hosted macOS runners are short. On 2026-12-25 the job was cancelled twice on
one pull request, each time with "The job was not acquired by Runner of type hosted even after
multiple attempts". Each such cancel holds the merge until a maintainer starts the job again.
In the runs GitHub still lists, from 2026-12-24 on, the job passed 8 times and failed none. That
history is short, and older runs are gone.

**What macOS is for.** A release of `nuc` ships the binary `nuc-aarch64-apple-darwin`, and a
derived project runs it on macOS (Q-4). The maintainer reasoned on 2026-12-25 that macOS matters
when a release or a Feature is published. So the test suite on macOS has to pass before a binary
is built, not before every merge.

**Where a release builds.** The release workflow builds each binary in one job per target, macOS
among them. `.github/workflows/release-test.yml` builds the same targets the same way. It runs on
every pull request that changes `Cargo.toml` or `Cargo.lock`. A release of `nuc` moves the version
in both (OPS-nuc-version-by-change), so its pull request runs it.

Q-4 asks that the full test suite pass in CI on each platform it names. It does not say on which
event. The test suite in the release's build keeps macOS in CI.

The rest of this section is the context of the two old ADRs, as it stood.

**The toolchain.** The specification fixes the language: Rust stable with the toolchain pinned
(*Constraints*). The supply chain asks for dependencies audited by `cargo deny` and `cargo audit` on
every pull request, every ignored advisory with its reason (Q-3). The integrity of the gates asks
that nothing passes when it cannot decide (Q-1). Hook latency is measured over 1,000 calls (Q-5).
The project is small: one maintainer, agents working the tickets
([DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md)).

The catalogue entry *Toolchain* offers three forms:

- *The linter's own rules first* fits a one-person tool, and the design revision adds what the
  mistakes call for.
- *One tool per kind* adds a tool for each column of its table.
- *Mutation testing on a schedule* fits a quality goal that asks for tests that decide, as Q-1
  does.

A design revision has since called for mutation testing, which
[DEV-review-reads-mutants-outside-gate](DEV-review-reads-mutants-outside-gate.md) decides. None has
called for a duplication tool.

`cargo deny check` and `cargo audit` both fetch the RustSec advisory database, so the script that
runs them needs the network. The pre-push hook runs every check of the gate, so it needs the
network too.

`nuc.toml` declares the check `cargo fmt --all --check`, which `nuc gate` runs after the list `nuc`
carries ([API-command-line-and-exits](API-command-line-and-exits.md)). The rule `checks/declared`
holds each declared check to a step of `checks.yml`. The step `nuc gate --ci` counts for all of them
([SEC-gate-judges-in-ci §8](SEC-gate-judges-in-ci.md)). `rustfmt` of another version formats the
same code otherwise, at times. The rustup proxy `cargo` reads `rust-toolchain.toml` from the
directory it runs in and its parents. So a step run from the root of the checkout uses the pinned
toolchain.

**The one job.** Template release v0.13.1 runs a project's checks in one job of CI, which calls the
runner, and from v0.15.0 `nuc gate --ci` ([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md)).
The required checks name that job alone ([NUC-checks-are-bash §5](NUC-checks-are-bash.md)). This
repository ran each group of checks in a job of its own until it took up v0.13.3.

Two kinds of its work do not fit one job on Linux:

- **The parity comparison.**
  [TEST-parity-runs-as-declared-check](TEST-parity-runs-as-declared-check.md) has it as a required
  job. It runs in six shards of 9 to 19 minutes each (CI run 50526055989). One runner would need
  about 90 minutes a push.
- **The platforms.** Q-4 asks for the full test suite on Linux arm64, macOS, and Windows too. macOS
  ships bash 3.2, below the bash 4.4 that the project's scripts need. The template does not write
  its scripts for Windows. A matrix of the one job would fail there.

The comparison and the platforms Linux arm64 and Windows stay required. A check that no merge waits
for lets a difference or a red platform through (Q-1, Q-2, Q-4).

**The stamp.** Outside CI, the parity check compared the whole corpus on every run that was not
documentation alone. On 2026-12-23, a run of the gate took 966 seconds, of which the comparison
took 965. A session runs `nuc gate` in full before it hands off a ticket. The push of
the same commits then runs the pre-push hook, whose gate compares the same tree a second time. That
second run decides nothing new, and it cost about 16 minutes per push.

## Decision

We will test macOS in the build of a release, not on every pull request, and run the checks as
the clauses below say.

1. **The toolchain.** One fixed stable version in `rust-toolchain.toml`, with the components
   `rustfmt` and `clippy`. A pull request moves it.
2. **`scripts/check-build.sh`** runs, in this order: `cargo fmt --check`;
   `cargo clippy --all-targets --locked -- -D warnings`; `cargo build --locked`;
   `cargo test --locked`. The README names these as its Build, Test, and Lint commands.
3. **`scripts/check-deps.sh`** runs `cargo deny check` against `deny.toml` and `cargo audit`. An
   ignored advisory carries its reason in the file that ignores it. Without the network the script
   fails. It never passes on a database it failed to fetch (Q-1).
4. **The one job.** Each of the two scripts is a table `[[check]]` of `nuc.toml`, whose `run` is
   `bash` and the script. `checks` runs `nuc gate --verbose --ci` with the range of the pull
   request. It first sets up the tools the checks need, `nuc` among them. `nuc gate --ci` runs
   every check `nuc.toml` declares.
5. **Declared checks.** A check `nuc.toml` declares may run `cargo` itself, outside
   `scripts/check-build.sh`.
   - It runs in the job `checks`, through the step `nuc gate --ci`.
   - It runs from the root of the checkout, as `nuc gate` runs every declared check.
   - The vector names no toolchain, such as an argument `+<toolchain>`. `cargo` then runs the
     toolchain that `rust-toolchain.toml` pins, as `scripts/check-build.sh` does.
   - Every other cargo build, test, format, and lint stays behind `scripts/check-build.sh`.
6. **The second workflow.** `.github/workflows/parity-and-platforms.yml` holds two jobs and no
   other. Each has `fail-fast` off, so that one red entry does not hide another.
   - `parity` runs `scripts/check-parity.sh --shard <k>/<n>`, one matrix entry per shard.
   - `portability` runs `scripts/check-build.sh`. Its matrix `os` holds `ubuntu-24.04-arm` and
     `windows-latest`. Linux x64 has no entry, since `checks` runs there. macOS has none, by
     clause 7.
7. **macOS.** The build job of the release workflow runs `scripts/check-build.sh` on its macOS
   runner, before it builds the binary. The build job of `release-test.yml` runs the same step.
   - A red step there stops the job. The release then publishes nothing.
   - `release-test.yml` runs on the pull request that moves the version, so the maintainer sees
     macOS before the tag.
   - Neither is a required check, since a required check that does not run blocks the merge.
8. **The parity check.** `nuc.toml` declares `scripts/check-parity.sh` without options. Where `CI`
   is set, it leaves the comparison out and says that the shards make it. Its self-test is declared
   too and runs in `checks`. Outside CI, the check compares as before, but for the stamp of
   clause 11.
9. **The exemption.** `not_gates` of `nuc.toml` names the second workflow, the release workflow,
   `release-test.yml`, and the benchmark workflow. The rule `github/check-lists` then lets their
   jobs run their scripts themselves. It holds each such script to a table `[[check]]` of
   `nuc.toml` or an entry of the list `nuc` carries, and fails a script that neither names.
10. **The required checks.** The ruleset on `main` requires `checks` and every check run of the
    second workflow. `CONTRIBUTING.md` names `checks` between its `required-checks` markers, and
    the others in the text after them.
11. **The stamp.** Outside CI, the harness remembers the inputs of its last full comparison that
    passed.
    - The inputs are each file the comparison reads from this repository, by its content, tracked
      or untracked and not ignored. They are the files the change of documentation alone leaves
      out of account, read the other way round. The versions of bash and git count among them.
    - After a run without options that compares the whole corpus and passes, the harness writes
      the stamp, a hash of the inputs, under `.scratch/`. A run with `PARITY_ALWAYS` set writes it
      too.
    - A run without options outside CI whose inputs hash to the stamp leaves the comparison out. It
      says so and passes.
    - A run that fails removes the stamp. A run of a shard, of the hooks' scenarios, or with
      another option writes none and reads none.
    - `PARITY_ALWAYS` set to any value runs the comparison whatever the stamp says.
    - CI reads no stamp. The shards compare every push, as clause 6 says.
12. **Sensors, by kind.**
    - *Behaviour:* the tests, tied to the decisions and criteria by `Verifies:` markers.
    - *Maintainability:* clippy's `too_many_lines` and `cognitive_complexity` raised to errors,
      and rustc's `dead_code` through `-D warnings`. `scripts/sensor-tests-kept.sh` knows
      `#[ignore]`. Duplication: none yet.
    - *Architecture fitness:* `cargo deny`'s `bans`, and the structural test of the shape of the
      code, which [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) names.
13. **Benchmark.** The measure of Q-5 runs in a workflow of its own on a schedule, not in
    `checks.yml`: `.github/workflows/benchmark.yml`, which measures
    `nuc hook reference-transaction`.

**Out of scope:**

- which platforms Q-4 names, a decision of the specification;
- a platform beyond the runner images GitHub hosts;
- the number of shards and how the comparisons are dealt to them;
- what the release workflow publishes, and how, beyond the step of clause 7;
- the workflows that publish or measure, which are no gates, beyond clauses 7, 9, and 13;
- mutation testing, which DEV-review-reads-mutants-outside-gate decides;
- a duplication tool;
- the test layout and harness, a decision of its own.

## Latitude

None.

## Alternatives considered

- **Clause 9 with no hold on the scripts** — what OPS-toolchain-checks-declared-for-gate decided,
  before a release of `nuc` could hold them. The review read which scripts such a workflow runs,
  and a script no table runs could reach CI alone, where the local gate never runs it.
- **macOS required on every pull request** — what the old ADRs decided. A merge waits on GitHub's
  macOS runners, which are short. A cancel holds it until a maintainer starts the job again.
- **macOS in a workflow of its own, on the paths of a release, weekly, and by hand** — the first
  draft of this ADR. It adds a workflow and an entry of `not_gates`. It does not stop a release
  whose macOS is red, since the tag does not wait for it.
- **macOS in the release workflow alone** — the hard stop, and nothing more. A red macOS then shows
  only after the tag is pushed, and the tag has to be withdrawn.
- **macOS weekly on a schedule** — it catches what moves without a commit, such as the runner
  image. But a red result there stops nothing, and the release's build catches the same.
- **Everything in the one job** — it follows the template without a narrowing. A push would wait
  about 90 minutes for the comparison, and Q-4 would hold on one platform.
- **The one job as a matrix over platforms and shards** — the template allows a matrix. But each
  entry would run every check again, and the project's scripts do not run on macOS or Windows.
- **A job of `checks.yml` per script** — what the record decided first. The rule
  `github/check-lists` of template release v0.13.3 fails on a gate job that runs a script itself.
- **The old jobs kept, the rule `github/check-lists` left out** — no change of CI. But every later
  take-up would merge the workflow and the runner by hand again.
- **The comparison nightly, not required** — the shortest wait. But a difference would reach `main`
  first, which Q-2 and TEST-parity-runs-as-declared-check rule out.
- **The hooks leave the comparison to CI** — every push would save the comparison. But it needs a
  new feature of `nuc gate`, works only from a later release of `nuc` on
  (SEC-gates-run-a-released-nuc), and moves a difference from the push to CI.
- **A stamp in the git directory** — out of every checkout's tree. But `.scratch/` already holds
  the harness's cache, and a stamp beside it is cleared with it.
- **A stamp of the commit, not of the inputs** — simpler. But it misses an untracked file and an
  uncommitted edit, which the comparison reads.
- **The platform jobs not required, recorded** — a workflow of their own that does not gate the
  merge. A red platform slips through whenever nobody waits for it, and Q-4 holds only by habit.
  For Linux arm64 and Windows this still holds. For macOS, clause 7 makes the release wait instead.
- **The platform jobs not required, reported** — the review binding sensor or the pull request
  template lists each platform's result for the human who merges. It reminds rather than decides,
  and a reminder is read or skipped like the result it repeats.
- **`check-deps.sh` in CI only, and weekly** — keeps the network out of the pre-push hook. But a job
  outside the gate breaks the lists NUC-checks-are-bash §5 holds together, and a push would reach
  CI unaudited.
- **Skip the audit when the network is down** — a pass on a database never fetched is the silent
  pass Q-1 forbids.
- **Mutation testing as a check of the gate** — a run of the tests per mutant would hold up every
  push. [DEV-review-reads-mutants-outside-gate](DEV-review-reads-mutants-outside-gate.md) has the
  review read it instead.
- **Mutation testing on a schedule** — it runs whatever changed, and its report reaches a session
  long after the change. The review of a change reads its own mutants instead.
- **A duplication tool (jscpd)** — none yet. The design revision adds it if duplication shows up.
- **The Q-5 benchmark in `checks.yml`** — the runners' timing noise would gate every push on a
  number that moves without a change.
- **Every cargo call behind the two scripts** — what the record decided first. The step of a
  declared check runs its own vector, so the example `cargo fmt --all --check` was ruled out.
- **Another example** — a declared check whose program is not `cargo`, such as `git diff --check`.
  It avoids the exception, but drops the example the maintainer chose with the feature spec. On a
  clean checkout in CI, `git diff --check` decides nothing.
- **No declaration** — the tables stay tested on fixtures alone. The repository would not run the
  feature it ships, and `checks/declared` would hold nothing here.
- **A step of its own for each declared check** — what the record before this one had. A step
  `nuc gate --ci` runs every declared check, so a second step runs it twice.
- **The `# Not a gate:` lines kept as comments of `nuc.toml`** — they would read as before. But no
  rule reads a comment, and `not_gates` is the key the rule reads.

## Sources / Prior art

- The annotations of the cancelled job `portability (macos-latest)` of CI run 51759762568, read on
  2026-12-25: "The job was not acquired by Runner of type hosted even after multiple attempts", and
  "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue
  times."
- The runs of `parity-and-platforms.yml` that GitHub listed on 2026-12-25, from 2026-12-24 on.
- Template release v0.13.3: the rule `github/check-lists` of `scripts/host/github/check-github.sh`,
  and its table.
- The release notes of template release v0.15.0, on the runner that is gone, the tables
  `[[check]]`, and `nuc gate --ci` in the job `checks`.
- CI run 50526055989 of this repository: the times of the six shards.
- The catalogue entry [*Toolchain*](../../.agents/skills/propose-adr/concepts/toolchain.md) and the
  Rust row of its table.
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and
  [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit), both reading the
  [RustSec advisory database](https://rustsec.org/).
- [The rustup book, *Overrides*](https://rust-lang.github.io/rustup/overrides.html): the
  `rust-toolchain.toml` file.
- `cargo fmt --help` of the toolchain 1.99.1: `--all` formats all packages and their local
  path-based dependencies, and `--check` runs rustfmt in check mode. Read on 2026-12-15.
- [API-not-gates-scripts-held](API-not-gates-scripts-held.md): the hold of clause 9, from `nuc`
  0.14.0 on.
- [SEC-gate-judges-in-ci](SEC-gate-judges-in-ci.md) and
  [API-command-line-and-exits](API-command-line-and-exits.md): the declared checks and their fourth
  list.

## Consequences

- Positive: no merge waits for a macOS runner. A release still waits for macOS, and a red macOS
  publishes no binary (Q-4).
- Positive: one script per concern, run alike by the pre-push hook and CI. The toolchain is the
  same on every machine. The audit cannot pass unseen (Q-1, Q-3).
- Positive: a new check is one table `[[check]]` or one file in the adapter, and CI runs it. The
  next take-up of a release changes `checks.yml` in its setup steps alone.
- Positive: a push after a full run that passed skips the second comparison of the same tree,
  about 16 minutes of each such push (clause 11).
- Negative / trade-offs: a change that breaks only macOS merges unseen. It shows on the next pull
  request that moves the version or the dependencies, and stops that release until it is fixed.
- Negative / trade-offs: a pull request that changes `Cargo.toml` or `Cargo.lock` waits on a macOS
  runner for `release-test.yml`. That run is not required, so a cancel there holds no merge.
- Negative / trade-offs: a push without the network fails until it has one, or is pushed with
  `--no-verify`, visibly. `cargo deny` and `cargo audit` overlap on advisories, which Q-3 accepts.
  An outage of the Linux arm64 or Windows runner image blocks every merge until it recovers, or
  until a maintainer bypasses the ruleset.
- Negative / trade-offs: the stamp trusts the machine it lies on. A stamp copied from elsewhere, or
  an input the harness does not count, lets a failing comparison be skipped. CI still compares
  every push.
- Negative / trade-offs: a push of a change the full run never saw, such as an ADR written after
  it, still runs the whole comparison.
- Positive: a workflow that `not_gates` names runs only scripts the local gate runs too, so CI and
  the pre-push hook do not disagree on one (Q-1). Its commands that are no script stay the
  review's.
- Negative / trade-offs: the checks of the gate share one runner, so the job takes longer than each
  old job did. The key `not_gates` names a workflow whose jobs do gate. Nothing compares the
  required checks of the second workflow with its jobs. An entry of a matrix that changes needs the
  list and the ruleset changed with it.
- Declared checks: this repository runs the declared checks it ships, through `nuc gate` locally
  and `nuc gate --ci` in CI. The format of the code is checked twice in the job `checks`, by
  `cargo fmt --check` in `scripts/check-build.sh` and by the declared `cargo fmt --all --check`.
  Both read one toolchain, so they agree.
- Follow-ups: a duplication tool, when a design revision calls for it; whether a runner
  image that moves under its label, as `macos-latest` does, is to be pinned to a version.

## Enforcement

- The rule `github/check-lists` of `nuc check` holds clauses 4 and 9, and the part of clause 10
  between the markers. Its test of the scripts of a workflow under `not_gates` holds the last
  sentence of clause 9.
- The rule `checks/declared` of `nuc` holds that each declared check has its step.
- `scripts/test-check-parity.sh` holds clauses 8 and 11 and cites this ADR.
- The golden path's tests in `tests/check.rs` cite this ADR with a `Verifies:` marker.
- `tests/declared_steps.rs` reads this repository's `nuc.toml` and `checks.yml`, and cites this
  ADR. It fails where a declared check whose program is `cargo` names a toolchain. It also fails
  where no step of the job `checks` runs `nuc gate --ci`.
- The rule `checks/declared` of `nuc` holds each table `[[check]]` of both scripts to the step
  `nuc gate --ci`.
- A test of the workflows holds clause 7, and cites this ADR. It fails where the matrix of
  `portability` names a macOS runner. It also fails where the build job of the release workflow or
  of `release-test.yml` lacks a step on macOS that runs `scripts/check-build.sh` before the build.

For clause 11, `scripts/test-check-parity.sh` checks each of the following:

- a full run that passes writes the stamp, and a second run on the same inputs leaves the
  comparison out;
- an edit of a tracked input, a new untracked input, and another version of bash each run it;
- an edit of documentation the comparison does not read leaves it out;
- a run that fails removes the stamp;
- a shard and a run in CI read no stamp, and `PARITY_ALWAYS` compares whatever it says.

**Not mechanically decidable:** the review holds that the second workflow has no third job. It also
holds that the list after the markers matches its matrices. It holds that the values of the matrix
`os` of `portability` match the platforms Q-4 names. Clauses 6 and 7 except Linux x64 and macOS. A
maintainer holds the ruleset against `CONTRIBUTING.md`, since no test of this repository reaches it.
