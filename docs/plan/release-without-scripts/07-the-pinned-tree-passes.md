# Ticket: the pinned tree passes, and the ADRs are accepted

## What to build

The done-when of #203 holds on the binary: on the pinned tree without `scripts/`, `nuc gate`,
`nuc gate --ci <target> <base> <head>`, and every hook pass, with no bash started but for checks
`nuc.toml` declares. The ADRs of this plan flip to accepted as the maintainer decides, and the
architecture overview states the list.

The parity harness gains the variant without `scripts/` on the entry of the last runner, and the
check of the tag v0.15.0, as TEST-parity-corpus-pins-last-runner decides; ticket 02 left both here,
since the entries of tickets 03 to 05 differ from the runner until those land. The pin is the
template's commit that replaces the links into `scripts/` and keeps the scripts, which the
maintainer lands before the cut; on e3be5dd2 without `scripts/`, `docs/links` finds 58 links into
`scripts/`.

## Acceptance criteria

- [ ] Given the pinned tree without `scripts/` and no bash on the `PATH`, when `nuc gate` and
  `nuc gate --ci main <base> <head>` run, then both exit 0.
- [ ] Given the same tree, when git runs each hook through its shim, then each passes, and none
  starts bash.
- [ ] Given a declared check that runs `bash`, when the gate runs, then bash is started for it
  alone.
- [ ] Given each item of #203's list, when the hand-off is read, then each is decided in an ADR, in
  the list, or as not ported with its reason.
- [ ] Given the maintainer's acceptance of an ADR, when it flips, then the commit changes its header
  line only.
- [ ] Given the acceptance of API-rules-read-list-without-scripts, when the table test runs, then
  the case `no local runner` of `check-github` stands as decided by it, no longer as pending: on a
  tree of `unreleased` without the runner, `github/check-lists` holds the workflows to the list of
  v0.15.0 in place of reporting `absent`.
- [ ] Given the template's commit that replaces the links into `scripts/`, when the corpus pins it
  as the last runner, then the runner's copy and the copies of the tables are that commit's, and
  the harness passes.
- [ ] Given the entry of the last runner, when the harness runs, then it builds the variant
  without `scripts/` and runs `nuc gate` there, and each entry's verdict agrees with the runner's
  line of the same label on the entry's tree; no bash runs on that variant.
- [ ] Given the tag v0.15.0, when it exists, then the harness fails unless its one parent is the
  pin and its tree is the variant without `scripts/`; a self-test case holds each.

## Read first

- Touches: `tests/contract.rs`, `tests/hooks.rs`, `docs/ARCHITECTURE.md`, `docs/adr/`,
  `scripts/check-parity.sh`, `scripts/test-check-parity.sh`, `tests/parity/corpus.toml`,
  `tests/runners/`, `tests/tables/`, `tests/tables.blobs`, `tests/passes.blobs`
- Issue #203, *Done when*
- API-hook-checks-without-runner; SEC-gate-judges-in-ci; TEST-parity-corpus-pins-last-runner;
  TEST-tables-copied-from-last-runner
- The seam: the contract tests and the hook tests on the built binary

## Blocked by

- docs/plan/release-without-scripts/04-rules-without-the-scripts.md
- docs/plan/release-without-scripts/05-the-sensors-without-the-scripts.md
- docs/plan/release-without-scripts/06-upgrade-across-the-cut.md

## Mode

with the human: the acceptance is the maintainer's, and DEV-one-agent-one-ticket allows no
unattended work.
