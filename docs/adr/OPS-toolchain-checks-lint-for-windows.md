# OPS-toolchain-checks-lint-for-windows: Rust stable pinned with the target `x86_64-pc-windows-gnu`, its format, lint, lint for Windows, build, and tests as five checks `nuc.toml` declares and `scripts/check-deps.sh` as a sixth, in `nuc gate --ci` of the one job of `checks.yml`, the same commands but the lint for Windows as steps on Linux arm64 and Windows in required jobs of a second workflow and on macOS in the build of a release, the scripts of the workflows that are no gate held to a declared check, and no parity harness

- **Status:** 🟡 proposed
- **Date:** 2027-01-02
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `scripts/check-deps.sh` and its table `[[check]]` in `nuc.toml`, the five tables `[[check]]` of the format, the lint, the lint for Windows, the build, and the tests in `nuc.toml`, `.github/workflows/checks.yml`, `.github/workflows/parity-and-platforms.yml`, the macOS steps of the build job of the release workflow and of `.github/workflows/release-test.yml`, `tests/macos_at_release.rs`, `tests/declared_steps.rs`, the `not_gates` of `nuc.toml`, any parity check `nuc.toml` declares and its self-test, any stamp of a comparison under `.scratch/`, the checks `nuc.toml` declares whose program is `cargo` and the step of `.github/workflows/checks.yml` that runs them, the benchmark workflow, the Build, Test & Run section of `README.md`, the required checks of `CONTRIBUTING.md`, and the ruleset on `main`
- **Supersedes:** [OPS-toolchain-checks-held-as-tables](OPS-toolchain-checks-held-as-tables.md)
- **Narrows:** [NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md), [NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md)
- **Role:** toolchain

## Context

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

A design revision has since called for mutation testing, which an ADR of its own decides. None has
called for a duplication tool.

`cargo deny check` and `cargo audit` both fetch the RustSec advisory database, so the script that
runs them needs the network. The pre-push hook runs every check of the gate, so it needs the
network too.

**The one job.** The template runs a project's checks in one job of CI, which runs
`nuc gate --ci` ([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md)). The required checks name
that job alone ([NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md)). `nuc gate` runs the list
`nuc` carries and the tables `[[check]]` of `nuc.toml`. A step `nuc gate --ci` runs every declared
check, so a declared check needs no step of its own
([SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md)). The rule
`checks/declared` holds each declared check to a step of `checks.yml`. The key `not_gates` of
`nuc.toml` names the workflows that are no gate
([API-toml-minimum-rules-workflows](API-toml-minimum-rules-workflows.md)).
`github/check-lists` holds each script that a workflow under `not_gates` runs. A table
`[[check]]` of `nuc.toml` or an entry of the list `nuc` carries holds it, or the rule fails
([API-check-lists-hold-every-gate](API-check-lists-hold-every-gate.md)).

`nuc.toml` declares the check `cargo fmt --all --check`, which `nuc gate` runs after the list `nuc`
carries ([API-command-line-explains-clauses](API-command-line-explains-clauses.md)). `rustfmt` of
another version formats the same code otherwise, at times. The rustup proxy `cargo` reads
`rust-toolchain.toml` from the directory it runs in and its parents. So a check run from the root
of the checkout uses the pinned toolchain.

**The platforms.** Q-4 asks for the full test suite on Linux arm64, macOS, and Windows too. The
project's scripts need bash 4.4 or later; macOS ships bash 3.2. A matrix of the one job would fail
there. Linux arm64 and Windows stay required: a check that no merge waits for lets a red platform
through (Q-1, Q-4).

**What macOS costs.** GitHub's hosted macOS runners are short. On 2026-12-25 a required job
`portability (macos-latest)` was cancelled twice on one pull request, each time with "The job was
not acquired by Runner of type hosted even after multiple attempts". Each such cancel held the merge
until a maintainer started the job again. A release of `nuc` ships the binary
`nuc-aarch64-apple-darwin`, and a derived project runs it on macOS (Q-4). The maintainer reasoned on
2026-12-25 that macOS matters when a release or a Feature is published. So the test suite on macOS
has to pass before a binary is built, not before every merge. The release workflow builds each
binary in one job per target, macOS among them. `.github/workflows/release-test.yml` builds the
same targets the same way, on every pull request that changes `Cargo.toml` or `Cargo.lock`. A
release of `nuc` moves the version in both
([OPS-nuc-minor-names-its-floor](OPS-nuc-minor-names-its-floor.md)), so its pull request runs it.
Q-4 does not say on which event the suite runs. The test suite in the release's build keeps macOS
in CI.

**No parity harness.** Template release v0.16.0 ships no bash, and `nuc` refuses every tree below
it ([API-floor-at-v0-16-0](API-floor-at-v0-16-0.md)). The copies of the last runner's tables are the
record of the bash ([TEST-copied-tables-record-the-bash](TEST-copied-tables-record-the-bash.md)).
So no job, check, or stamp compares with a runner. The file of the second workflow keeps its name,
`parity-and-platforms.yml`. The paths and the required checks that name it stay as they are, and a
rename is a change of its own.

**The tables.** An earlier ADR ran the format, the lint, the build, and the tests behind
`scripts/check-build.sh`. The script ran a fixed list of four cargo commands, and the job `checks`
checked the format twice. On 2027-01-01 the maintainer chose to delete it (#331):

- `nuc.toml` declares the four commands as tables.
- The portability job and the two macOS steps run the same commands as steps.
- A test holds each step to the tables.

OPS-toolchain-checks-held-as-tables decided that from 2027-01-01 on.

**What only Windows saw.** The gate ran clippy for the host's target alone, on Linux. A helper or a
constant that only the Unix tests use is dead code on Windows. `-D warnings` turns it into an error
there, and only the job `portability` on `windows-latest` saw it, after the push. This happened
three times:

- 9d719251, on 2026-11-21, the helpers of the Unix-only push tests;
- eec7c53f, on 2026-12-26, the Unix-only helpers of the tests;
- 97e7f620, on 2026-12-31, a constant of the Unix tests alone, after the review of its ticket.

Each cost a push and a run of CI, and the last one a commit that no review read. Clippy for the
target `x86_64-pc-windows-gnu` finds each of them on Linux. It only checks and never links, so no
MinGW linker is needed. On 2027-01-02 it took 6 s from a cold cache and under 1 s after that.

rustup 1.29 installs the targets that `rust-toolchain.toml` lists under `targets`. It does so when
it installs the toolchain, and when it runs a toolchain that lacks one. So the Dev Container and
every runner of CI get the target from that file, with no setup step of their own.

On 2027-01-02 the maintainer chose a fifth table, the lint for that target, after the lint of the
host. This ADR restates OPS-toolchain-checks-held-as-tables and changes its clauses 1, 2, 4, 5, 6,
7, and 12, and its *Enforcement* (DEV-own-clauses-change-by-supersession).

## Decision

We will run the checks as the clauses below say: the lint for Windows in the gate, macOS in the
release's build, no parity harness.

1. **The toolchain.** One fixed stable version in `rust-toolchain.toml`, with the components
   `rustfmt` and `clippy` and the one target `x86_64-pc-windows-gnu` under `targets`. A pull
   request moves it.
2. **Format, lint, lint for Windows, build, and tests.** `nuc.toml` declares five tables
   `[[check]]`, next to each other and in this order:
   - the format, `cargo fmt --all --check`;
   - the lint, `cargo clippy --all-targets --locked -- -D warnings`;
   - the lint for Windows,
     `cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings`;
   - the build, `cargo build --locked`;
   - the tests, `cargo test --locked`.

   The README names these as its Build, Test, and Lint commands. The lint for Windows names the
   target of clause 1.
3. **`scripts/check-deps.sh`** runs `cargo deny check` against `deny.toml` and `cargo audit`. An
   ignored advisory carries its reason in the file that ignores it. Without the network the script
   fails. It never passes on a database it failed to fetch (Q-1).
4. **The one job.** `scripts/check-deps.sh` is a table `[[check]]` of `nuc.toml`, whose `run` is
   `bash` and the script. The five tables of clause 2 run `cargo` itself. `checks` runs
   `nuc gate --verbose --ci` with the range of the pull request. It first sets up the tools the
   checks need, `nuc` among them. `nuc gate --ci` runs every check `nuc.toml` declares.
5. **Declared checks.** A check `nuc.toml` declares may run `cargo` itself.
   - It runs in the job `checks`, through the step `nuc gate --ci`.
   - It runs from the root of the checkout, as `nuc gate` runs every declared check.
   - The vector names no toolchain, such as an argument `+<toolchain>`. `cargo` then runs the
     toolchain that `rust-toolchain.toml` pins, as the steps of clauses 6 and 7 do.
   - The five tables of clause 2 are the only tables of `nuc.toml` whose program is `cargo`.
6. **The second workflow.** `.github/workflows/parity-and-platforms.yml` holds one job, and no
   other. It has `fail-fast` off, so that one red entry does not hide another.
   - No job runs a parity harness. The job `parity` is gone.
   - `portability` runs each command of the tables of clause 2 but the lint for Windows. Each
     command is the `run` of a step of its own, in the order of the tables. Its matrix `os` holds
     `ubuntu-24.04-arm` and `windows-latest`. Linux x64 has no entry, since `checks` runs there.
     macOS has none, by clause 7.
7. **macOS.** On its macOS runner, the build job of the release workflow runs each command of the
   tables of clause 2 but the lint for Windows. Each command is the `run` of a step of its own, in
   the order of the tables. The job runs them before it builds the binary. The build job of
   `release-test.yml` runs the same steps.
   - A red step there stops the job. The release then publishes nothing.
   - `release-test.yml` runs on the pull request that moves the version, so the maintainer sees
     macOS before the tag.
   - Neither is a required check, since a required check that does not run blocks the merge.
8. **No parity check.** `nuc.toml` declares no check that runs a parity harness, and no self-test
   of one. The gate runs none, in the hooks or in CI.
9. **The exemption.** `not_gates` of `nuc.toml` names the second workflow, the release workflow,
   `release-test.yml`, and the benchmark workflow. The rule `github/check-lists` then lets their
   jobs run their scripts themselves. It holds each such script to a table `[[check]]` of
   `nuc.toml` or an entry of the list `nuc` carries, and fails a script that neither names.
10. **The required checks.** The ruleset on `main` requires `checks` and every check run of the
    second workflow, each entry of `portability`. It requires no check `parity`.
    `CONTRIBUTING.md` names `checks` between its `required-checks` markers, and the others in the
    text after them.
11. **No stamp.** No check writes or reads a stamp of a comparison under `.scratch/`. A stamp left
    there from an earlier run is read by nothing.
12. **Sensors, by kind.**
    - *Behaviour:* the tests, tied to the decisions and criteria by `Verifies:` markers.
    - *Maintainability:* clippy's `too_many_lines` and `cognitive_complexity` raised to errors,
      and rustc's `dead_code` through `-D warnings`, for the host and for Windows. The sensor
      `tests-kept` of `nuc sense` knows `#[ignore]`. Duplication: none yet.
    - *Architecture fitness:* `cargo deny`'s `bans`, and the structural test of the shape of the
      code, which [ARCH-rules-ported-or-declared](ARCH-rules-ported-or-declared.md) names.
13. **Benchmark.** The measure of Q-5 runs in a workflow of its own on a schedule, not in
    `checks.yml`: `.github/workflows/benchmark.yml`, which measures
    `nuc hook reference-transaction`.

**Out of scope:**

- which platforms Q-4 names, a decision of the specification;
- a platform beyond the runner images GitHub hosts;
- the copies of the bash's tables, which TEST-copied-tables-record-the-bash decides;
- what the release workflow publishes, and how, beyond the step of clause 7;
- the workflows that publish or measure, which are no gates, beyond clauses 7, 9, and 13;
- mutation testing, a decision of its own;
- a duplication tool;
- the test layout and harness, a decision of its own.

## Latitude

None.

## Alternatives considered

- **The lint for Windows in CI alone** — what OPS-toolchain-checks-held-as-tables decided, the
  job `portability` on `windows-latest`. It needs no target in the Dev Container. But a helper only
  Unix code uses then shows after the push, as it did three times, each a push and a run of CI.
- **The lint for Windows in a hook of its own** — a pre-push step beside the gate. It would run
  locally, but CI would not run it in the job `checks`. The hooks and CI would then disagree on
  what passes (Q-1), and a table `[[check]]` is how this project adds a check.
- **The lint for Windows as a step of `portability` and of the macOS builds too** — every command
  of the tables in every place. On Windows it repeats the host lint there, and on Linux arm64 and
  macOS it reads the same code the job `checks` has read.
- **The target `x86_64-pc-windows-msvc`** — the target of the runner `windows-latest`. Clippy
  checks it on Linux as well. The code names no `target_env`, so both targets read the same code;
  the maintainer chose the GNU target, which the ticket measured.
- **The target added by a setup step, such as `rustup target add`** — a step in each job and a
  command of the Dev Container. `targets` of `rust-toolchain.toml` does it in one place, wherever
  rustup installs or runs the toolchain.
- **Keep the build script as the one list of four places** — what an earlier ADR decided. One list
  served the gate, the portability job, and the two macOS steps. But the gate ran the format twice,
  and a script of four fixed commands is bash that tables say as well (#331).
- **The four commands in one step of each job** — one step instead of four. A red step would then
  name no command, and the test would read the commands out of one line.
- **The parity shards as a required job, and the parity line of the runner left out in CI** —
  what an earlier ADR decided on 2026-12-23. The
  comparison ran in six shards of 9 to 19 minutes each (CI run 50526055989), since one runner would
  have needed about 90 minutes a push. It did not stand: the harness is retired, and the floor of
  `nuc` refuses the tree it compared.
- **Outside CI, a stamp of the last full comparison that passed** — what
  an earlier ADR added. A run of the gate took 966
  seconds, of which the comparison took 965, and the pre-push hook compared a tree the hand-off had
  just compared. It did not stand once no comparison runs; clause 11 keeps the stamp out.
- **Every check behind `scripts/check-all.sh`, cargo in its own step of `checks`** — what
  an earlier ADR decided. Template release v0.15.0 drops the
  runner, so clauses 4, 5, and 9 name the tables `[[check]]`, `nuc gate --ci`, and `not_gates`.
- **macOS required on every pull request** — what two earlier
  ADRs decided. A merge waits on GitHub's macOS runners, which are
  short. A cancel holds it until a maintainer starts the job again.
- **macOS in the build of a release, through the runner's lines** — what
  an earlier ADR decided. Clause 7 carries it; the names
  of the runner it read did not stand.
- **Clause 9 with no hold on the scripts** — what an earlier ADR decided, before a release of `nuc`
  could hold them. The review read which scripts such a workflow runs. A script no table runs could
  reach CI alone, where the local gate never runs it.
- **Keep the job `parity`** — what an earlier ADR decided. The comparison with the last runner
  stays required. But the floor of `nuc` refuses that tree, and no later release ships bash to
  compare with.
- **Rename the second workflow to `platforms.yml`** — the name would say what the file holds. But
  SEC-gates-run-a-released-nuc and this ADR name the file, and the required checks name its jobs by
  the workflow. A rename moves them all for a name alone, so it waits for a change of its own.
- **macOS in a workflow of its own, on the paths of a release, weekly, and by hand** — it adds a
  workflow and an entry of `not_gates`. It does not stop a release whose macOS is red, since the
  tag does not wait for it.
- **macOS in the release workflow alone** — the hard stop, and nothing more. A red macOS then shows
  only after the tag is pushed, and the tag has to be withdrawn.
- **macOS weekly on a schedule** — it catches what moves without a commit, such as the runner
  image. But a red result there stops nothing, and the release's build catches the same.
- **Everything in the one job** — it follows the template without a narrowing. Q-4 would hold on
  one platform.
- **The one job as a matrix over platforms** — the template allows a matrix. But each entry would
  run every check again, and the project's scripts do not run on macOS or Windows.
- **A job of `checks.yml` per script** — what the record decided first. The rule
  `github/check-lists` fails on a gate job that runs a script itself.
- **The platform jobs not required, recorded** — a workflow of their own that does not gate the
  merge. A red platform slips through whenever nobody waits for it, and Q-4 holds only by habit.
  For Linux arm64 and Windows this still holds. For macOS, clause 7 makes the release wait instead.
- **The platform jobs not required, reported** — the review binding sensor or the pull request
  template lists each platform's result for the human who merges. It reminds rather than decides,
  and a reminder is read or skipped like the result it repeats.
- **`check-deps.sh` in CI only, and weekly** — keeps the network out of the pre-push hook. But a job
  outside the gate breaks the lists NUC-checks-run-by-nuc §3 holds together, and a push would reach
  CI unaudited.
- **Skip the audit when the network is down** — a pass on a database never fetched is the silent
  pass Q-1 forbids.
- **Mutation testing as a check of the gate** — a run of the tests per mutant would hold up every
  push. The review reads the surviving mutants instead.
- **Mutation testing on a schedule** — it runs whatever changed, and its report reaches a session
  long after the change. The review of a change reads its own mutants instead.
- **A duplication tool (jscpd)** — none yet. The design revision adds it if duplication shows up.
- **The Q-5 benchmark in `checks.yml`** — the runners' timing noise would gate every push on a
  number that moves without a change.
- **Every cargo call behind the two scripts** — what the record decided first. A declared check
  runs its own vector, so the example `cargo fmt --all --check` was ruled out.
- **Another example** — a declared check whose program is not `cargo`, such as `git diff --check`.
  It avoids the exception, but drops the example the maintainer chose with the feature spec. On a
  clean checkout in CI, `git diff --check` decides nothing.
- **No declaration** — the tables stay tested on fixtures alone. The repository would not run the
  feature it ships, and `checks/declared` would hold nothing here.
- **A step of its own for each declared check** — a step `nuc gate --ci` runs every declared check,
  so a second step runs it twice.
- **Comment lines that name the workflows that are no gate** — they would read as the runner's
  `# Not a gate:` lines did. But no rule reads a comment, and `not_gates` is the key the rule reads.

## Sources / Prior art

- The annotations of the cancelled job `portability (macos-latest)` of CI run 51759762568, read on
  2026-12-25: "The job was not acquired by Runner of type hosted even after multiple attempts", and
  "Due to capacity constraints, jobs targeting macOS arm64 runners may experience longer queue
  times."
- The runs of `parity-and-platforms.yml` that GitHub listed on 2026-12-25, from 2026-12-24 on: the
  job on macOS passed 8 times and failed none.
- Template release v0.13.3: the rule `github/check-lists` and its table.
- CI run 50526055989 of this repository: the times of the six shards.
- #331, on the bash this repository keeps, and `docs/plan/nuc-0-16-15/spec.md`.
- The catalogue entry [*Toolchain*](../../.agents/skills/propose-adr/concepts/toolchain.md) and the
  Rust row of its table.
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and
  [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit), both reading the
  [RustSec advisory database](https://rustsec.org/).
- [The rustup book, *Overrides*](https://rust-lang.github.io/rustup/overrides.html): the
  `rust-toolchain.toml` file and its key `targets`.
- rustup 1.29.3, tried on 2027-01-02 with a `RUSTUP_HOME` of its own: it installed the toolchain
  1.99.1 from a file without `targets`. Once the file listed `x86_64-pc-windows-gnu`, the next
  call of `rustc` downloaded the `rust-std` of that target.
- The commits 9d719251, eec7c53f, and 97e7f620, each a fix after the job `portability` on
  `windows-latest` failed on dead code.
- `cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings` on the tree
  of 2027-01-02: 6 s from a cold cache, and the error `function ... is never used` for a test
  helper only a test under `#[cfg(unix)]` calls.
- `cargo fmt --help` of the toolchain 1.99.1: `--all` formats all packages and their local
  path-based dependencies, and `--check` runs rustfmt in check mode. Read on 2026-12-15.
- [API-check-lists-hold-every-gate](API-check-lists-hold-every-gate.md): the hold of clause 9.
- [SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md) and
  [API-command-line-explains-clauses](API-command-line-explains-clauses.md): the declared checks.

## Consequences

- Positive: no merge waits for a macOS runner. A release still waits for macOS, and a red macOS
  publishes no binary (Q-4).
- Positive: one table or one script per concern, run alike by the pre-push hook and CI. The
  toolchain is the same on every machine. The audit cannot pass unseen (Q-1, Q-3).
- Positive: a new check is one table `[[check]]` or one file in the adapter, and CI runs it. The
  next take-up of a release changes `checks.yml` in its setup steps alone.
- Positive: no push waits for the parity comparison, in CI or in the hooks, and no stamp is kept
  to skip it.
- Negative / trade-offs: a change that breaks only macOS merges unseen. It shows on the next pull
  request that moves the version or the dependencies, and stops that release until it is fixed.
- Negative / trade-offs: a pull request that changes `Cargo.toml` or `Cargo.lock` waits on a macOS
  runner for `release-test.yml`. That run is not required, so a cancel there holds no merge.
- Negative / trade-offs: a push without the network fails until it has one, or is pushed with
  `--no-verify`, visibly. `cargo deny` and `cargo audit` overlap on advisories, which Q-3 accepts.
  An outage of the Linux arm64 or Windows runner image blocks every merge until it recovers, or
  until a maintainer bypasses the ruleset.
- Positive: a workflow that `not_gates` names runs only scripts the local gate runs too, so CI and
  the pre-push hook do not disagree on one (Q-1). Its commands that are no script stay the
  review's.
- Negative / trade-offs: the name of the second workflow names a job it no longer has, until a
  change of its own renames it.
- Negative / trade-offs: the checks of the gate share one runner, so the job takes longer than each
  old job did. The key `not_gates` names a workflow whose jobs do gate. Nothing compares the
  required checks of the second workflow with its jobs. An entry of a matrix that changes needs the
  list and the ruleset changed with it.
- Declared checks: this repository runs the declared checks it ships, through `nuc gate` locally
  and `nuc gate --ci` in CI. The format of the code is checked once in the job `checks`, by the
  declared `cargo fmt --all --check`.
- Negative / trade-offs: the four commands stand in four places, the tables and the steps of three
  jobs. A change of one command changes all four, and the test of clauses 6 and 7 fails until it
  does.
- Positive: a helper or a constant that only Unix code uses fails the local gate, before the
  push. The review reads the fix, and no run of CI is spent on it (Q-1, Q-4).
- Negative / trade-offs: the gate runs one check more, about 1 s with a warm cache and 6 s from a
  cold one. Every runner that installs the toolchain downloads the `rust-std` of the target too,
  the ones that never run the lint among them.
- Negative / trade-offs: the lint for Windows reads the code for the GNU target. What differs on
  `x86_64-pc-windows-msvc` alone, such as code under a `cfg` of `target_env`, the job `portability`
  still sees first. What only runs on Windows, such as a path with a backslash, the tests there see
  as before.
- Follow-ups: a duplication tool, when a design revision calls for it; whether a runner
  image that moves under its label, as `macos-latest` does, is to be pinned to a version.

## Enforcement

- The rule `github/check-lists` of `nuc check` holds clauses 4 and 9, and the part of clause 10
  between the markers. Its test of the scripts of a workflow under `not_gates` holds the last
  sentence of clause 9.
- The rule `checks/declared` of `nuc` holds that each declared check has its step.
- The golden path's tests in `tests/check.rs` cite this ADR with a `Verifies:` marker.
- `tests/declared_steps.rs` reads this repository's `nuc.toml` and `checks.yml`, and cites this
  ADR. It fails where a declared check whose program is `cargo` names a toolchain. It also fails
  where no step of the job `checks` runs `nuc gate --ci`.
- `tests/declared_steps.rs` holds clauses 1, 2, and the last item of clause 5. It fails where the
  tables whose program is `cargo` are not the five commands of clause 2, next to each other and in
  their order. It also fails where `targets` of `rust-toolchain.toml` is not the one target of the
  lint for Windows.
- The rule `checks/declared` of `nuc` holds the table of `scripts/check-deps.sh` and the five
  tables of clause 2 to the step `nuc gate --ci`.
- `tests/macos_at_release.rs` holds clauses 6 and 7, and cites this ADR. It reads the commands of
  the tables of `nuc.toml` whose program is `cargo` and that name no `--target`, in their order.
  - It fails where the matrix of `portability` names a macOS runner.
  - It fails where the job `portability` lacks a step for a command of the tables, or runs the
    steps in another order.
  - It fails where the build job of the release workflow or of `release-test.yml` lacks such a step
    on macOS. It also fails where those steps run in another order, or one runs after the build.

**Not mechanically decidable:** the review holds that the second workflow has no second job. It
holds that no file writes or reads a stamp, clause 11, and that no table `[[check]]` runs a parity
harness, clause 8. It also holds that the list after the markers matches its matrices. It holds
that the values of the matrix `os` of `portability` match the platforms Q-4 names. Clauses 6 and 7
except Linux x64 and macOS. A maintainer holds the ruleset against `CONTRIBUTING.md`, since no test
of this repository reaches it.
