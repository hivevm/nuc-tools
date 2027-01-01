# Ticket: The acceptances of 0.16.14, and Q-12

## What to build

The end of the feature pull request of `feat/nuc-0-16-14`, once tickets 02 to 06 have landed.

- **The acceptances.** The human accepts each successor of ticket 01 by an explicit instruction.
  Each acceptance flips its ADR and its predecessor in one change, as `propose-adr/supersede.md`
  says. The citations of each predecessor move to its successor by `nuc remap`, tests and sources
  included.
- **Q-12.** Q-12 cites API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves)
  twice. A commit of its own moves both citations to the remap successor. The human lands it
  (NUC-documents-are-fixed §2).
- **The architecture.** `docs/ARCHITECTURE.md` names the successors where it names their
  predecessors.

## Acceptance criteria

- [ ] Given each explicit acceptance, when its commit lands, then the successor reads accepted and
      its predecessor superseded, and the index agrees.
- [ ] Given the tree after the moves, when `nuc gate` runs, then it passes, and no `Verifies:`
      marker cites a predecessor.
- [ ] Given the drafted commit of the specification, when the human reads it, then it changes only
      the two citations of Q-12.
- [ ] Given the hand-off, when it is read, then it names each acceptance and the commit the human
      lands.

## Read first

- Touches: `docs/adr/` (the four successors, their predecessors, and the index), `src/`, `tests/`,
  `docs/ARCHITECTURE.md`, `docs/SPECIFICATION.md` (a draft commit only)
- `propose-adr/supersede.md`, section 3.
- Golden path: the acceptance (6129b9cb) and the commit of Q-12 (47b9657b) of
  API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves).

## Blocked by

- docs/plan/take-up-findings-v0-19-0/02-tracer-remap-leaves-a-missing-home.md
- docs/plan/take-up-findings-v0-19-0/03-remap-reads-the-sections-of-a-moved-adr.md
- docs/plan/take-up-findings-v0-19-0/04-two-passes-for-a-take-up.md
- docs/plan/take-up-findings-v0-19-0/06-upgrade-lists-the-named-paths.md

## Mode

with the human: only the human changes the status of an ADR
(NUC-decisions-are-proposed-then-accepted §5) and lands the specification.
