# Ticket: The review reads the surviving mutants of a change

## What to build

This ticket starts only once the maintainer has accepted
[DEV-review-reads-surviving-mutants](../../adr/DEV-review-reads-surviving-mutants.md), which is
proposed. It implements that ADR as its *Decision* and *Enforcement* name it:

- `.devcontainer/install-cargo-mutants.sh`, which pins cargo-mutants by version and by the SHA-256
  of its release archive, as `.devcontainer/install-cargo-llvm-cov.sh` pins cargo-llvm-cov. Where
  the release has no archive for the machine, it builds the pinned version with
  `cargo install --locked`. Its self-test `scripts/test-install-cargo-mutants.sh`, and its line in
  `.devcontainer/devcontainer.json`;
- `scripts/sensor-surviving-mutants.sh` and its self-test, named on an `# On instruction:` line of
  `scripts/check-all.sh`, its self-test in the three lists;
- the step of the `review` skill that names the sensor, and its report among the reviewer's
  inputs.

The measurement of the ADR's *Context* found the options a run inside the repository needs:
`--copy-vcs true`, and the system's temporary directory for the tests through Cargo's `[env]`.

## Acceptance criteria

- [ ] Given the maintainer's word that the ADR is accepted, when the change adds the sensor's
  self-test, then the same change flips the ADR's status line and its index row.
- [ ] Given a stand-in `cargo` that reports one caught and one surviving mutant, when the sensor
  runs, then it names the survivor alone and exits 0, and the arguments the stand-in records carry
  `--in-diff`, `--copy-vcs true`, an output under `target/mutants`, one job, and the
  `env.TMPDIR` configuration; given a stand-in without `mutants`, or one whose baseline fails,
  then it exits 2.
- [ ] Given an archive whose SHA-256 is not the pinned one, when the installer runs, then it
  installs nothing and exits 1; given a machine without an archive, then it asks `cargo` for
  `install --locked` at the pinned version.
- [ ] Given the Dev Container rebuilt, when the sensor runs over the diff of a recent ticket, then
  its copies stand under `target/mutants/` alone, and the hand-off names its seconds.

## Read first

- Touches: `.devcontainer/install-cargo-mutants.sh`, `.devcontainer/devcontainer.json`,
  `scripts/`, `scripts/check-all.sh`, `.github/workflows/checks.yml` (the self-tests),
  `CONTRIBUTING.md` (the required checks), `.agents/skills/review/SKILL.md`,
  `docs/adr/DEV-review-reads-surviving-mutants.md` and `docs/adr/README.md` (the status flip)
- Golden path: `.devcontainer/install-cargo-llvm-cov.sh` with
  `scripts/test-install-cargo-llvm-cov.sh`, and `scripts/sensor-unrun-lines.sh` with
  `scripts/test-sensor-unrun-lines.sh`
- DEV-review-reads-surviving-mutants, OPS-coverage-names-unrun-lines,
  OPS-dev-container-carries-and-reaches, NUC-checks-are-bash

## Blocked by

- None

## Mode

with the human: after the maintainer accepts the ADR. The status flip is the maintainer's word
alone, and the rebuild of the Dev Container in the last criterion needs the host.
