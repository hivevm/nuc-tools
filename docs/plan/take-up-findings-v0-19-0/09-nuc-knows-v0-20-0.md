# Ticket: nuc knows template release v0.20.0

## What to build

`nuc` reads a tree whose README names v0.20.0 as v0.20.0, not as v0.19.0, from 0.16.14 on. The
tag does not exist yet. The session compares the template's `main` after the cut of ticket 08 with
v0.19.0, and decides which list checks v0.20.0:

- v0.17.0's, if no check of the template changed, which the spec expects;
- otherwise one of its own, with the ADR that decides the change
  (DEV-checks-change-here-against-copies).

It lands on `feat/nuc-0-16-14`, before the release chain of ticket 10, so that nuc already knows
v0.20.0 when it is cut (G-14). The trial take-up with the tag is ticket 11's. Where the release pull
request of ticket 11 changes a check after all, a patch must follow, and ticket 11 says so.

## Acceptance criteria

- [ ] Given a tree whose README names v0.20.0, when `nuc check` runs, then it reads v0.20.0. It
      reports what it reports on the same tree named v0.19.0.
- [ ] Given the table of known releases, when its test runs, then it holds v0.20.0 and the list
      that checks it.
- [ ] Given the hand-off, when it is read, then it names the commit of the template's `main` it
      compared, and each check that changed there, or says there is none.

## Read first

- Touches: `src/placement.rs`, `src/gate/` (the lists per release), `tests/releases.tsv`,
  `tests/releases.rs`, `nuc.toml` (the comment that names the releases nuc places)
- API-floor-at-v0-16-0, API-gate-runs-lists-per-release, DEV-checks-change-here-against-copies.
- The template's `main` after the cut, read with `gh api` or a clone outside this checkout.
- Golden path: ticket 05 of take-up-v0-19-0, in `git show 83153f70^:docs/plan/take-up-v0-19-0/`,
  and its commits.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/08-the-cut-of-v0-20-0.md

## Mode

with the human: it changes what every derived project's checks decide, and DEV-one-agent-one-ticket
allows no unattended work.
