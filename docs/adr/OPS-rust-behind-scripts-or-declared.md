# OPS-rust-behind-scripts-or-declared: Rust stable pinned in `rust-toolchain.toml`, cargo's build, test, fmt, and clippy behind `scripts/check-build.sh` on every platform of Q-4 as required checks, a check `nuc.toml` declares free to run cargo as a step of the `build` job, and the dependency audit behind `scripts/check-deps.sh`

- **Status:** ⚪ superseded by OPS-rust-through-the-runner
- **Date:** 2026-12-19
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `scripts/check-build.sh`, `scripts/check-deps.sh`, their jobs in `.github/workflows/checks.yml`, the `portability` job among them, the checks `nuc.toml` declares whose program is `cargo` and their steps in the `build` job, the required checks of `CONTRIBUTING.md`, the ruleset on `main`, the benchmark workflow, and the Build, Test & Run section of `README.md`
- **Supersedes:** [OPS-rust-stable-behind-scripts](OPS-rust-stable-behind-scripts.md)
- **Role:** toolchain

## Context

The specification fixes the language: Rust stable with the toolchain pinned (*Constraints*).
The supply chain asks for dependencies audited by `cargo deny` and `cargo audit` on every pull
request, every ignored advisory with its reason (Q-3). The integrity of the gates asks that nothing
passes when it could not decide (Q-1). Hook latency is measured over 1,000 calls (Q-5). The
project is small: one maintainer, agents working the tickets
([DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md)).

The catalogue entry *Toolchain* offers three forms. *The linter's own rules first* fits a
one-person tool, and the design revision adds what the mistakes call for. *One tool per kind*
adds a tool for each column of its table. *Mutation testing on a schedule* fits a quality goal
that asks for tests that decide, as Q-1 does. The design revisions so far have called for neither
mutation testing nor a duplication tool.

`cargo deny check` and `cargo audit` both fetch the RustSec advisory database, so the script
that runs them needs the network. [NUC-checks-are-bash §5](NUC-checks-are-bash.md) has every check
in `scripts/check-all.sh`, `checks.yml`, and the required checks of `CONTRIBUTING.md` alike, so
the pre-push hook runs it too.

Q-4 asks that the full test suite pass in CI on Linux x64, Linux arm64, macOS, and Windows x64.
A platform job outside the required checks lets a red platform through whenever nobody waits for
it, although [`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done) forbids merging
red in CI. A job with a matrix reports one check run per entry, `<job> (<values>)`. The required
checks of `CONTRIBUTING.md` name it that way, which the rule `docs/check-lists` of
`scripts/check-docs.sh` holds. The runners are not the bottleneck: the three platform runs take
under a minute each, while the slowest of the four required `parity` shards takes about nine to
ten minutes. The repository is public, and GitHub's billing states that standard GitHub-hosted
runners are free there.

`nuc` 0.3.0 reads the checks `nuc.toml` declares
([API-command-line-declares-checks](API-command-line-declares-checks.md)). Each is an argument
vector, which `nuc gate` runs after the runner's list. The rule `checks/declared` holds each to a
step of `checks.yml` with the same words
([SEC-gate-runs-declared-commands §8](SEC-gate-runs-declared-commands.md)). That step runs the
vector itself, not a script. The feature spec of `nuc gate` chose one example declaration with the
maintainer: `label = "Rust formatting"`, `run = ["cargo", "fmt", "--all", "--check"]`. Its step
runs cargo outside `scripts/check-build.sh`, which
[OPS-rust-stable-behind-scripts](OPS-rust-stable-behind-scripts.md) decides against.

This ADR supersedes that one. It restates its decision unchanged and adds one exception, for the
step of such a declared check. The toolchain matters for a format check, since `rustfmt` of another
version may format the same code otherwise. The rustup proxy `cargo` reads `rust-toolchain.toml`
from the directory it runs in and its parents. The `build` job checks the repository out and runs
`scripts/check-build.sh` from its root. A step of that job, run from the root, uses the same pinned
toolchain.

## Decision

We will build, test, and lint with cargo on Rust stable pinned in `rust-toolchain.toml`, run
through `scripts/check-build.sh`, and audit the dependencies through `scripts/check-deps.sh`. Each
script is a job of `checks.yml` among the required checks and a `run` line of
`scripts/check-all.sh`. A check `nuc.toml` declares may run cargo as a step of its own in the
`build` job.

- **Platforms:** `scripts/check-build.sh` runs on Linux x64 as the `build` job. It runs on Linux
  arm64, macOS, and Windows as the `portability` job. That job's matrix `os` holds the runner labels
  `ubuntu-24.04-arm`, `macos-latest`, and `windows-latest`, with `fail-fast` off, so that one red
  platform does not hide another. `CONTRIBUTING.md` names `portability (ubuntu-24.04-arm)`,
  `portability (macos-latest)`, and `portability (windows-latest)` between its `required-checks`
  markers, and the ruleset on `main` requires them, which `scripts/sensor-repo-settings.sh`
  compares. `scripts/check-all.sh` runs `scripts/check-build.sh` on the machine it runs on; the
  job adds no line there.
- **Toolchain:** one fixed stable version in `rust-toolchain.toml`, with the components `rustfmt`
  and `clippy`; a pull request moves it.
- **`scripts/check-build.sh`** runs, in this order: `cargo fmt --check`;
  `cargo clippy --all-targets --locked -- -D warnings`; `cargo build --locked`;
  `cargo test --locked`. The README names these as its Build, Test, and Lint commands.
- **`scripts/check-deps.sh`** runs `cargo deny check` against `deny.toml` and `cargo audit`. An
  ignored advisory carries its reason in the file that ignores it. Without the network the script
  fails; it never passes on a database it failed to fetch (Q-1).
- **Sensors, by kind:**
  - *Behaviour:* the tests, tied to the decisions and criteria by `Verifies:` markers.
  - *Maintainability:* clippy's `too_many_lines` and `cognitive_complexity` raised to errors, and
    rustc's `dead_code` through `-D warnings`; `scripts/sensor-tests-kept.sh`, which knows
    `#[ignore]`; duplication: none yet.
  - *Architecture fitness:* `cargo deny`'s `bans`, and the structural test of the shape of the
    code, which [ARCH-rules-outcome-hooks-answer](ARCH-rules-outcome-hooks-answer.md) names.
- **Declared checks:** a check `nuc.toml` declares may run `cargo` as a step of its own in
  `checks.yml`, outside `scripts/check-build.sh`.
  - The step must stand in the job that runs `bash scripts/check-build.sh`, the `build` job.
  - The step must run from the root of the checkout, as `nuc gate` runs a declared check.
  - The vector must name no toolchain, such as an argument `+<toolchain>`. `cargo` then runs the
    toolchain that `rust-toolchain.toml` pins, as `scripts/check-build.sh` does.
  - Every other cargo build, test, format, and lint stays behind `scripts/check-build.sh`.
- **Benchmark:** the measure of Q-5 runs in a workflow of its own on a schedule, not in
  `checks.yml`: `.github/workflows/benchmark.yml`, which measures `nuc hook reference-transaction`.

**Out of scope:**

- which platforms Q-4 names, a decision of the specification;
- a platform beyond the runner images GitHub hosts;
- mutation testing, which a design revision adds when the mistakes call for it;
- a duplication tool;
- the test layout and harness, a decision of its own.

## Alternatives considered

- **`check-deps.sh` in CI only, and weekly** — keeps the network out of the pre-push hook. But a
  job outside `scripts/check-all.sh` breaks the three lists NUC-checks-are-bash §5 holds together,
  and a push would reach CI unaudited.
- **Skip the audit when the network is down** — a pass on a database never fetched is the silent
  pass Q-1 forbids.
- **Mutation testing with `cargo-mutants` on a schedule now** — chosen when there was no code to
  mutate. The design revision adds it once the mistakes call for it, and none has yet.
- **A duplication tool (jscpd)** — none yet; the design revision adds it if duplication shows up.
- **The Q-5 benchmark in `checks.yml`** — the runners' timing noise would gate every push on a
  number that moves without a change.
- **The platform jobs not required, recorded** — a workflow of their own that does not gate the
  merge. A red platform slips through whenever nobody waits for it; Q-4 would hold only by habit.
- **The platform jobs not required, reported** — the review binding sensor or the pull request
  template lists each platform's result for the human who merges. It reminds rather than
  decides, and a reminder is read or skipped like the result it repeats.
- **Required, the workflow kept apart** — a workflow of its own whose three check runs are
  required. The rule `docs/check-lists` compares the required checks with the jobs of `checks.yml`
  alone, so the list would have to stand outside its markers, unchecked, or the template's check
  would have to change.
- **A second ADR that narrows OPS-rust-stable-behind-scripts** — a short record of the exception
  alone. The `Narrows:` field names only a clause of a `NUC-` ADR
  ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)), and a project changes an accepted project ADR
  only by superseding it
  ([NUC-decisions-are-proposed-then-accepted §6](NUC-decisions-are-proposed-then-accepted.md)).
- **Another example** — a declared check whose program is not `cargo`, such as `git diff --check`.
  It avoids the exception, but drops the example the maintainer chose with the feature spec. On a
  clean checkout in CI, `git diff --check` decides nothing.
- **No declaration** — this repository declares no check, and the tables stay tested on fixtures
  alone. The repository would not run the feature it ships, and `checks/declared` would hold
  nothing here.
- **The declared check runs `scripts/check-build.sh`** — it matches the existing step. But the
  runner's list already runs that script, so `nuc gate` would build and test twice, and the example
  would declare nothing new.
- **A script around the cargo call** — a script is a check of its own under NUC-checks-are-bash
  and belongs in the runner's list, not among the declared checks.

## Sources / Prior art

- The catalogue entry [*Toolchain*](../../.agents/skills/propose-adr/concepts/toolchain.md) and
  the Rust row of its table.
- [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and
  [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit), both reading the
  [RustSec advisory database](https://rustsec.org/).
- [The rustup book, *Overrides*](https://rust-lang.github.io/rustup/overrides.html): the
  `rust-toolchain.toml` file.
- GitHub, *Troubleshooting required status checks*: a required check counts only from an eligible
  trigger such as `pull_request` or `push`, and a workflow skipped by a path filter leaves its check
  pending, so a required job runs on every pull request.
  https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/collaborating-on-repositories-with-code-quality-features/troubleshooting-required-status-checks
- GitHub, *About billing for GitHub Actions*: "The use of standard GitHub-hosted runners is free …
  in public repositories". The page does not name each platform in that sentence.
  https://docs.github.com/en/billing/managing-billing-for-your-products/managing-billing-for-github-actions/about-billing-for-github-actions
- The check runs of this repository: a matrix job reports one check run per entry, named
  `<job> (<values>)`, as `portability (macos-latest)`, where the three platform runs take under a
  minute each and the slowest `parity` shard about nine to ten, on 2026-11-18.
- `cargo fmt --help` of the toolchain 1.99.1: `--all` formats all packages and their local
  path-based dependencies, and `--check` runs rustfmt in check mode. Read on 2026-12-15.
- [SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md) and
  [API-command-line-declares-checks](API-command-line-declares-checks.md): the declared checks and
  their fourth list.

## Consequences

- Positive: one script per concern, run alike by the pre-push hook and CI. The toolchain is the
  same on every machine. The audit cannot pass unseen (Q-1, Q-3). Q-4 gates every merge into
  `main`, whoever waits for the platforms or does not.
- Negative / trade-offs: a push without the network fails until it has one, or is pushed with
  `--no-verify`, visibly. `cargo deny` and `cargo audit` overlap on advisories, which Q-3 accepts.
  A pull request waits for three more runners, though not longer than for `parity`. An outage of
  one runner image blocks every merge until it recovers, or until a maintainer bypasses the
  ruleset. No check compares the names of the check runs with the values of the matrix. A label
  renamed in the matrix but not in `CONTRIBUTING.md` leaves the ruleset waiting for a check run
  that never reports, and an entry dropped from the list runs unrequired.
- Declared checks: this repository runs the declared checks it ships, locally through `nuc gate`
  and in CI as a step. The format of the code is checked twice in the `build` job, by
  `cargo fmt --check` in `scripts/check-build.sh` and by the declared `cargo fmt --all --check`.
  Both read one toolchain, so they cannot disagree.
- Follow-ups: mutation testing and a duplication tool, when a design revision calls for them;
  whether a runner image that moves under its label, as `macos-latest` does, should be pinned to a
  version; whether the rule `docs/check-lists` should read the values of a matrix, a change of the
  template's check.

## Enforcement

The golden path's tests in `tests/check.rs` cite this ADR with a `Verifies:` marker.
`tests/declared_steps.rs` reads this repository's `nuc.toml` and `checks.yml`. It fails where a
declared check whose program is `cargo` names a toolchain, or has its step in a job that does not
run `bash scripts/check-build.sh`. It cites this ADR. The rule `docs/check-lists` of
[`scripts/check-docs.sh`](../../scripts/check-docs.sh) fails while the build and deps jobs, the
`run` lines of `scripts/check-all.sh`, and the required checks of `CONTRIBUTING.md` disagree. It
also fails when the list names the `portability` job, which has a matrix, by its bare name instead
of its check runs. `scripts/sensor-repo-settings.sh`, run on a maintainer's instruction, reports a
ruleset on `main` that differs from the list.

**Not mechanically decidable:** two things the review holds.

- The values and the number of the check runs the list names match the matrix of the job. The rule
  `docs/check-lists` leaves that to the workflow.
- The ruleset on GitHub requires them. The settings sensor reports it only when a maintainer runs
  it, since no test of this repository can reach the ruleset.
