# Ticket: nuc branch ready refuses a hand-off without its five sections

## What to build

The part of `NUC-handoff-has-five-sections` that the template asks of `nuc` for v0.18.0 (#240):
`nuc branch ready` refuses a hand-off at the head of a branch that lacks one of its five sections,
Summary, Related, Tests, Doubts, and Review, or that breaks their order. The template accepted the
ADR at its main on 2026-12-27 (44fab3e1), and the ticket builds against that text.

API-ready-checks-handoff-sections decides the check: it runs where the branch's record holds the
template's ADR as accepted, after the check of the Measures line, and refuses with exit 1, an
empty standard output, no key, and a line that opens with `ready:`. Clause 8 of
API-command-line-remap-and-lanes names the refusal. The ticket builds once the human accepts both.

## Acceptance criteria

- [ ] Given a fixture hand-off with the five sections in their order, when `nuc branch ready` runs,
      then it passes as today.
- [ ] Given a fixture hand-off without one section, or with two of them swapped, when
      `nuc branch ready` runs, then it exits 1 with an empty standard output and no key, and its
      line opens with `ready:` and names the section.
- [ ] Given a tree whose record lacks `docs/adr/NUC-handoff-has-five-sections.md` as accepted, when
      `nuc branch ready` runs, then it decides as today.

## Read first

- Touches: `src/branch/ready.rs`, `src/branch/ready/tests.rs`, `src/shell/branch.rs`
- `NUC-handoff-has-five-sections` at the template's main, API-ready-checks-handoff-sections, and
  API-command-line-remap-and-lanes
- The seam: the branch tests of `ready` on fixture hand-offs

## Blocked by

- docs/plan/nuc-0-16-0/14-nuc-remaps-adr-citations.md

## Mode

with the human: the ADRs are the human's to accept, and the ticket builds only once the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
