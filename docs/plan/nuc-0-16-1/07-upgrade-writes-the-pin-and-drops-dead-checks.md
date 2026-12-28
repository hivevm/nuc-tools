# Ticket: `nuc upgrade` writes the hooks' pin and drops the declared checks of deleted files

## What to build

Milestone 0.16.1. As the accepted successor of
API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks) decides:

- `nuc upgrade` writes `.githooks/nuc.blobs` with the hooks it writes, by the writer of `nuc blobs`
  from the new release's list, and lists it only where the project changed a hook. The backlog
  entry `upgrade-writes-hooks-without-their-pin.md` goes;
- where a check's program, by its basename and past `env`, is an interpreter such as `bash` and its
  run names a deleted file, it lists the table for the hand and leaves it. Where the program itself
  is deleted, it drops the whole table and lists it. Otherwise a deleted file is dropped from the
  run. It lists what it cannot edit (#236, its comment).

## Acceptance criteria

- [ ] Given a project on v0.16.0 with the template's hooks, when it takes up v0.17.0, then
      `.githooks/nuc.blobs` names the release of the hooks written, and `hooks/pin` passes.
- [ ] Given a project whose `nuc.toml` declares `run = ["bash", "x.sh", "docs/a.md"]`, or
      `["env", "/usr/bin/bash", "x.sh"]`, and the release deletes `x.sh`, when it takes up the
      release, then the table stays as it was and is listed with `upgrade/file:check`.
- [ ] Given a run `["shellcheck", "-x", "a.sh", "b.sh"]` and the release deletes `a.sh`, when it
      takes up the release, then the run names `b.sh` alone.
- [ ] Given a check `nuc upgrade` cannot edit, when it runs, then it lists the table with
      `upgrade/file:check`.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #236, on its
      comment about declared checks of deleted files, carries a status comment that names the pull
      request.

## Read first

- Touches: `src/upgrade.rs`, `src/shell/upgrade.rs`, `src/pin.rs`, `src/config.rs`,
  `tests/contract.rs`, `tests/support/upgrade.rs`, `docs/backlog/`
- ADRs: the successor of
  API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks) from ticket 01,
  API-hooks-pin-matches-sha1-blobs

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md
- docs/plan/nuc-0-16-1/06-a-command-writes-the-blob-list.md

## Mode

unattended once the batch of ADRs is accepted: the upgrade tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
