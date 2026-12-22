# Ticket: Drop the examples before the floor from a convention

## What to build

The convention *A fixture named for a template release holds what its tag holds* of
`docs/CONVENTIONS.md` gives as examples a bound such as v0.9.0 and `nuc.toml` before v0.12.0.
Since the floor of v0.14.2 (#184), `nuc` decides no release before v0.14.2, and the examples
prevented nothing since the last revision. The rule stays, as long as the corpus pins a fixture of
an older release; the examples go, or name a release at or after the floor.

This is the revision's proposal of a rule to drop (NUC-design-is-revised §7). No other rule, check,
or skill step of this project's own qualifies: the reviews of the release pull requests found
faults each time, and the mutants sensor caught two gaps in #191. Since the last revision, the
rules of `AGENTS.md`, `CONTRIBUTING.md`, the record's mechanics, and the skills changed by the
take-ups of the template, which the project carries unchanged, and otherwise only by the citations
an acceptance moves.
The examples are not a rule; the revision found none of its own to drop, and names them as the
nearest.

## Acceptance criteria

- [ ] Given the convention after the change, when a reader reads it, then it names no release
  before the floor as its example, or the human kept it with a reason.

## Read first

- Touches: `docs/CONVENTIONS.md`

## Blocked by

- None (can start immediately)

## Mode

with the human: the human decides what is dropped (NUC-design-is-revised §7).
