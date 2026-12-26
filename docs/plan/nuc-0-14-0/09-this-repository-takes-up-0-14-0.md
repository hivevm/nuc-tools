# Ticket: nuc-tools takes up nuc 0.14.0

## What to build

This ticket starts only after the release of 0.14.0, which the human approves. Once 0.14.0 is
released, its Feature published, and this repository pinned to it, this repository uses what
0.14.0 adds:

- `nuc.toml` names `comments/width` as its ADR says, and drops `scripts/check-comment-width.sh`
  with its self-test and their two tables;
- the own ShellCheck is one table with `files`, and `scripts/check-own-shell.sh` goes with its
  self-test;
- the unrun-lines sensor is declared with `sensor = true`;
- `minimum` reads 0.14.0;
- a successor of OPS-toolchain-checks-declared-for-gate is proposed through `propose-adr`. It takes
  the hold on the scripts of the workflows under `not_gates` back into its enforcement, and it
  replaces the dropped scripts in the ADRs that cite them.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` runs, then it passes without the two scripts and
      their self-tests.
- [ ] Given a comment line of 101 columns in a `.rs` file, when the gate runs, then
      `comments/width` fails it, where the dropped script failed it before.
- [ ] Given a new `.sh` file, when the gate runs, then the own ShellCheck reads it with no edit of
      `nuc.toml`.
- [ ] Given the successor ADR, when the human accepts it, then
      OPS-toolchain-checks-declared-for-gate is superseded with its citations moved.

## Read first

- Touches: `nuc.toml`, `scripts/`, `.devcontainer/` (the pin), `docs/adr/`, `CONTRIBUTING.md`
- OPS-toolchain-checks-declared-for-gate, OPS-nuc-version-by-change, SEC-gates-run-a-released-nuc
- The steps of the release of 0.13.0 and its pin, in the history of this repository

## Blocked by

- docs/plan/nuc-0-14-0/02-citations-fail-a-repeated-identifier.md
- docs/plan/nuc-0-14-0/03-tests-kept-reports-every-ignore.md
- docs/plan/nuc-0-14-0/04-comments-width.md
- docs/plan/nuc-0-14-0/06-a-declared-check-as-sensor-or-alone.md
- docs/plan/nuc-0-14-0/07-not-gates-scripts-held.md
- docs/plan/nuc-0-14-0/08-upgrade-writes-width-and-minimum.md

## Mode

with the human: the release, the pin, and the ADR's acceptance are the human's. It runs on a branch
of its own after the release, not on feat/nuc-0-14-0. The stop: a gate that stays red in two
attempts after the drops.
