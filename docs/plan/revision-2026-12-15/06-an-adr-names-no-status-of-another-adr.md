# Ticket: A check fails where an ADR names the status of another ADR

## What to build

`scripts/check-adr-text.sh`, this project's own check of ADR text, also fails on each line a commit
adds to a project ADR that names another ADR by a status that still moves. Such a line holds
`proposed` or `accepted` in the same sentence as another ADR's identifier or link, as in "its
proposed successor SEC-gates-switch-per-check", or as a reference to a sibling, such as "the
proposed ADR". The finding names the commit, the file, the
line, and a key such as `[adr-text/status:named]`.

The check must catch the line in the commit that adds it, while the ADR is still proposed. Once
the ADR is accepted, its text changes only through a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6), and the same check refuses the correction. So a
stale status word stays until then.

The check passes on these:

- `superseded` and `rejected`: they are final, so a line that names them stays true;
- a status word inside an identifier, as in NUC-decisions-are-proposed-then-accepted;
- the ADR's own Status line;
- a line of a `NUC-` ADR, which the check leaves to `docs/adr/NUC.blobs` as it does today;
- lines already in the record: the check reads only the commits of the change.

The cases go into a table under `scripts/fixtures/` before the code, and
`scripts/test-check-adr-text.sh` reads it (`docs/CONVENTIONS.md`, *A check's cases are a table*).
The overview's *Gates* list of what `scripts/check-adr-text.sh` fails on gains the line.

Evidence: #142, the whole-branch review. Two ADRs of `nuc gate` called a sibling "proposed" after
it was accepted. After the citations moved by the map of an acceptance, one sentence named the
wrong ADR as the successor. The check of accepted ADR text refused the corrections. The backlog
entry `accepted-gate-adrs-carry-stale-text` carries them until the next normalization or a
successor. The lines still stand in SEC-gate-runs-declared-commands (clause 7 and *Out of scope*)
and in the *Context* of `API-gate-runs-check-all-list`.

The design revision of 2026-12-15 first wrote this as a convention entry. Its review, in the pull
request of that revision, found that a check can decide most of it: the status word next to
another ADR's identifier.
[`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) asks that a mistake a check
would have caught becomes a check, so the entry was dropped for this ticket.

## Acceptance criteria

- [ ] Given a commit that adds to a proposed ADR the line "its proposed successor" followed by a
  link to another ADR, when `scripts/check-adr-text.sh` runs on it, then it fails and names the
  commit, the file, the line, and the key.
- [ ] Given the same line with `accepted`, and a line that calls a sibling "the proposed ADR",
  when the check runs, then it fails on each.
- [ ] Given a line that names another ADR as `superseded` or `rejected`, a line that cites
  NUC-decisions-are-proposed-then-accepted, and an ADR's own Status line, when the check runs,
  then it passes on each.
- [ ] Given the cases above, when `scripts/test-check-adr-text.sh` runs, then it reads them from a
  table under `scripts/fixtures/` and each passes.
- [ ] Given every line of the project ADRs today, when the session runs the pattern over them,
  then the hand-off lists each match as a status of another ADR or as a false match.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes.

## Read first

- Touches: `scripts/check-adr-text.sh`, `scripts/test-check-adr-text.sh`, `scripts/fixtures/`,
  `docs/ARCHITECTURE.md` (*Gates*, the list of what `scripts/check-adr-text.sh` fails on)
- NUC-decisions-are-proposed-then-accepted §5, NUC-decisions-are-proposed-then-accepted §6,
  NUC-checks-are-bash
- `docs/CONVENTIONS.md`: *A check's cases are a table*, *A commit that restates accepted ADRs
  carries its map*
- The backlog entry `docs/backlog/accepted-gate-adrs-carry-stale-text.md`

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the words the check reads
are the human's to decide. The stop comes in two places:

- The pattern matches a line of the record that names no status of another ADR, and the session
  cannot tell it apart by its sentence. The session names the line and asks the human before it
  widens or narrows the pattern.
- The check would hold a commit with an `ADR map:` line, a normalization. The check skips such a
  commit today. The session asks the human whether the new part holds it.
