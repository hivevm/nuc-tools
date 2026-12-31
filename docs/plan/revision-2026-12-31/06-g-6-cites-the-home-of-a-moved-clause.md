# Ticket: G-6 names the home of a moved clause (draft for the human)

## What to build

G-6 of `docs/SPECIFICATION.md` reads, in its second sentence: "Where the tree's record holds the
successor of a `NUC-` ADR the output cites with a clause, the output cites the successor in its
place."

Since 0.16.10, `nuc` also cites the `OPS-` home of a moved clause where the tree's `NUC-` ADR no
longer holds that clause (API-citations-name-the-clause-home §4, §6). Since 0.16.11, `nuc budget
--lower` does so too, on the template's tree of v0.19.0 (ticket 03 of take-up-v0-19-0). That home
stands in this repository, not in the tree. The work moved past the criterion.

A draft for the human, who lands it (NUC-documents-are-fixed §2):

> Where the tree's record holds the successor of a `NUC-` ADR the output cites with a clause, the
> output cites the successor in its place. Where the tree's `NUC-` ADR no longer holds a clause the
> output cites, the output cites the clause's home in nuc-tools.

No accepted ADR moves: API-citations-name-the-clause-home already decides the second sentence.

## Acceptance criteria

- [ ] Given the human's decision, when the change lands, then G-6 says what the tests of
      API-citations-name-the-clause-home decide, or the human records why it stays.

## Read first

- Touches: `docs/SPECIFICATION.md`
- ADRs: API-citations-name-the-clause-home, NUC-documents-are-fixed.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the human changes the specification.
