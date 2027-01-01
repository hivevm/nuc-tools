# Ticket: The bash this repository no longer needs

## What to build

This repository drops the bash of #331 that prevents nothing or that tables say better. This
ticket replaces ticket 04 of the design revision of 2027-01-01, whose file the plan commit deleted.

- **The library's header.** The header of `scripts/lib/check.sh` names the scripts that source it
  today. It no longer names `check-docs.sh` and `check-traceability.sh`, which are gone.
- **The short-lines sensor goes**, by the successor of OPS-short-lines-sensor-in-toml. So do its
  self-test, its fixture table, their two tables in `nuc.toml`, and its paragraph in the overview.
  It caused no commit since the revision of 2026-12-29 added it. #324 named 500 lines and rewrapped
  none. #329 named 11 lines of copied skills. The review found the uneven lines of a0db2194.
  Where the human narrows it instead, the ticket narrows it as the successor says.
- **The build script goes**, by the successors of OPS-toolchain-checks-held-without-parity and
  SEC-gates-run-a-released-nuc.
  - `nuc.toml` declares lint, build, and tests as three tables beside the table of the format.
  - The portability job and the two macOS steps run the same commands as steps.
  - The test of the macOS step holds each step of the three workflows to the tables.
  - The check of the gates no longer skips the script. The README, the overview, and
    `CONTRIBUTING.md` name the tables.
  - Where the human keeps the script, this part is dropped and the hand-off says so.
- **The two sensors that stay** are named in the hand-off with the commits they caused. Unrun
  lines caused 84eb2a87 and 2b05af1a. Surviving mutants caused 24a018e9, 5913c247, 66f1392d, and
  ae448058.

The diff passes 400 lines: about 500 of its lines are deletions of whole files, which the review
reads by their list. The lines it adds stay below 200.

## Acceptance criteria

- [ ] Given the change, when `nuc gate` runs from the repository root, then it passes. No check
      names short lines or the build script.
- [ ] Given the workflows, when the test of the macOS step runs, then each of the three steps runs
      the commands of the tables, in their order.
- [ ] Given a step that drops one command, when that test runs, then it fails.
- [ ] Given `git grep` for the two scripts, when it runs, then it finds them only under
      `docs/adr/` and in the copied tables.
- [ ] Given the header of `scripts/lib/check.sh`, when it is read, then every script it names
      exists and sources it.
- [ ] Given the change, when it lands, then each removal names the successor that decides it.

## Read first

- Touches: `scripts/lib/check.sh`, `scripts/sensor-short-lines.sh`,
  `scripts/test-sensor-short-lines.sh`, `scripts/fixtures/sensor-short-lines.txt`,
  `scripts/check-build.sh`, `nuc.toml`, `.github/workflows/parity-and-platforms.yml`,
  `.github/workflows/release.yml`, `.github/workflows/release-test.yml`,
  `.github/scripts/check-gates.sh`, `.github/scripts/test-check-gates.sh`,
  `tests/macos_at_release.rs`, `README.md`, `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`
- The three successors drafted in ticket 02; NUC-design-is-revised; NUC-checks-run-by-nuc.
- The lane: `.github/workflows/release.yml` is a risky path of `[lanes]`, so the review reads a
  design note first.

## Blocked by

- docs/plan/nuc-0-16-15/02-the-adrs-of-the-cleanup.md

## Mode

with the human: the human decides what to drop (NUC-design-is-revised §7), and the release
workflow is a risky path.
