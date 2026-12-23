# Ticket: the pinned tree passes, and the ADRs are accepted

## What to build

The done-when of #203 holds on the binary: on the pinned tree without `scripts/`, `nuc gate`,
`nuc gate --ci <target> <base> <head>`, and every hook pass, with no bash started but for checks
`nuc.toml` declares. The ADRs of this plan flip to accepted as the maintainer decides, and the
architecture overview states the list.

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

## Read first

- Touches: `tests/contract.rs`, `tests/hooks.rs`, `docs/ARCHITECTURE.md`, `docs/adr/`
- Issue #203, *Done when*
- API-hook-checks-without-runner; SEC-gate-judges-in-ci
- The seam: the contract tests and the hook tests on the built binary

## Blocked by

- docs/plan/release-without-scripts/03-github-check-lists-takes-up-main.md
- docs/plan/release-without-scripts/04-rules-without-the-scripts.md
- docs/plan/release-without-scripts/05-the-sensors-without-the-scripts.md
- docs/plan/release-without-scripts/06-upgrade-across-the-cut.md

## Mode

with the human: the acceptance is the maintainer's, and DEV-one-agent-one-ticket allows no
unattended work.
