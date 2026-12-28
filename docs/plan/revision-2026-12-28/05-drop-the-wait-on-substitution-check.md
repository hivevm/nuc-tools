# Ticket: Drop the check that no script waits on a process substitution

## What to build

`scripts/check-wait-on-substitution.sh` (100 lines) and its self-test
`scripts/test-check-wait-on-substitution.sh` (109 lines) run as two declared checks of `nuc.toml`.
They came with a0c02629 on 2026-12-22, after a red run on `main` in the parity harness, whose
`wait` on the `$!` of a `<(…)` bash 5.2 answered with -1 under load; the same commit replaced the
convention of `docs/CONVENTIONS.md` with the check. The harness is gone since 5184be6e. Since the
last revision:

- no own script waits on the `$!` of a process substitution; the one `wait "$!"`
  (`scripts/sensor-surviving-mutants.sh`) waits on a background job;
- no commit, review, or red run named the check;
- no ADR and no criterion cites it.

It prevented nothing (NUC-design-is-revised §7). Delete both scripts, their fixture table
`scripts/fixtures/check-wait-on-substitution.txt`, their two `[[check]]` tables, and the line of
`docs/ARCHITECTURE.md` that names the check. The check is the one reader of
`scripts/lib/template-blobs.sh` and of the list `scripts/template.blobs` it reads, which every
take-up writes anew; `comments/width` of `nuc` holds the template's files all the same. So the
library and the list go too, with the line of the layout in `CONTRIBUTING.md` that names them. The
human decides.

## Acceptance criteria

- [ ] Given the human's choice to drop, when the change lands, then `nuc gate` passes without the
      two checks and `github/check-lists` and `checks/declared` report nothing.
- [ ] Given the human's choice to keep, when the ticket closes, then the hand-off says why.

## Read first

- Touches: `scripts/check-wait-on-substitution.sh`, `scripts/test-check-wait-on-substitution.sh`,
  `scripts/fixtures/check-wait-on-substitution.txt`, `scripts/lib/template-blobs.sh`,
  `scripts/template.blobs`, `nuc.toml`, `docs/ARCHITECTURE.md`, `CONTRIBUTING.md`

## Blocked by

- None (can start immediately)

## Mode

with the human: they decide whether to drop the check (NUC-design-is-revised §7).
