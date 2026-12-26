# Ticket: nuc branch ready reads the lane, and nuc.toml takes a [lanes] table

## What to build

The part of `NUC-changes-take-three-lanes` that the template asks of `nuc` for v0.18.0 (#240):

- `nuc.toml` takes a `[lanes]` table of routine and risky paths;
- `nuc branch ready` refuses a hand-off without its `Lane:` trailer, or with a lane below the one
  the paths of the branch call for.

The ticket builds against the text the template accepts, not the proposal. It first proposes,
through `propose-adr`, the ADRs of this repository that the accepted text needs: the table against
clause 1 of API-command-line-and-check-keys and API-toml-rules-and-hooks, and the refusal against
clause 8. It builds only after the human's acceptance.

## Acceptance criteria

- [ ] Given a `nuc.toml` with a `[lanes]` table, when any command reads it, then it reads; a
      `nuc.toml` without the table reads as today.
- [ ] Given a malformed `[lanes]` table, when `nuc check` runs, then it refuses with a
      `config/toml` key the ADR names.
- [ ] Given a branch that touches a risky path and a hand-off with `Lane: routine`, when
      `nuc branch ready` runs, then it refuses with the key the ADR names.
- [ ] Given a hand-off without a `Lane:` trailer on a release that asks for it, when
      `nuc branch ready` runs, then it refuses.

## Read first

- Touches: `src/config.rs`, `src/branch/ready.rs`, `src/branch/ready/tests.rs`,
  `src/shell/branch.rs`, `tests/contract.rule-keys`
- `NUC-changes-take-three-lanes` as the template accepts it, API-command-line-and-check-keys,
  API-toml-rules-and-hooks, and API-toml-refusals-keyed
- The seam: the configuration's tests and the branch tests of `ready`

## Blocked by

- docs/plan/nuc-0-16-0/09-handoff-has-five-sections.md

## Mode

with the human: it starts only once the template's maintainer accepts
`NUC-changes-take-three-lanes`, linked on #240, since the ticket builds against the accepted text.
The ADRs are the human's to accept, and the session stops after the proposal until the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
