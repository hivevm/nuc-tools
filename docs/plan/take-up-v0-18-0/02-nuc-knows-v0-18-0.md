# Ticket: nuc knows template release v0.18.0

## What to build

`nuc` places a tree of template release v0.18.0 at v0.18.0, not at v0.17.0. Its lists per release
carry v0.17.0's for v0.18.0, since no check changed there. Its own citations move to the successor
of NUC-hooks-run-nuc where the tree holds that file, and that identifier is spelt whole in the
source once this repository's record holds it.

## Acceptance criteria

- [ ] Given a tree whose README names v0.18.0, when `nuc check` runs, then it reads the tree as
      v0.18.0 and reports what it reports on the same tree named v0.17.0.
- [ ] Given `tests/releases.tsv`, when the test of the known releases runs, then it holds a row of
      v0.18.0 and the lists of `nuc` to it.
- [ ] Given a tree that holds the successor of NUC-hooks-run-nuc, when a finding cites
      NUC-hooks-run-nuc by a clause, then the message names the successor; on a tree without it, the
      old ADR.
- [ ] Given a tree of v0.18.0, when `nuc upgrade v0.18.0` runs on it, then it reports nothing to
      take up.

## Read first

- Touches: `src/placement.rs`, `src/explain.rs`, `src/rules/traceability_coverage.rs`,
  `tests/releases.tsv`, `tests/releases.rs`
- ADRs: API-floor-at-v0-16-0, API-own-citations-follow-the-successor,
  API-upgrade-merges-rules-and-setup.
- Golden path: the take-up of v0.17.0 into `nuc` (commit 2b4ee9c2).

## Blocked by

- None (can start immediately)

## Mode

with the human: it changes what every derived project's checks decide.
