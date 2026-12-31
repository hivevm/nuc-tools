# Ticket: The merge driver of the ADR index keeps one row per ADR

## What to build

`nuc hook merge-adr-index` takes the union of both sides' lines where the prose merges on its own,
as the template's bash driver did (`src/shell/hook.rs`, `merge_sides`). A row whose status changed
on one side is then a second line, not a changed one.

On 2026-12-31 a rebase of `feat/nuc-0-16-12` onto `feat/nuc-0-16-11` replayed the commits that
proposed three ADRs onto the commit that accepted them. The driver kept both rows of each: the
proposed row beside the accepted one. The rebased commit, never pushed and kept only in the reflog
of the clone that worked 0.16.12, held three rows twice: those of the two ADRs it proposed and
that of the ADR they supersede, whose status had flipped. `docs/adr-index` failed, and the rebase
was redone by hand. The sessions of that day counted three such rebases. Only this one could be
confirmed.

Have the driver merge the rows of one ADR into one row where one side changed only the row's
status or text and the other side added or kept it. A conflict it cannot decide stays a conflict,
written as git writes one.

An ADR of this repository decides the change first. The driver changes what the last bash decides
(DEV-checks-change-here-against-copies §2), and API-pre-push-names-uncommitted-paths decides how it
merges.

## Acceptance criteria

- [ ] Given an ADR is proposed on the base, accepted on ours, and the propose commit is replayed as
      theirs, when the driver merges the index, then the result holds one row of that ADR, the
      accepted one, and exits 0.
- [ ] Given both sides add different rows, when the driver merges, then it keeps both, as today.
- [ ] Given both sides change the same row differently, when the driver merges, then it exits 1
      with a conflict, as today.
- [ ] Given the change, when it lands, then an ADR of this repository decides it, and the release
      notes name it.

## Read first

- Touches: `src/shell/hook.rs`, `src/hook.rs`, `tests/hooks.rs`
- ADRs: API-pre-push-names-uncommitted-paths, API-index-driver-is-nuc,
  SEC-branch-driver-and-identity, DEV-checks-change-here-against-copies,
  NUC-hooks-and-index-run-nuc.
- Skill: `propose-adr` for the ADR.

## Blocked by

- None (can start immediately)

## Mode

with the human: the change needs an ADR, which only the human accepts.
