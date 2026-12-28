# Ticket: `nuc upgrade` writes the `rules` list of the release

## What to build

Milestone 0.16.2. As the accepted ADR of ticket 12 on `nuc upgrade` decides, it merges the
`rules` array of `nuc.toml` three ways, from the old release's, the new release's, and the
project's: what the release adds or drops is taken, what the project added or turned off stays, in
the release's order and then the project's own. It merges `minimum` as one value and judges it only
where both changed it to different values. The backlog entry
`upgrade-leaves-the-rules-list-to-a-merge.md` goes; the setup parts are ticket 18.

Ticket 12 found that the template's v0.17.0 still names `docs/check-lists`, and that a merge of
membership cannot conflict, so the criteria use a fixture release and the scalar `minimum`.

## Acceptance criteria

- [ ] Given a project with a rule of its own and a rule it turned off, and a fixture release that
      drops `docs/check-lists` and adds a rule, when it takes up the release, then `nuc.toml` names
      the release's list without `docs/check-lists`, with the added rule, the project's rule, and
      without the rule the project turned off.
- [ ] Given a project and a release that both changed `minimum` to different values, when it takes
      up the release, then `nuc.toml` is judged by its key; where only one side changed it, that
      side's value stands.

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
