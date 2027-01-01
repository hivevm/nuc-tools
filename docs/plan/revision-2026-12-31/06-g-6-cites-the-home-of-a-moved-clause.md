# Ticket: G-6 names the home of a moved clause (draft for the human)

## What to build

G-6 of `docs/SPECIFICATION.md` reads, in its second sentence: "Where the tree's record holds the
successor of a `NUC-` ADR the output cites with a clause, the output cites the successor in its
place."

nuc 0.19.0 (#337) moved past that sentence. Under API-citations-name-homes-in-force, `nuc` cites
each `NUC-` clause by the ADR that holds it in template release v0.19.0, and its `OPS-` home where
the clause moved to this repository, clauses 1, 5, and 6. It moves no citation by the tree and
carries no table of successors, clauses 1 and 3. The first sentence of the draft this ticket held,
that the output cites the successor the tree's record holds, no longer holds.

A draft for the human, who lands it (NUC-documents-are-fixed §2):

> The output cites each `NUC-` clause by its home in force, as template releases from the floor on
> hold it: the `NUC-` ADR that holds the clause, or its home in nuc-tools where the clause moved
> there.

No accepted ADR moves: API-citations-name-homes-in-force decides the sentence.

## Acceptance criteria

- [ ] Given the human's decision, when the change lands, then G-6 says what the tests of
      API-citations-name-homes-in-force decide, or the human records why it stays.

## Read first

- Touches: `docs/SPECIFICATION.md`
- ADRs: API-citations-name-homes-in-force, NUC-documents-are-fixed.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the human changes the specification.
