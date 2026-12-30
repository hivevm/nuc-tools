# Ticket: nuc upgrade keeps a library file a project's own script sources

## What to build

A test that `nuc upgrade` to a release that deletes `.agents/lib/` keeps each file of it that a
project's own script sources, and lists each such `source` line, as the template asks on
nuc-tools#288 and API-upgrade-merges-rules-and-setup decides. Where the test fails, the fix follows
the ADR.

## Acceptance criteria

- [ ] Given a project whose own script sources `.agents/lib/root.sh`, and a release that deletes
      `.agents/lib/`, when `nuc upgrade` runs, then `root.sh` stays and the output names the
      `source` line.
- [ ] Given a library file no script of the project sources, when `nuc upgrade` runs, then it is
      deleted.

## Read first

- Touches: `src/upgrade.rs`, `tests/`
- API-upgrade-merges-rules-and-setup, its clause on sourced files.

## Blocked by

- None (can start immediately)

## Mode

unattended: the behaviour is decided by an accepted ADR, the seam exists in the upgrade tests, and
the stop is a failing test the ADR does not settle, which the session hands off.
