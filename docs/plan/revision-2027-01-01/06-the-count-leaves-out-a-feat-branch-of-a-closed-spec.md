# Ticket: The revision count leaves out the changes a `feat/` branch landed for a closed spec

## What to build

`nuc sense revision-due` leaves out a change that a closed spec covers. It knows such a change by
three marks: the ticket files it deletes, the merge of a branch `ticket/<spec>/…`, and a message
such as `ticket 03 of <spec>`.

The tickets of take-up-findings-v0-19-0 gathered on `feat/nuc-0-16-14` (#324). Of its 23 commits
that touch a path outside `docs/`, one (acda3d3f) names its ticket in that form. The ticket files
went in commits of `docs/plan/` alone, and the branch is no `ticket/` branch. The other change the
close left out is 4ea3d371 of #329, whose message names ticket 12. So the commit that closes the
spec moved the count from 106 to 104 of 150. 22 changes of #324 that this revision surveyed still
count, and the next revision comes due that much early. The release chain's 5b6d23f8 and 80085f2f
(tickets 10 and 11) still count too, since their branches delete no ticket file and their messages
name no ticket. The session names what the chosen way does with them.

Step 7 of *Integration branches* in `CONTRIBUTING.md` asks each topic's message to name its tickets
in that form. The branch merged without that rebuild. No check held it.

Have one of these hold it. The human chooses:

- `nuc sense revision-due` leaves out each change of a merge whose branch deletes a ticket file of
  the closed spec, as it leaves out a merge of a `ticket/` branch;
- `nuc branch ready` refuses a `feat/` branch that deletes a ticket file where a commit outside
  `docs/` names no ticket in the form.

The first reads what landed and needs no rebuild. The second holds the form that step 7 asks for.
Either changes what the sensor or the command decides, so an ADR of this repository decides it
first.

## Acceptance criteria

- [ ] Given a `feat/` branch merged into `main` whose commits delete the ticket files of a spec and
      name no ticket, and a later commit that deletes the spec's `spec.md`, when
      `nuc sense revision-due` runs under the first choice, then none of the branch's changes
      counts.
- [ ] Given the same branch before its merge, when `nuc branch ready` runs under the second choice,
      then it refuses, and it names each commit without a ticket.
- [ ] Given the change, when it lands, then an accepted ADR of this repository decides it, and the
      tests of the sensor or the command hold the case.

## Read first

- Touches: `src/sense/revision_due.rs`, `src/shell/sense.rs`, `tests/contract.rs`; or
  `src/branch/ready.rs` and `src/shell/branch.rs` for the second choice
- ADRs: NUC-design-is-revised §4, API-sensors-ported-pass-take-ups, NUC-main-only-via-pr §5.
- `CONTRIBUTING.md`, *Integration branches*, step 7.
- Skill: `propose-adr` for the ADR.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human chooses between the two, and the change needs an ADR.
