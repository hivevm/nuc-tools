# Ticket: nuc branch ready refuses a hand-off without its five sections

## What to build

The part of `NUC-handoff-has-five-sections` that the template asks of `nuc` for v0.18.0 (#240):
`nuc branch ready` refuses a hand-off at the head of a branch that lacks one of its five sections,
Summary, Related, Tests, Doubts, and Review, or that breaks their order. The template accepted the
ADR at its main on 2026-12-27 (44fab3e1), and the ticket builds against that text.

API-ready-checks-handoff-sections decides the check. It runs where the branch's head holds the
template's ADR and its `Status:` line names it accepted (🟢), after the check of the Measures line.
It refuses with exit 2, an empty standard output, and a line that opens with `nuc:` and ends in
`[branch/ready:sections]`. Clause 8 of API-command-line-remap-and-lanes names the refusal, and
API-branch-commands-check-the-handoff makes it the exception where `ready` leaves the bash. The
ticket builds once the human accepts the three.

The ticket also:

- adds `branch/ready:sections` to `tests/contract.rule-keys`, the first key of `nuc branch` there;
- gives `nuc explain branch/ready` a text that names the reason `sections`;
- moves the citations of API-branch-commands-keep-remote-hooks in `src/`, `tests/`, `README.md`,
  `docs/ARCHITECTURE.md`, and `docs/SPECIFICATION.md` to API-branch-commands-check-the-handoff, in
  the change that flips it.

## Acceptance criteria

- [ ] Given a fixture hand-off with the five sections in their order, when `nuc branch ready` runs,
      then it passes as today.
- [ ] Given a fixture hand-off without one section, with two of them swapped, or with `## Review`
      twice, when `nuc branch ready` runs, then it exits 2 with an empty standard output, and its
      line opens with `nuc:`, names the section, and ends in `[branch/ready:sections]`. `HEAD` is
      left as it was.
- [ ] Given a fixture hand-off with another heading after `Review`, when `nuc branch ready` runs,
      then it passes.
- [ ] Given a tree without `docs/adr/NUC-handoff-has-five-sections.md`, or with it proposed or
      superseded, when `nuc branch ready` runs, then it decides as today.
- [ ] Given `nuc explain branch/ready`, when it runs, then it exits 0 and names `sections`; the
      contract test of the keys finds `branch/ready:sections` in the list.

## Read first

- Touches: `src/branch/ready.rs`, `src/branch/ready/tests.rs`, `src/shell/branch.rs`,
  `src/shell/mod.rs`, `tests/contract.rs`, `tests/contract.rule-keys`
- `NUC-handoff-has-five-sections` at the template's main, API-ready-checks-handoff-sections,
  API-command-line-remap-and-lanes, and API-branch-commands-check-the-handoff
- The seam: the branch tests of `ready` on fixture hand-offs

## Blocked by

- docs/plan/nuc-0-16-0/14-nuc-remaps-adr-citations.md

## Mode

with the human: the ADRs are the human's to accept, and the ticket builds only once the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
