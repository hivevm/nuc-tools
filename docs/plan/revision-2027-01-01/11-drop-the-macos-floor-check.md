# Ticket: Drop the macOS floor check

## What to build

`.github/scripts/check-macos-floor.sh` fails a step of a macOS job that runs a script sourcing
`lib/bash.sh` or `lib/selftest.sh`, since the runner's bash 3.2 stops below the floor of 4.4
(NUC-checks-run-by-nuc §6). Its self-test and the fixture
`.github/scripts/fixtures/check-macos-floor.txt` go with it, and `nuc.toml` runs both as two tables
of every gate. It came from revision-2026-11-14 (c7c65e0c), after two mistakes: the release
self-test without its `if:` on macOS, and the build script behind the floor in the portability
job.

The design revision of nuc-0-16-15 proposes it as the rule that prevented nothing since the last
revision (NUC-design-is-revised §7):

- No run of CI on `main` failed since the last revision, and the script has not changed since
  2026-12-27 (0b0e3b21). Its fixture was edited twice for nuc 0.16.15 to follow the steps (e1b7d0b4,
  23b6fb4b): a cost, not a mistake it caught. No ADR and no criterion cites the check or its
  self-test, which carries no marker.
- Since nuc 0.16.15 (e1b7d0b4) the macOS jobs run the four `cargo` commands as steps, and
  `tests/macos_at_release.rs` holds them to the tables. The portability job runs on Linux arm64 and
  Windows only.
- The scripts a macOS step still runs are `release/*.sh`; `scripts/test-release.sh` is skipped
  there by its `if:`. Each is a path of `release-test.yml`, whose macOS job runs it on the pull
  request that changes it, or that changes a step of `release.yml` or `release-test.yml`.

What it still guards: a step added to `release.yml` alone, which only a release runs. The human
may keep the check for that, narrow it to `release.yml`, or drop it. A drop is the 174 lines of the
check, the 101 of its self-test, the 61 of the fixture, the two tables, and the sentence of the
overview.

## Acceptance criteria

- [ ] Given the human's choice, when the change lands, then `nuc gate` runs the check as chosen and
      passes from the repository root.
- [ ] Given a drop, when it lands, then `docs/ARCHITECTURE.md` and `nuc.toml` name no script that
      is gone, and `github/check-lists` passes.

## Read first

- Touches: `.github/scripts/check-macos-floor.sh`, `.github/scripts/test-check-macos-floor.sh`,
  `.github/scripts/fixtures/check-macos-floor.txt`, `nuc.toml`, `docs/ARCHITECTURE.md`
- ADRs: NUC-design-is-revised, NUC-checks-run-by-nuc, OPS-toolchain-checks-held-as-tables.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human decides what to drop (NUC-design-is-revised §7).
