# Ticket: `nuc upgrade` writes the `rules` list of the release

## What to build

Milestone 0.16.2. As the accepted ADR of ticket 12 on `nuc upgrade` decides, it writes the release's
`rules` list into `nuc.toml`, keeping each rule the project added, and lists a merge only where both
changed the same rule. The backlog entry `upgrade-leaves-the-rules-list-to-a-merge.md` goes.

## Acceptance criteria

- [ ] Given a project on v0.16.0 with a rule of its own, when it takes up v0.17.0, then `nuc.toml`
      names the release's list and the project's rule, and no `docs/check-lists`.
- [ ] Given a project and a release that changed the same rule, when it takes up the release, then
      the rule is listed by its key.

## Read first

- Touches: `src/upgrade.rs`, `src/placement.rs`, `tests/contract.rs`, `tests/support/upgrade.rs`,
  `docs/backlog/`
- ADRs: the ADR of `nuc upgrade` from ticket 12, API-toml-rules-and-hooks

## Blocked by

- docs/plan/nuc-0-16-1/12-the-adrs-of-0-16-2.md
- docs/plan/nuc-0-16-1/16-the-list-of-v0-17-0.md

## Mode

unattended once the batch of ADRs is accepted: the upgrade tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
