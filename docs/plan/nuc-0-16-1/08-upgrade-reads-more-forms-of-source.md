# Ticket: `nuc upgrade` reads `source` after a command separator and across a continuation

## What to build

Milestone 0.16.1. As the accepted successor of
API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks) decides, `nuc
upgrade` keeps a library an own script sources after `&&`, `||`, `;`, `then`, `do`, `else`, or `{`,
and across a line continuation, in each form the ADR names. A test pins each form the ADR leaves,
and the heredoc and the string form as the ADR decides them. The reader, `sourced_path` and its
neighbours in `src/upgrade.rs`, may move beside `src/bash.rs`, as the ADR decides.

## Acceptance criteria

- [ ] Given an own script with `cd "$ROOT" && source lib/a.sh`, when the release deletes `lib/a.sh`,
      then `nuc upgrade` keeps it and lists the line.
- [ ] Given a `source` split by a line continuation, when the release deletes its file, then it is
      kept and listed.
- [ ] Given each form the ADR reads and each form it leaves, the heredoc and the string among them,
      when the release deletes its file, then a test pins what `nuc upgrade` does.

## Read first

- Touches: `src/upgrade.rs`, `src/bash.rs`, `tests/contract.rs`, `tests/support/upgrade.rs`
- ADRs: the successor of
  API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks) from ticket 01
- The hand-off of #253: b8412544, its *Doubts* and *Review*

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md
- docs/plan/nuc-0-16-1/07-upgrade-writes-the-pin-and-drops-dead-checks.md

## Mode

unattended once the batch of ADRs is accepted: the upgrade tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
