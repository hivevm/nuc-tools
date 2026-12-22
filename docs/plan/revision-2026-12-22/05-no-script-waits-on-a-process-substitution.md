# Ticket: No script of this project waits on a process substitution

## What to build

A check of this project's own scripts fails on a `wait` for the pid of a process substitution,
`$!` after `<(…)`, and names the line. The convention *A script reads a process's exit status
from its output* of `docs/CONVENTIONS.md` states the rule; the check decides it. It is this
project's own, since `scripts/check-shell.sh` is the template's.

Evidence: 621ee462. bash 5.2 answered such a wait with -1 now and then, the likely cause of the red
run 50523858349 of CI on `main`.

Once the check lands, the convention of `docs/CONVENTIONS.md` that states its rule goes in the
same change, since the conventions hold only what no check decides.

## Acceptance criteria

- [ ] Given a script under `scripts/` that waits for `$!` after a process substitution, when the
  check runs, then it fails with the file and the line.
- [ ] Given this repository's scripts, when the check runs, then it passes.
- [ ] Given the template's scripts by `scripts/template.blobs`, when the check runs, then it leaves
  them out while unchanged, as `scripts/check-comment-width.sh` does.

## Read first

- Touches: a new `scripts/check-*.sh` and its self-test, `scripts/check-all.sh`,
  `docs/ARCHITECTURE.md` (*Gates*)
- `scripts/check-comment-width.sh`, the golden path of a check of this project's own

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a case the check
cannot tell apart without parsing bash.
