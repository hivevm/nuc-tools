# Ticket: nuc branch ready reads the lane, and nuc.toml takes a [lanes] table

## What to build

The part of `NUC-changes-take-three-lanes` that the template asks of `nuc` for v0.18.0 (#240):

- `nuc.toml` takes a `[lanes]` table of routine and risky paths;
- `nuc branch ready` refuses a hand-off without its `Lane:` trailer, or with a lane below the one
  the paths of the branch call for.

The template accepted the ADR at its main on 2026-12-27 (44fab3e1), and the ticket builds against
that text. Clause 10 of API-command-line-remap-and-lanes decides the table: the keys `routine` and
`risky`, each an array of git pathspecs. API-ready-checks-the-lane decides the check: it runs where
the branch's record holds the template's ADR as accepted, after the check of the sections, and
refuses with exit 1 and no key, as clause 8 of API-command-line-remap-and-lanes names. The ticket
builds once the human accepts both.

## Acceptance criteria

- [ ] Given a `nuc.toml` with a `[lanes]` table, when any command reads it, then it reads; a
      `nuc.toml` without the table reads as today.
- [ ] Given a malformed `[lanes]` table, when `nuc check` runs, then it refuses with
      `[config/toml:unreadable]` and names the table and the key.
- [ ] Given a branch that touches a risky path and a hand-off with `Lane: routine`, when
      `nuc branch ready` runs, then it exits 1 with no key and names the path.
- [ ] Given a hand-off without a `Lane:` trailer on a tree whose record holds the template's ADR as
      accepted, when `nuc branch ready` runs, then it exits 1; on a tree without it, it passes as
      today.

## Read first

- Touches: `src/config.rs`, `src/branch/ready.rs`, `src/branch/ready/tests.rs`,
  `src/shell/branch.rs`, `tests/contract.rs`
- `NUC-changes-take-three-lanes` at the template's main, API-ready-checks-the-lane,
  API-command-line-remap-and-lanes, and API-toml-refusals-keyed
- The seam: the configuration's tests and the branch tests of `ready`

## Blocked by

- docs/plan/nuc-0-16-0/09-handoff-has-five-sections.md

## Mode

with the human: the ADRs are the human's to accept, and the ticket builds only once the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
