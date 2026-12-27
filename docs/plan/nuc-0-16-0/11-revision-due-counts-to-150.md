# Ticket: The revision-due sensor counts to 150

## What to build

The part of `NUC-template-work-is-paced` that the template asks of `nuc` for v0.18.0 (#240):
`nuc sense revision-due` reports a design revision due after 150 changes, on a tree of the release
the accepted text names. The ticket builds against the text the template accepts.

The ticket first proposes, through `propose-adr`, an ADR under DEV-checks-change-here-against-copies
with the sensor's name and its first release, since the change makes the sensor report otherwise
than the last bash. It builds only after the human's acceptance.

## Acceptance criteria

- [ ] Given a tree of the first release the ADR names, when `nuc sense revision-due` runs, then it
      reports the revision not due after 149 changes, and due after 150.
- [ ] Given a tree of an earlier release, when the sensor runs, then it reports as today.
- [ ] Given `nuc explain revision-due`, when it runs, then it names the count of each release.

## Read first

- Touches: `src/sense/revision_due.rs`, `src/placement.rs`, `tests/tables.cases`
- `NUC-template-work-is-paced` as the template accepts it, DEV-checks-change-here-against-copies,
  and
  API-sensors-ported-to-the-list
- The seam: the sensor's tests

## Blocked by

- docs/plan/nuc-0-16-0/10-changes-take-three-lanes.md

## Mode

with the human: it starts only once the template's maintainer accepts `NUC-template-work-is-paced`,
linked on #240, since the ticket builds against the accepted text. The ADR is the human's to accept,
and the session stops after the proposal until the human says "<ID> ist angenommen". After it, as
the other tickets: worked on feat/nuc-0-16-0, pushes as the human approves, the stop two red runs of
the gate on one cause.
