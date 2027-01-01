# Ticket: nuc knows template release v0.20.0

## What to build

`nuc` reads a tree whose README names v0.20.0 as v0.20.0, not as v0.19.0. The session compares the
tag v0.20.0 with v0.19.0 and decides which list checks v0.20.0:

- v0.17.0's, if no check of the template changed, which the spec expects;
- otherwise one of its own, with the ADR that decides the change
  (DEV-checks-change-here-against-copies).

`nuc upgrade` takes a twin of a derived project on v0.19.0 to v0.20.0, in a clone outside this
checkout, from `refs/template/v0.20.0`. After the listed judgments the twin passes `nuc gate`. Each
step of the notes that `nuc upgrade` does not do is named in the hand-off.

This is the patch 0.16.15, as 0.16.11 knew v0.19.0 after its tag. It lands on a branch of its own,
through one pull request.

## Acceptance criteria

- [ ] Given a tree whose README names v0.20.0, when `nuc check` runs, then it reads v0.20.0. It
      reports what it reports on the same tree named v0.19.0.
- [ ] Given the table of known releases, when its test runs, then it holds v0.20.0 and the list
      that checks it.
- [ ] Given a twin on v0.19.0 and the tag v0.20.0, when `nuc upgrade v0.20.0` runs and its
      judgments are done, then `nuc gate` passes.
- [ ] Given the hand-off, when it is read, then it names each step of the notes beyond the
      judgments, or says there is none.

## Read first

- Touches: `src/placement.rs`, `src/gate/` (the lists per release), `tests/releases.tsv`,
  `tests/releases.rs`, `nuc.toml` (the comment that names the releases nuc places)
- API-floor-at-v0-16-0, API-gate-runs-lists-per-release, DEV-checks-change-here-against-copies.
- The tag v0.20.0, fetched to `refs/template/v0.20.0`, and its notes.
- Golden path: ticket 05 of take-up-v0-19-0, in `git show 83153f70^:docs/plan/take-up-v0-19-0/`,
  and its commits.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/10-the-release-of-v0-20-0.md

## Mode

with the human: it changes what every derived project's checks decide, and DEV-one-agent-one-ticket
allows no unattended work.
