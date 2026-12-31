# Ticket: A drafted change of the specification

## What to build

A drafted change of `docs/SPECIFICATION.md` that the human lands or rejects:

- the additions to the Mission and the Vision that #300 proposes;
- #300's goals G-13 to G-16, as G-14 to G-17, since G-13 names `nuc setup`;
- the quality goals Q-13 to Q-15 as #300 words them;
- a restated Non-Goal "No rules in the tool": an `OPS-` ADR of nuc-tools may state a rule that
  binds only the template's repository.

The draft names each accepted ADR whose basis it moves. It gives the identifiers so that the tests
of tickets 04 to 07 can cite them once they land.

## Acceptance criteria

- [ ] Given the draft, when the human reads it, then it names each text, where it stands, and each
      accepted ADR whose basis it moves.
- [ ] Given the draft, when it renumbers #300's goals, then it lists the old and the new number of
      each.
- [ ] Given the human's answer, when it is to land, then the human lands it, and no test cites a
      goal before that.

## Read first

- Touches: `docs/SPECIFICATION.md` (the human's)
- Issue hivevm/nuc-tools#300, *Proposed goals for the specification of nuc-tools*.
- NUC-documents-are-fixed §2: only a human lands a change of the specification.
- *Goals*, *Quality Goals*, and *Non-Goals* of `docs/SPECIFICATION.md`, the form of a criterion.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's to change (NUC-documents-are-fixed §2).
