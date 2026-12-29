# Ticket: G-6 names the ADR a citation leads to (a draft for the human)

## What to build

The spec take-up-v0-18-0 named G-6 as served: "the citations in `nuc`'s messages name the ADR the
tree holds". G-6 says that a failed check names a stable rule ID and its location, and that `nuc
explain <id>` gives the reason. It says nothing of the ADR a message cites. Since
API-own-citations-follow-the-successor, the tests decide more than the criterion states: a
citation of `nuc`'s own names the successor where the tree holds its file and the old ADR where it
does not (`a_finding_cites_the_successor_whose_file_the_tree_holds`, the unit tests of `explain`).
The work moved past the criterion.

Draft change of G-6, for the human to land or decline (NUC-documents-are-fixed §2):

> 6. **G-6** — When a check fails, its output names a stable rule ID and its location, `file:line`,
>    the ref a hook guards, or the commit a pull request carries, and `nuc explain <id>` gives the
>    reason. Each ADR the output cites with a clause is one the tree's record holds: the successor
>    the record holds in place of the ADR it supersedes.

The change moves no accepted ADR: API-own-citations-follow-the-successor decides the behaviour
already, and its tests would cite G-6 beside it.

## Acceptance criteria

- [ ] Given the draft, when the human lands it or declines it, then this ticket is deleted in that
      change, and a landed G-6 is cited by
      `a_finding_cites_the_successor_whose_file_the_tree_holds`.

## Read first

- Touches: `docs/SPECIFICATION.md` (the human's), `tests/contract.rs`
- ADRs: API-own-citations-follow-the-successor, NUC-documents-are-fixed §2.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's.
