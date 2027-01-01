# Ticket: Drop G-16 now that the cut is done (specification change)

## What to build

G-16 says of itself: "*(Guards the cut; may be dropped once it decides nothing.)*" The cut rode
template release v0.19.0 (2026-12-31). The clauses that bind only the template's repository left
the `NUC-` ADRs then, and their homes are the `OPS-` ADRs of this repository. Since then:

- no test and no check decides G-16, and `nuc check` lists it as a criterion without a test;
- no ADR cites it; only `docs/plan/template-governance/spec.md` did, which its design revision
  deleted;
- OPS-nuc-tools-governs-the-template keeps what is the template's own in this repository, which
  is what G-16 guarded.

The design revision of template-governance proposes to drop it, by the reverse of
NUC-design-is-revised §7. The drafted change:

- delete the item of G-16 from *Goals* in `docs/SPECIFICATION.md`. The other goals keep their
  identifiers.

The human may instead keep it as the guard of every later release. Then the draft is to strike its
last sentence, and ticket 22 adds a step for it to the procedure of a release.

The specification is the human's (NUC-documents-are-fixed §2). This ticket lands only the text the
human gives.

## Acceptance criteria

- [ ] Given the human's answer, when the change lands, then `docs/SPECIFICATION.md` holds G-16 as
      the human decided, and `nuc gate` passes.
- [ ] Given G-16 dropped, when `nuc check` runs, then it lists G-16 no longer among the criteria
      without a test.

## Read first

- Touches: `docs/SPECIFICATION.md` (*Goals*)
- ADRs: NUC-documents-are-fixed §2, NUC-design-is-revised §7, OPS-nuc-tools-governs-the-template.

## Blocked by

- None (can start immediately)

## Mode

with the human: a change of the specification, which the human decides and lands.
