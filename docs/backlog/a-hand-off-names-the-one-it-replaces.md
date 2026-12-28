# A later hand-off could name the one it replaces

Observed: on 2026-12-28, when the spec `session-costs` left it out of scope, and kept here when the
design revision of that day closed the spec. #266 asks, in its last paragraph, that a hand-off
written after an earlier one on the same branch name it, so that `nuc sense review-binding` and
`nuc branch ready` read the newest alone. `nuc branch handoff`
(API-branch-handoff-fills-measures) writes a new hand-off commit on top of the old, and both readers
find the newest by its trailers commit by commit.

The fix: a choice for the maintainer once a branch shows the cost again; it changes what `ready` and
a ported sensor read, and so asks for an ADR.
