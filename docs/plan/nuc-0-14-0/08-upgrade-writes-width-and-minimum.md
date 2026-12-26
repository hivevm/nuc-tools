# Ticket: `nuc upgrade` writes within the width and raises `minimum`

## What to build

Two fixes of `nuc upgrade` across the cut:

- It writes no comment above a table it moved. It wraps the comment above the lines it left, which
  names the runner, at 100 columns. A line it left keeps its own text behind `# `.
- It raises the `minimum` of `nuc.toml` to the oldest `nuc` that reads what the take-up wrote.
  That means at least the minimum of the list of the new release, and 0.13.0 where it writes
  `not_gates`. It names the raise in its output, and never lowers a `minimum`.

The branch deletes the backlog entries upgrade-writes-comments-past-the-width and
upgrade-raises-no-minimum.

## Acceptance criteria

- [ ] Given a take-up of v0.15.0 that moves tables and leaves lines, when `nuc upgrade` runs,
      then no comment line it wrote is longer than 100 columns, and no moved table has a comment
      above it.
- [ ] Given `minimum = "0.11.0"` and a take-up that writes `not_gates`, when it runs, then
      `minimum` reads 0.13.0, and the output names the raise.
- [ ] Given `minimum = "0.14.0"`, when it runs, then `minimum` stays 0.14.0.
- [ ] Given the replay of this repository's take-up, when its test runs, then it differs only by
      these two fixes.

## Read first

- Touches: `src/upgrade.rs`, `src/upgrade/across.rs`, `src/upgrade/across/`,
  `docs/backlog/upgrade-writes-comments-past-the-width.md`,
  `docs/backlog/upgrade-raises-no-minimum.md`
- API-upgrade-across-the-cut (the Writing clause, and its follow-up of the minimum)
- The seam: the upgrade module's tests

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause, or a change the replay shows beyond the two fixes.
