# Ticket: the pinned tool, an instrumented run that is green, and its cost

## What to build

The tracer bullet. The Dev Container and CI can install cargo-llvm-cov at one pinned version,
verified by checksum, with `llvm-tools-preview`. The crate builds with `cfg(coverage)` without a
warning, and the contract tests pass under coverage, the profile of each binary a test runs written
where cargo-llvm-cov reads it. The cost of an instrumented run of the suite is measured, cold and
incremental, and written into the hand-off, so that the second ticket sizes the `sensors` job's
timeout on it.

## Acceptance criteria

- [ ] Given a served archive whose SHA-256 is not the pinned one, when the installer runs, then it
      exits 1 and installs nothing.
- [ ] Given the installer has run, when it runs with `--verify`, then it exits 0; given another
      version on `PATH`, then it exits 1.
- [ ] Given `devcontainer.json`, when the container is created, then it runs the installer and its
      `--verify`, as it runs those of ShellCheck.
- [ ] Given a build without `cfg(coverage)`, when a fixture runs `nuc`, then its environment passes
      `PATH` and `SystemRoot` alone; a test of `tests/support/` decides it and cites
      OPS-coverage-names-unrun-lines, whose status flips to accepted in the same commit.
- [ ] Given the installed tool, when `cargo llvm-cov --lcov` runs the suite, then every test
      passes and no fixture holds a profile file.
- [ ] The hand-off names the seconds of the instrumented run, cold and incremental, beside those of
      `scripts/check-build.sh`.

## Read first

- Touches: `.devcontainer/install-cargo-llvm-cov.sh`, `.devcontainer/devcontainer.json`,
  `scripts/test-install-cargo-llvm-cov.sh`, `scripts/check-all.sh`, `Cargo.toml`,
  `tests/support/mod.rs`, `docs/adr/OPS-coverage-names-unrun-lines.md`, `docs/adr/README.md`
- The golden path: `.devcontainer/install-shellcheck.sh` and `scripts/test-install-shellcheck.sh`.
- The seam: the installer's self-test, served archives under a base URL; `tests/support/`.

## Blocked by

- None (can start immediately)

## Mode

unattended. It writes inside the repository, installs only into the container, and its stop is
concrete: where the pinned checksum cannot be read from the release's own asset digests, or the
suite stays red under coverage after two attempts, the session writes what it found here and hands
off.
