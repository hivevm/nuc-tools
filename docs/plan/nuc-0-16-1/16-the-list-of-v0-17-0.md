# Ticket: The list of v0.17.0 drops `docs/check-lists`

## What to build

Milestone 0.16.2, #236 point 4. As the accepted successor of
API-gate-runs-the-carried-list (now API-gate-runs-lists-per-release) decides,
the list `nuc` carries for template v0.17.0 and later drops `docs/check-lists`. A tree on v0.17.0
whose `nuc.toml` still names the rule stays green (Q-6), and one that no longer names it is green
too. The list of v0.16.0 keeps it.

## Acceptance criteria

- [ ] Given a tree on v0.17.0 whose `nuc.toml` names `docs/check-lists`, when `nuc check` and `nuc
      gate` run, then both pass.
- [ ] Given a tree on v0.17.0 whose `nuc.toml` does not name it, when they run, then both pass, and
      `github/check-lists` reports nothing.
- [ ] Given the tests of the releases, when they run, then they hold the list of v0.17.0 and that of
      v0.16.0 apart by `docs/check-lists` alone.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/gate/lists.rs`, `src/gate.rs`, `tests/releases.rs`, `tests/releases.tsv`
- ADRs: the successor of API-gate-runs-the-carried-list (now API-gate-runs-lists-per-release) from
  ticket 12,
  API-rules-read-the-carried-list, DEV-checks-change-here-against-copies

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md

## Mode

unattended once the batch of ADRs is accepted: the tests decide it, it touches no release and no
remote, and the stop is a test that stays red in two attempts on one cause.
