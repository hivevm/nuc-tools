# Ticket: G-15 names the steps the notes of a release keep

## What to build

A drafted change of the specification. The specification is the human's
(NUC-documents-are-fixed §2), so this ticket drafts the commit, and the human lands it.

G-15 reads: "When `nuc upgrade` runs on a twin of a derived project, the tree passes `nuc gate`
once the project has done the judgments `nuc upgrade` lists, and the release notes name no step
beyond them."

The work of take-up-findings-v0-19-0 moved past that text:

- The spec served G-15 with a qualification of its own: "the notes name no step beyond them but
  the rebuild".
- Its decision 3 names the rebuild of the Dev Container as the one way to the new `nuc`. The
  notes of v0.20.0 raise the `minimum`, the Feature lock, and the Action pin before
  `nuc upgrade`, then rebuild.
- Its decision 8 leaves the stale comment above the dropped tables of hivevm/nuc#214 as hand work.
  The notes of v0.20.0 name it.
- The hand-off of the release, hivevm/nuc#229, says "the notes name each step beyond the
  judgments".

The draft keeps the criterion measurable and names what the notes may keep:

> 15. **G-15** — When `nuc upgrade` runs on a twin of a derived project, the tree passes
>     `nuc gate` once the project has done the judgments `nuc upgrade` lists. The release notes name
>     no step beyond them, but the update of `nuc` of G-14 and the hand work an accepted ADR of
>     this repository names.

The human may choose the other way instead: keep G-15 and make each such step a judgment of
`nuc upgrade`. That way needs an ADR for the stale comment, against decision 8.

## Acceptance criteria

- [ ] Given the human's choice, when the commit lands, then G-15 says what the notes of v0.20.0
      do. Under the other way, an ADR makes the stale comment a judgment, and G-15 still names
      the update of `nuc` of G-14 as the one step the notes keep.
- [ ] Given the commit, when `nuc gate` runs from the repository root, then it passes. No
      `Verifies:` marker cites G-15 today, so no test moves.

## Read first

- Touches: `docs/SPECIFICATION.md`
- ADRs: NUC-documents-are-fixed, API-upgrade-names-what-it-leaves,
  OPS-template-cuts-its-releases.

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's.
