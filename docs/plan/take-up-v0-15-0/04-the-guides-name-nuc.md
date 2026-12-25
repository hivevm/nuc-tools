# Ticket: the project's guides name nuc

## What to build

The project's own text names the commands in place of the runner and the template's scripts:
the contributing guide's own parts, the architecture overview, the conventions, the comments of
the workflows and of the own scripts, and the README's layout lines of the project's own
directories. Text the template ships and still names its scripts stays as the release has it,
until v0.15.1. The findings of the take-up about `nuc upgrade` go to the backlog as entries for
nuc 0.14.0, each with the step it concerns.

## Acceptance criteria

- [ ] Given the project's own text, when it is searched for the runner and the template's scripts,
      then each hit is text the template ships, history, or a fixture, and the hand-off says which.
- [ ] Given the findings of ticket 02, when the backlog is listed, then each finding about
      `nuc upgrade` is one entry.
- [ ] Given the branch, when `nuc gate` runs, then it passes.

## Read first

- Touches: `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`, `docs/CONVENTIONS.md`, `README.md`,
  `.github/workflows/`, `scripts/`, `docs/backlog/`
- The hand-off of ticket 02, its findings.
- The release notes of template v0.15.0, step 5 and *What leaves without a successor*.

## Blocked by

- docs/plan/take-up-v0-15-0/02-tracer-the-gate-is-nuc.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: text whose owner is
unclear, the template or the project, goes to the human rather than being rewritten.
