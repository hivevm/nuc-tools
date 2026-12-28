# Ticket: `nuc upgrade` writes the hooks' pin and drops the declared checks of deleted files

## What to build

Milestone 0.16.1. As the accepted successor of API-upgrade-keeps-sourced-libraries decides:

- `nuc upgrade` writes `.githooks/nuc.blobs` with the hooks it writes, from the row of the pin table
  for their release, and lists it only where the project changed a hook. The backlog entry
  `upgrade-writes-hooks-without-their-pin.md` goes;
- it drops a declared check whose run names only files the release deletes, removes a deleted path
  from a run that names others too, and lists what it cannot decide (#236, its comment).

## Acceptance criteria

- [ ] Given a project on v0.16.0 with the template's hooks, when it takes up v0.17.0, then
      `.githooks/nuc.blobs` names the release of the hooks written, and `hooks/pin` passes.
- [ ] Given a project whose `nuc.toml` declares a check that runs only a file the release deletes,
      when it takes up the release, then the table is gone, and a run that names a deleted path
      beside others no longer names it.
- [ ] Given a check `nuc upgrade` cannot decide, when it runs, then it lists the table by its key.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236, on its
      comment about declared checks of deleted files, carries a status comment that names the pull
      request.

## Read first

- Touches: `src/upgrade.rs`, `src/shell/upgrade.rs`, `src/pin.rs`, `src/config.rs`,
  `tests/contract.rs`, `tests/support/upgrade.rs`, `docs/backlog/`
- ADRs: the successor of API-upgrade-keeps-sourced-libraries from ticket 01,
  API-hooks-pin-matches-sha1-blobs

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md
- docs/plan/nuc-0-16-1/06-a-command-writes-the-blob-list.md

## Mode

unattended once the batch of ADRs is accepted: the upgrade tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
