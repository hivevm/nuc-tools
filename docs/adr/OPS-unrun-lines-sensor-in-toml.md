# OPS-unrun-lines-sensor-in-toml: A sensor that `nuc.toml` declares as a check names the lines of `src/` a change adds that no test runs, over cargo-llvm-cov pinned in the Dev Container

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the sensor of the lines no test runs under `scripts/` and its self-test, their tables `[[check]]` in `nuc.toml` and their run in the job `checks` of `checks.yml`, the installer of cargo-llvm-cov under `.devcontainer/` and its line in `devcontainer.json`, the `check-cfg` of `cfg(coverage)` in `Cargo.toml`, and the cleared environment of the test fixtures in `tests/support/`

## Context

The design revision of 2026-11-22 read the cost of the work on `nuc upgrade`. Each of its five
tickets took two rounds of review. In three of them, the findings of the first round were branches
no test ran: refusals no run of the binary decided, the plan deleting `README.md`, and the failure
branches of the replay. In a fourth, a unit test ran the de-duplication and did not decide it. A
report of unrun lines does not show that. A round of review costs a run of the checks, 923 s in
the last run then. The tickets of that revision showed the same: the reviewers found untested
branches by mutants, by hand.

A report of the lines a change adds that no test runs shows these branches before the review. The
cause is in the project's own checks, not in the template's.

[OPS-toolchain-checks-held-without-parity](OPS-toolchain-checks-held-without-parity.md) holds the
toolchain. Its toolchain holds the components `rustfmt` and `clippy` alone. The Dev Container
installs ShellCheck by a script that pins its version and checksums
(`.devcontainer/install-shellcheck.sh`). It installs cargo-deny and cargo-audit by
`cargo install --locked` at fixed versions
([OPS-dev-container-pins-and-reaches](OPS-dev-container-pins-and-reaches.md)).

cargo-llvm-cov wraps the instrumentation of rustc (`-C instrument-coverage`) and `llvm-cov`. It
needs the rustup component `llvm-tools-preview`. It writes `lcov` among other formats, and builds
with `cfg(coverage)` set. Its releases carry archives for Linux, macOS, and Windows, x86_64 and
aarch64, without checksum files. Since 0.8.5 they carry an artifact attestation; the latest at the
first decision was v0.9.2.

The contract tests run the built `nuc` as a process under a cleared environment, which passes only
`PATH` and `SystemRoot` ([TEST-fixtures-keep-own-home](TEST-fixtures-keep-own-home.md)). An
instrumented binary writes its profile where `LLVM_PROFILE_FILE` names, by default into its
current directory. Cleared of the variable, the binary run by a test writes that file into the
fixture's root. The snapshots and the git status the tests compare then differ, and the profile is
lost with the fixture.

`NUC-checks-run-by-nuc §3` has the local gate and CI run the same checks. `nuc gate` runs the
checks `nuc.toml` declares as tables `[[check]]`, in the hooks and, with `--ci`, in the job
`checks`. A declared check is the one place a project's own script runs in the gate.
`NUC-checks-run-by-nuc §5` keeps two kinds of script out of the gate: one that reads what only the
host holds, and one that changes the repository. A sensor that reports on the tree is neither.
[OPS-dev-container-pins-and-reaches §2](OPS-dev-container-pins-and-reaches.md) pins a tool the
checks run the same in the container and in CI. The instrumented test run costs about what
`cargo test` does, in a target of its own.

`NUC-checks-run-by-nuc §4` asks the self-test of the template's sensor scripts to cite it, and
`traceability/sensor-tests` asks the same of this repository's, by their name
([API-sensor-tests-cite-checks-adr](API-sensor-tests-cite-checks-adr.md)). The template no longer
fixes the naming `sensor-*.sh` and a header form for a sensor. So this repository decides by
itself how its sensor is named and headed.

The bash under `scripts/lib/` has no such tool in place, and none was asked for.

The maintainer chose a sensor that reports and never fails on what it reports, for the Rust
sources, with the tool pinned in the Dev Container. It runs in CI as well, with the tool pinned
there by the same installer.

## Decision

We will have a sensor of the checks, over a pinned cargo-llvm-cov, name the lines of `src/` a
change adds that no test runs.

- **What it reports:** `scripts/sensor-unrun-lines.sh` names each line the change adds under
  `src/` that the `lcov` report of cargo-llvm-cov counts as run zero times. The change is the diff
  against the merge base with the remote's `main`, or against a base it is given. It prints one
  line per such line, `<file>:<line>`, and a count. It exits 0 whatever it reports. It exits 2,
  naming the cause, where cargo-llvm-cov or `llvm-tools-preview` is missing. It does so too where
  the instrumented test run fails, and reports nothing then (Q-1).
- **Where it runs:** as a table `[[check]]` of `nuc.toml` whose `run` is `bash` and the sensor.
  Its self-test `scripts/test-sensor-unrun-lines.sh` has a table of its own beside it. `nuc gate`
  runs both in the hooks. The job `checks` of `checks.yml` runs them through `nuc gate --verbose
  --ci`, as `NUC-checks-run-by-nuc §3` asks.
- **The tool:** `.devcontainer/install-cargo-llvm-cov.sh` installs cargo-llvm-cov at one version
  from its release page, and the component `llvm-tools-preview` through rustup. It refuses an
  archive whose SHA-256 is not the one it holds for its machine, as
  `.devcontainer/install-shellcheck.sh` does. The checksum decides, not the attestation.
  `devcontainer.json` runs it on creation, and the job `checks` runs it before the checks. Both run
  the installer of ShellCheck that way. The version stands in the installer alone.
  `rust-toolchain.toml` stays as it reads. `Cargo.toml` names `cfg(coverage)` in the `check-cfg`
  of its `unexpected_cfgs` lint, which `-D warnings` would otherwise fail on.
- **The fixtures:** built with `cfg(coverage)`, the cleared environment of `tests/support/` passes
  `LLVM_PROFILE_FILE` through where it is set. That build alone departs from the allowlist
  [TEST-fixtures-keep-own-home](TEST-fixtures-keep-own-home.md) gives the fixtures. Built
  otherwise, it passes `PATH` and `SystemRoot` alone, as before.
- **Its name and header:** the sensor is `scripts/sensor-unrun-lines.sh`, and its self-test
  `scripts/test-sensor-unrun-lines.sh` stands beside it. By that name `traceability/sensor-tests`
  reads the self-test as a sensor's (API-sensor-tests-cite-checks-adr). The first line of the
  sensor's header comment reads `# Sensor: unrun lines (<this ADR>).` It says what the sensor
  counts, and that it reports and never fails on it.

**Out of scope:**

- coverage of the bash under `scripts/`;
- a threshold or a gate;
- mutation testing, which
  [DEV-mutants-sensor-runs-on-instruction](DEV-mutants-sensor-runs-on-instruction.md) decides.

## Latitude

None.

## Alternatives considered

- **A `run` line of `scripts/check-all.sh`** — what an earlier ADR decided.
  It carried every clause but where the sensor runs. Template release v0.15.0
  dropped that runner, so the sensor became a table `[[check]]`.
- **The sensor's place and self-test drawn from the template's bash ADR, cited by its
  identifier** — what an earlier ADR decided. Template
  release v0.16.0 superseded that ADR by `NUC-checks-run-by-nuc`. Its clauses moved there, but not
  the naming `sensor-*.sh` and the header form, so this repository decides those itself.
- **The bash ADR kept as history by its identifier** — what an earlier ADR
  decided. Template release v0.17.0 deletes that ADR's file, and
  `docs/adr-refs` fails each mention of an identifier it no longer finds. A move of the mentions by
  the map of v0.17.0 would have the history read that `NUC-checks-run-by-nuc` supersedes itself.
- **Leave it to review** — costs nothing to build. Three of five tickets show it costs a round of
  review each. A reviewer finds an unrun branch only where it thinks to try a mutant.
- **Run it on instruction** — keeps the gate as fast as it is. But `NUC-checks-run-by-nuc §5`
  keeps only two kinds of script out of the gate, and a sensor that reports is neither. A run of
  some tens of seconds still pays for itself in the gate.
- **A step of CI alone** — a session would read it only after pushing, past the review it would
  have saved. `NUC-checks-run-by-nuc §3` keeps CI and the local gate alike.
- **A gate on a threshold** — a number to defend, and a threshold met by lines elsewhere hides the
  unrun lines of the change.
- **Mutation testing of the diff, as cargo-mutants `--in-diff`** — decides what coverage does not:
  a line a test runs and does not assert on. The de-duplication of the citations in the work on
  `nuc upgrade` was such a line. It tests the suite once per mutant, minutes where coverage takes
  one test run. DEV-mutants-sensor-runs-on-instruction has the review read it.
- **`llvm-tools-preview` in `rust-toolchain.toml`** — one place for the toolchain. But every job of
  CI would install a component only the job `checks` runs.
- **`LLVM_PROFILE_FILE` passed always** — simpler, but the fixtures' environment would widen in
  every build for a variable only a coverage build reads.
- **`cargo install --locked`** — no binary downloaded, but the container builds the tool from
  source at each creation. The maintainer chose the pinned release.
- **cargo-tarpaulin** — its default engine on Linux traces by ptrace, on x86_64 alone, which leaves
  an arm64 container out. Its llvm engine reads the same instrumentation as cargo-llvm-cov.
- **grcov** — reads the same profiles, but leaves the instrumented build and the run of the tests
  to scripts of the project's own.
- **A copy of the template's last bash runner for the project's own lines** — the sensor would keep
  its place. But the project would run two gates, and the hooks and CI would run `nuc gate` beside
  it.

## Sources / Prior art

- The release notes of template releases v0.16.0 and v0.17.0, with the map of the bash ADR, read
  at the tag of v0.17.0 on 2026-12-28.
- cargo-llvm-cov — <https://github.com/taiki-e/cargo-llvm-cov>: installation,
  `llvm-tools-preview`, `cfg(coverage)`, the `lcov` output, the release archives and the
  attestations since 0.8.5; release v0.9.2 of 2026-11-20.
- The Rust compiler's instrument-coverage —
  <https://doc.rust-lang.org/rustc/instrument-coverage.html>: `LLVM_PROFILE_FILE` and the default
  profile an instrumented binary writes in its current directory.
- cargo-mutants — <https://mutants.rs/>: mutation testing of a diff.
- The design revision of 2026-11-22, ticket *Decide whether a sensor reports the lines no test
  runs*, and the reviews of the tickets of `nuc-upgrade` and of that revision.
- `.devcontainer/install-shellcheck.sh`, the pattern of a pinned installer.
- The release notes of template release v0.15.0, on the tables `[[check]]`.

## Consequences

- Positive: a session sees the branches its change leaves unrun before it hands the change to a
  review. It writes the test then, which saves the rounds the reviews spent on them. The report is
  of the change alone, so the lines it names are the session's to judge.
- Negative / trade-offs:
  - One more tool in the Dev Container and in the job `checks`, pinned by checksum, and the
    component `llvm-tools-preview` in both.
  - Each run of `nuc gate` adds an instrumented test run, in a target of its own, a few minutes on
    its first build. The pre-push hook runs the gate, so each push pays the run too, and the job
    `checks` takes longer.
  - A line run by a test that asserts nothing counts as run. The sensor shows what no test reaches,
    not what no test decides.
  - Outside the Dev Container, the sensor ends the gate with exit 2 until the tool is installed by
    hand. The pre-push hook refuses each push until then.
  - `nuc gate` shows a declared check as a check, not as a sensor: its last line, the count, where
    it passes. `--verbose` shows each line it names.
- Follow-ups: whether the bash under `scripts/lib/` gets such a report once a tool is in place;
  whether `nuc` shows a declared check as a sensor.

## Enforcement

`scripts/test-sensor-unrun-lines.sh` cites this ADR's identifier and `NUC-checks-run-by-nuc`,
which `traceability/sensor-tests` asks of it (API-sensor-tests-cite-checks-adr). The
self-test writes an `lcov` report and hands it to the sensor with `--lcov <file>`. The fixture is
a change with a line a test runs and one no test runs. It fails unless the sensor names the second
alone and exits 0. It also runs the sensor with two stand-ins of `cargo` on `PATH`: one that lacks
`llvm-cov`, and one whose test run fails. It fails unless each ends with exit 2. The installer's
self-test cites this ADR and fails on an archive whose SHA-256 is not the pinned one. A test of
`tests/support/` cites this ADR. It fails unless the cleared environment of a build without
`cfg(coverage)` passes `PATH` and `SystemRoot` alone. The sensor's own run decides the build with
`cfg(coverage)`: a profile lost to a fixture fails the instrumented test run.

**Not mechanically decidable:** the header of the last item of the Decision. No rule of `nuc` reads
it, so the review holds it.
