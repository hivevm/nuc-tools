# OPS-rust-through-the-runner: Rust stable pinned in `rust-toolchain.toml`, cargo's build, test, fmt, and clippy behind `scripts/check-build.sh` on every platform of Q-4, the dependency audit behind `scripts/check-deps.sh`, and a check `nuc.toml` declares free to run cargo as a step of the job `checks`

- **Status:** 🟢 accepted
- **Date:** 2026-12-19
- **Deciders:** Markus Brigl
- **Applies to:** `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `scripts/check-build.sh`, `scripts/check-deps.sh`, their lines in `scripts/check-all.sh`, the `portability` job of `.github/workflows/parity-and-platforms.yml`, the checks `nuc.toml` declares whose program is `cargo` and their steps in `.github/workflows/checks.yml`, the benchmark workflow, and the Build, Test & Run section of `README.md`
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
that asks for tests that decide, as Q-1 does. A design revision has since called for
mutation testing, which
[DEV-review-reads-surviving-mutants](DEV-review-reads-surviving-mutants.md) decides; none has
called for a duplication tool.

`cargo deny check` and `cargo audit` both fetch the RustSec advisory database, so the script that
runs them needs the network. The pre-push hook runs every check of `scripts/check-all.sh`, so it
needs the network too.

The toolchain and the two scripts were first decided with a job of `checks.yml` per script. Template
release v0.13.3 runs the checks in one job, and
[OPS-parity-and-platforms-run-apart](OPS-parity-and-platforms-run-apart.md) decides how this
repository follows.

`nuc.toml` declares one check, `cargo fmt --all --check`, which `nuc gate` runs after the runner's
list ([API-command-line-with-branch](API-command-line-with-branch.md)). The rule `checks/declared`
holds it to a step of `checks.yml` with the same words
([SEC-gate-runs-declared-commands §8](SEC-gate-runs-declared-commands.md)). `rustfmt` of another
version may format the same code otherwise. The rustup proxy `cargo` reads `rust-toolchain.toml`
from the directory it runs in and its parents, so a step run from the root of the checkout uses the
pinned toolchain.

## Decision

We will build, test, and lint with cargo on Rust stable pinned in `rust-toolchain.toml`, through
`scripts/check-build.sh`, and audit the dependencies through `scripts/check-deps.sh`. Each script is
a `run` line of `scripts/check-all.sh`, which the job `checks` of `checks.yml` calls. A check
`nuc.toml` declares may run cargo as a step of its own in that job.

- **Platforms:** `scripts/check-build.sh` runs on Linux x64 in the job `checks`. It runs on Linux
  arm64, macOS, and Windows as the `portability` job of `parity-and-platforms.yml`, required as
  [OPS-parity-and-platforms-run-apart](OPS-parity-and-platforms-run-apart.md) decides. The matrix
  `os` of that job holds `ubuntu-24.04-arm`, `macos-latest`, and `windows-latest`. Its `fail-fast`
  is off, so that one red platform does not hide another.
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
    code, which [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) names.
- **Declared checks:** a check `nuc.toml` declares may run `cargo` as a step of its own in
  `checks.yml`, outside `scripts/check-build.sh`.
  - The step must stand in the job that calls `scripts/check-all.sh`, the job `checks`.
  - The step must run from the root of the checkout, as `nuc gate` runs a declared check.
  - The vector must name no toolchain, such as an argument `+<toolchain>`. `cargo` then runs the
    toolchain that `rust-toolchain.toml` pins, as `scripts/check-build.sh` does.
  - Every other cargo build, test, format, and lint stays behind `scripts/check-build.sh`.
- **Benchmark:** the measure of Q-5 runs in a workflow of its own on a schedule, not in
  `checks.yml`: `.github/workflows/benchmark.yml`, which measures `nuc hook reference-transaction`.

**Out of scope:**

- which platforms Q-4 names, a decision of the specification;
- a platform beyond the runner images GitHub hosts;
- mutation testing, which DEV-review-reads-surviving-mutants decides;
- a duplication tool;
- the test layout and harness, a decision of its own.

## Alternatives considered

- **`check-deps.sh` in CI only, and weekly** — keeps the network out of the pre-push hook. But a
  job outside `scripts/check-all.sh` breaks the lists NUC-checks-are-bash §5 holds together,
  and a push would reach CI unaudited.
- **Skip the audit when the network is down** — a pass on a database never fetched is the silent
  pass Q-1 forbids.
- **Mutation testing as a check of the runner** — a run of the tests per mutant would hold up every
  push. [DEV-review-reads-surviving-mutants](DEV-review-reads-surviving-mutants.md) has the review
  read it instead.
- **Mutation testing on a schedule** — it runs whatever changed, and its report reaches a session
  long after the change. The review of a change reads its own mutants instead.
- **A duplication tool (jscpd)** — none yet; the design revision adds it if duplication shows up.
- **The Q-5 benchmark in `checks.yml`** — the runners' timing noise would gate every push on a
  number that moves without a change.
- **A job of `checks.yml` per script** — what this record decided first. The rule
  `github/check-lists` of template release v0.13.3 fails on a gate job that runs a script itself.
- **Every cargo call behind the two scripts** — what this record decided first. The step of a
  declared check runs its own vector, so the example `cargo fmt --all --check` could not stand.
- **The platform jobs not required, recorded** — a workflow of their own that does not gate the
  merge. A red platform slips through whenever nobody waits for it; Q-4 would hold only by habit.
- **The platform jobs not required, reported** — the review binding sensor or the pull request
  template lists each platform's result for the human who merges. It reminds rather than decides,
  and a reminder is read or skipped like the result it repeats.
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
- `cargo fmt --help` of the toolchain 1.99.1: `--all` formats all packages and their local
  path-based dependencies, and `--check` runs rustfmt in check mode. Read on 2026-12-15.
- [SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md) and
  [API-command-line-with-branch](API-command-line-with-branch.md): the declared checks and their
  fourth list.

## Consequences

- Positive: one script per concern, run alike by the pre-push hook and CI. The toolchain is the
  same on every machine. The audit cannot pass unseen (Q-1, Q-3). Q-4 gates every merge into
  `main`, whoever waits for the platforms or does not.
- Negative / trade-offs: a push without the network fails until it has one, or is pushed with
  `--no-verify`, visibly. `cargo deny` and `cargo audit` overlap on advisories, which Q-3 accepts.
  An outage of one runner image blocks every merge until it recovers, or until a maintainer bypasses
  the ruleset.
- Declared checks: this repository runs the declared checks it ships, locally through `nuc gate`
  and in CI as a step. The format of the code is checked twice in the job `checks`, by
  `cargo fmt --check` in `scripts/check-build.sh` and by the declared `cargo fmt --all --check`.
  Both read one toolchain, so they cannot disagree.
- Follow-ups: a duplication tool, when a design revision calls for it; whether a runner image that
  moves under its label, as `macos-latest` does, should be pinned to a version.

## Enforcement

The golden path's tests in `tests/check.rs` cite this ADR with a `Verifies:` marker.
`tests/declared_steps.rs` reads this repository's `nuc.toml` and `checks.yml`, and cites this ADR.
It fails where a declared check whose program is `cargo` names a toolchain. It also fails where the
step of such a check stands in a job that does not call `scripts/check-all.sh`. The rule
`docs/check-lists` of [`scripts/check-docs.sh`](../../scripts/check-docs.sh) holds both scripts to
their lines in `scripts/check-all.sh`.

**Not mechanically decidable:** the values of the `os` matrix match the platforms Q-4 names. The
review holds it.
