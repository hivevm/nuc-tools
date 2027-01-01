# API-revision-due-reads-ticket-merges: `nuc sense revision-due` leaves out each change of a merge on `HEAD`'s first-parent line whose branch deletes a ticket file of the closed spec

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `revision-due` of `nuc sense`, in `src/sense/revision_due.rs`, which changes a closed spec covers, and its tests in `tests/contract.rs`
- **Extends:** [NUC-design-is-revised §4](NUC-design-is-revised.md)

## Context

NUC-design-is-revised §4 leaves out of the count each change that a closed spec covers. It lets
`nuc sense revision-due` decide which changes a spec covers, and the tests of `nuc-tools` hold the
cases. The sensor knows such a change by the marks the last bash read:

- it deletes a file under `docs/plan/<spec>/`;
- the merge of a branch `ticket/<spec>/…` brings it in;
- its message names a ticket of the spec, such as `ticket 03 of <spec>`, or the spec;
- the closing merge brings it in, unless that merge is one of a `feat/` branch.

The tickets of the spec `take-up-findings-v0-19-0` gathered on the branch `feat/nuc-0-16-14`
(#324). Of its 23 commits that touch a path outside `docs/`, one names its ticket in that form:
acda3d3f. The ticket files went in commits of `docs/plan/` alone. The branch is no `ticket/`
branch. The only other change the spec left out is 4ea3d371 of #329, whose message names ticket 12.
So the commit that closed the spec moved the count from 106 to 104 of 150. The other 22 changes of
#324 still count, though the revision of the spec surveyed them. The next revision comes due that
much early.

Step 7 of *Integration branches* in `CONTRIBUTING.md` asks each topic's message to name its
tickets in that form. The branch merged without that rebuild, and no check held it.

Ticket 06 of the design revision of 2027-01-01 offered two ways:

- the sensor reads what landed: each change of a merge whose branch deletes a ticket file of the
  closed spec;
- `nuc branch ready` refuses a `feat/` branch that deletes a ticket file where a commit outside
  `docs/` names no ticket in the form.

The maintainer chose the first on 2027-01-01. It needs no rebuild of a branch that already
merged.

The release chain of that spec landed 5b6d23f8 and 80085f2f, for tickets 10 and 11. Their branches
delete no ticket file, and their messages name no ticket. So both still count under this ADR. The
maintainer accepts that. Such a branch carries the release of `nuc`, whose tickets the spec's
revision does not survey as code.

The last bash counted such a branch's changes. DEV-checks-change-here-against-copies §2 asks an
ADR of this repository for a sensor that decides otherwise. No copied table of the last bash holds
`revision-due`, so no case of the copies moves. The item *Standard output* of the sensors' record
keeps each report byte for byte as the bash's. Its successor API-sensors-revision-due-departs names
this departure there.

## Decision

We will leave out of the count of `nuc sense revision-due` each change of a merge whose branch
deletes a ticket file of the closed spec.

1. **A ticket file.** A ticket file of a spec is a file under `docs/plan/<spec>/` other than its
   `spec.md`.
2. **The merges read.** For each closed spec, the sensor reads each merge commit of the spec's
   span that stands on `HEAD`'s first-parent line.
   - The span is the range the sensor already reads for the spec. It starts after the commit that
     set the date of the line. It ends at the oldest commit of `HEAD`'s first-parent line that
     holds the closing commit.
   - The branch of such a merge is the range `<merge>^1..<merge>`.
3. **What the spec covers.** Where a commit of that range deletes a ticket file of the spec, the
   spec covers each commit of the range.
   - The spec covers no commit of the range that another reading gives to another spec, as the
     closing merge already has it.
   - Such a commit deletes a file under `docs/plan/<other>/`, or the merge of a branch
     `ticket/<other>/` brings it in, or its message names `<other>`.
4. **Every branch name.** The rule holds for a merge of a branch of any name, `feat/` among them.
5. **The other readings.** Every other reading stays as it stands. A merge whose branch deletes no
   ticket file of the spec leaves out only what another reading leaves out.
6. **The release.** The change decides every tree `nuc` decides, from `nuc` 0.19.1 on.

**Out of scope:**

- a branch that lands on `main` without a merge commit, by a squash or a rebase;
- a merge off `HEAD`'s first-parent line, such as one of `main` into a topic branch;
- the wording of the report, which does not change;
- the duty of step 7 of *Integration branches* to name the tickets, which no check holds.

## Latitude

None.

## Alternatives considered

- **`nuc branch ready` refuses a `feat/` branch that deletes a ticket file, where a commit outside
  `docs/` names no ticket** — it holds the form that step 7 asks for, and the sensor stays as the
  bash. But it needs a rebuild of each such branch before its merge. It reads nothing of a branch
  that already merged, such as `feat/nuc-0-16-14`.
- **Every merge on the first-parent line, of any branch, that the spec's span holds** — no mark
  needed. But a branch of the release chain or of another topic would leave out changes that no
  revision surveyed.
- **Every merge of the span, the first-parent line aside** — as the reading of a `ticket/` merge
  has it. But a merge of `main` into a topic branch brings in the commits of `main`, and a deleted
  ticket file among them would leave all of them out.
- **A ticket file as any file under `docs/plan/<spec>/`, `spec.md` among them** — one path test.
  But a `feat/` branch that closes the spec would then give the spec every change of the branch.
  The closing merge reads such a branch otherwise, since it carries topics of no spec too.
- **The spec takes every commit of the range, those of other specs too** — simpler. But a commit
  that another open spec's ticket lands would leave the count before that spec's revision.
- **No change, the duty of step 7 alone** — what the record had. #324 shows that the duty failed
  once and no check saw it.

## Sources / Prior art

- Ticket 06 of the design revision of 2027-01-01, and the maintainer's answer of that day.
- #324 on `feat/nuc-0-16-14`, acda3d3f, 4ea3d371 of #329, 5b6d23f8, and 80085f2f.
- `CONTRIBUTING.md`, *Integration branches*, step 7.
- NUC-design-is-revised §4, and DEV-checks-change-here-against-copies §2.
- `src/sense/revision_due.rs`, which reads the closing merge and the other readings.

## Consequences

- Positive: a spec whose tickets gathered on a `feat/` branch leaves out the changes of that branch,
  though no message names a ticket. The count comes due when the changes its revisions did not
  survey reach the number.
- Positive: nothing changes for a branch already rebuilt as step 7 asks.
- Negative: a `feat/` branch carries topics of no spec too. Where it deletes a ticket file, the
  count leaves out those topics as well.
- Negative: the report of `revision-due` departs from the last bash's on such a history.
- Negative: the sensor asks git for the commits of each merge of the span on the first-parent line,
  where the spec has a deleted ticket file there. A long span reads more.
- Follow-ups: the release notes of `nuc` 0.19.1 name this ADR and the sensor, as
  DEV-checks-change-here-against-copies §4 asks.

## Enforcement

`tests/contract.rs` must cite this ADR in the test
`revision_due_leaves_out_a_merge_that_deletes_a_ticket_file`. It must check the following:

- A `feat/` branch merged into `main` deletes the ticket files of a spec, and no message names a
  ticket. A later commit on `main` deletes the spec's `spec.md`. None of the branch's changes
  counts.
- A commit of that branch whose message names a ticket of another open spec counts.
- A `feat/` branch that deletes no ticket file of the spec counts its changes.
