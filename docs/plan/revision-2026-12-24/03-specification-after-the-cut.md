# Ticket: The specification after the cut (draft for the human)

## What to build

A drafted change of `docs/SPECIFICATION.md`, which only the human lands
(NUC-documents-are-fixed §2):

- **Strategy** says the bash scripts stay in the template until `nuc` reaches parity with them,
  but for the shell lint. v0.15.0 removes `scripts/` whole, and `nuc` 0.12.0 leaves some of them
  unported: `red-commits` (API-sensors-ported-to-the-list), the sensor of the repository settings,
  and the map script of the normalization. The draft says what the strategy is from the cut on.
- **G-11** says `nuc gate` runs the list `nuc` carries for the release; it runs the list of the
  release the tree is read as, the latest at or before its own, and for `unreleased` the newest.
  The draft words it so, once ticket 01 has decided `unreleased`.

Proposed wording, for the human to change:

> Strategy: … the bash scripts stayed in the template up to v0.15.0, which ships the list `nuc`
> carries in their place; a script `nuc` does not port leaves with them, and a project that wants
> it keeps its copy.

> G-11: … it runs the list of the runner the tree ships, or the list `nuc` carries for the release
> the tree is read as.

The ADRs that cite these criteria stand as they are; none moves.

## Acceptance criteria

- [ ] Given the draft, when the human lands it, then `scripts/check-docs.sh` passes and no
      `Verifies:` marker cites a criterion that is gone.

## Read first

- Touches: `docs/SPECIFICATION.md`
- ADRs: NUC-documents-are-fixed, API-sensors-ported-to-the-list, API-gate-runs-runner-lists

## Blocked by

- docs/plan/revision-2026-12-24/01-one-reading-of-held-to-the-list.md (for G-11 alone)

## Mode

with the human: the specification is theirs.
