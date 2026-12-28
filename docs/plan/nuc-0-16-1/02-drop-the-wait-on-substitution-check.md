# Ticket: Drop the check that no script waits on a process substitution

## What to build

Milestone 0.16.1. This was ticket 05 of the revision of 2026-12-28.

`scripts/check-wait-on-substitution.sh` and its self-test run as two declared checks. They came with
a0c02629 on 2026-12-22, after a red run of the parity harness, whose `wait` on the `$!` of a `<(…)`
bash 5.2 answered with -1 under load; the same commit replaced the convention of
`docs/CONVENTIONS.md` with the check. The harness is gone since 5184be6e. Since then:

- no own script waits on the `$!` of a process substitution; the one `wait "$!"`, in
  `scripts/sensor-surviving-mutants.sh`, waits on a background job;
- no commit, review, or red run named the check;
- no ADR and no criterion cites it.

It prevented nothing (NUC-design-is-revised §7). Delete both scripts, their fixture table, their two
`[[check]]` tables, and the line of the architecture overview that names the check. The check is the
one reader of `scripts/lib/template-blobs.sh` and of the list `scripts/template.blobs`, which every
take-up writes anew; `comments/width` holds the template's files all the same. So the library and
the list go too, with the line of the layout in `CONTRIBUTING.md` that names them. The hand-off says
whether the convention of `docs/CONVENTIONS.md` returns.

## Acceptance criteria

- [ ] Given the change, when `nuc gate` runs, then it passes without the two checks, and
      `github/check-lists` and `checks/declared` report nothing.
- [ ] Given the tree, when `git grep` looks for `template-blobs` and `wait-on-substitution`, then
      only history names them.
- [ ] Given the hand-off, when it is read, then it says whether the convention a0c02629 replaced
      returns to `docs/CONVENTIONS.md`, and why.

## Read first

- Touches: `scripts/check-wait-on-substitution.sh`, `scripts/test-check-wait-on-substitution.sh`,
  `scripts/fixtures/check-wait-on-substitution.txt`, `scripts/lib/template-blobs.sh`,
  `scripts/template.blobs`, `nuc.toml`, `docs/ARCHITECTURE.md`, `CONTRIBUTING.md`,
  `docs/CONVENTIONS.md` (to read)
- Commit: a0c02629

## Blocked by

- None (can start immediately)

## Mode

unattended: no ADR decides it, the maintainer chose to drop it on 2026-12-28, the change deletes
files and table entries only, `nuc gate` decides it, and the stop is a gate that stays red in two
attempts on one cause.
