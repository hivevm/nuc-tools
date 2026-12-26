# Ticket: nuc branch ready refuses a hand-off without its five sections

## What to build

The part of `NUC-handoff-has-five-sections` that the template asks of `nuc` for v0.18.0 (#240):
`nuc branch ready` refuses a hand-off at the head of a branch that lacks one of its sections or
fields. The ticket builds against the text the template accepts, not the proposal on the branch
`docs/handoff-has-five-sections`, which can still change.

The ticket first proposes, through `propose-adr`, the ADR of this repository that the accepted text
needs. It changes what `nuc branch ready` refuses, against clause 8 of
API-command-line-and-check-keys and G-10, and names its first release. The ticket builds only after
the human's acceptance.

## Acceptance criteria

- [ ] Given a fixture hand-off with the five sections and the fields the accepted text names, when
      `nuc branch ready` runs, then it passes as today.
- [ ] Given a fixture hand-off without one section or field, when `nuc branch ready` runs, then it
      refuses with the key the ADR names and the missing part.
- [ ] Given a tree of a release before the one the ADR names as first, when `nuc branch ready` runs,
      then it decides as today.

## Read first

- Touches: `src/branch/ready.rs`, `src/branch/ready/tests.rs`, `src/shell/branch.rs`,
  `tests/contract.rule-keys`
- `NUC-handoff-has-five-sections` as the template accepts it, and API-command-line-and-check-keys
- The seam: the branch tests of `ready` on fixture hand-offs

## Blocked by

- docs/plan/nuc-0-16-0/08-labels-shell-mode-hooks-pin-and-nits.md

## Mode

with the human: it starts only once the template's maintainer accepts
`NUC-handoff-has-five-sections`, linked on #240, since the ticket builds against the accepted text.
The ADR is the human's to accept, and the session stops after the proposal until the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
