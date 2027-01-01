# API-review-binding-passes-adr-removal: `nuc sense review-binding` passes the template's removal of a `NUC-` ADR in force before the commit, where the commit deletes its line of the budget list

- **Status:** ⚪ superseded by API-review-binding-passes-take-ups
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `review-binding` of `nuc sense`, in `src/sense/review_binding.rs` and `src/sense/review_binding/tests.rs`, how it tells the template's correction of its own `NUC-` ADRs from a mixed commit, its `decides` and `nuc explain` text, and its tests in `tests/git_cli.rs`

## Context

`nuc sense review-binding` lists each commit that changes the text of an ADR together with another
path. Clause 4 of NUC-decisions-are-proposed-then-accepted keeps such changes in commits apart.
One kind of commit passes: the template's correction of its own `NUC-` ADRs, with their lines of
the budget list. Clause 1 of OPS-template-corrects-in-place permits that correction. The sensor's
`decides` names it.

The sensor tells a correction as the bash's `is_correction` told it:

- the commit's tree holds `TEMPLATE-SETUP.md`;
- the one path that the commit changes beside the record is `scripts/budget.txt`, or
  `docs/budget.txt` on a tree held to a list;
- each ADR whose text it changes is a `NUC-` ADR, its Status line 🟢 at the parent and at the
  commit;
- each line of the list that it adds or deletes names one of those ADRs.

A deleted ADR has no Status line at the commit. So the sensor lists the template's removal of a
`NUC-` ADR as a mixed commit, though the commit holds nothing but the correction.

The cut of template release v0.19.0 removed two such ADRs. The sensor flagged both commits in the
hand-off of the cut, bd21c2a and de10b75. On 2026-12-31 the template's maintainer accepted the six
corrections of the cut, the removals among them. They merged them through hivevm/nuc#208 and
hivevm/nuc#209. The rebase before the merge made the two commits 57c8982 and 0718483 there.
Each deletes one `NUC-` file, its line of `docs/adr/NUC.blobs`, and its line of
`docs/budget.txt`. 0718483 also moves two citations in another `NUC-` ADR. `nuc` 0.16.10 still
lists both under the headline of mixed commits.

This ADR reads clause 1 of OPS-template-corrects-in-place as covering a removal. The removal is
the furthest correction of an ADR: its text goes whole. The budget line of the removed ADR is its
line, as the clause names them. No derived project edits a `NUC-` file (clause 1 of
NUC-base-is-fixed).

The item *Standard output* of API-sensors-ported-settings-read-inside keeps each report byte for
byte as the bash wrote it. A change of what a sensor reports is this repository's to make, by an
ADR (clause 2 of DEV-checks-change-here-against-copies). This ADR sets that item aside for
`review-binding` alone, on a commit that removes a `NUC-` ADR. API-release-notes-sum-the-budget
narrowed the same item for `release-notes`, as API-tests-kept-skips-the-plan did before it.

The `Narrows:` field names a clause of a `NUC-` ADR alone (clause 1 of NUC-base-is-fixed). So this
header carries none, and the Context names the item it sets aside.

Q-6 bounds the change: every other report stays byte for byte. The sensor fails nothing, so no
change of its report turns a tree red.

## Decision

We will have `nuc sense review-binding` pass the template's correction that removes a `NUC-` ADR
together with its line of the budget list.

1. **A removal.** An ADR of the commit's changed texts is removed where the commit's tree holds no
   entry at its path. A file that the commit keeps, even empty, is no removal.
2. **A removed ADR counts as corrected** where each of these holds:
   - its path is a `NUC-` ADR whose name holds letters, digits, `_`, and `-` alone, as today;
   - the Status line of its file at the parent holds 🟢;
   - the commit's patch of the budget list deletes a line that names its path;
   - that patch adds no line that names its path.
3. **The rest of a correction.** Every other condition of a correction stays as it stands:
   - the commit's tree holds `TEMPLATE-SETUP.md`;
   - the one path that the commit changes beside the record is `scripts/budget.txt`, or
     `docs/budget.txt` on a tree held to a list, as today;
   - each line that the budget patch adds or deletes names an ADR of the commit;
   - each ADR that the commit keeps has its Status line 🟢 at the parent and at the commit.
4. **The report.** A commit that clauses 1 to 3 pass leaves the list of mixed commits.
   - Its entry under the headline `Review binding sensor: <n> commit<s> mixing ADR text with other
     paths, ...` goes, and `<n>` counts one fewer.
   - Where no mixed commit remains, that headline goes too.
   - Where that headline goes, the first headline's `; <k> finding<s> below` counts one fewer;
     where `<k>` falls to 0, the clause goes.
   - Every other line keeps the bytes `nuc` 0.16.10 printed for the same commits.
5. **The release.** The change decides every tree `nuc` decides, from `nuc` 0.16.11 on. No case
   of the copied tables moves, since they keep no table of this sensor.

**Out of scope:**

- an ADR that a commit renames, which counts as it does today;
- a path that the commit turns into another kind of entry, which counts as kept;
- the removal of a project's own ADR, which only a normalization makes and the sensor lists;
- a removal whose commit leaves the budget list unchanged, which lists nothing beside the record;
- the blob list `docs/adr/NUC.blobs`, which lies inside the record and the sensor does not read;
- the other findings of the sensor, the hand-off and the merges among them;
- every other sensor, which the item *Standard output* still holds.

## Latitude

None.

## Alternatives considered

- **Keep the report, and name it in each hand-off that holds a removal.** The sensor fails
  nothing. But the folding of the `NUC-` ADRs, which the backlog plans, would meet the report
  again. Each hand-off would explain a known false finding.
- **Supersede API-sensors-ported-settings-read-inside.** Its successor would restate a long record
  to change one sensor. Clause 2 of DEV-checks-change-here-against-copies lets an ADR of this
  repository change a sensor's report.
- **Pass any deleted `NUC-` file, without the budget line.** A removal that leaves its budget line
  behind leaves the list naming a missing file. The correction would be incomplete, and the
  sensor should still show it.
- **Pass a deleted file on its Status at the parent alone, the budget list unread.** The
  correction carries the ADRs with their lines of the list, by clause 1 of
  OPS-template-corrects-in-place. A line kept or re-added is then no part of a correction.
- **Pass the removal of any ADR, a project's own among them.** A project removes its own ADR only
  in a normalization. That commit restates other ADRs too, which the sensor still lists.
- **Read the blob list as a further sign of a removal.** It lies under `docs/adr/`, which the
  sensor reads as the record. The deleted file alone tells a removal.
- **Ask the maintainer to change the commits of the template.** The commits are merged. A removal
  and its budget line in commits apart would leave a tree whose list names a missing file.

## Sources / Prior art

- `src/sense/review_binding.rs` and its unit tests as they stood on 2026-12-31: `is_correction`,
  `budget_line`, and `mixed`.
- `.scratch/cut-v0-19-0-handoff.md`, the Doubts of PR 1 and PR 2 on review-binding.
- hivevm/nuc#208 and hivevm/nuc#209, merged on 2026-12-31 as 0e00553 and 4073a16.
- `nuc sense review-binding --repo <clone of hivevm/nuc> 4420d33 4073a16` with `nuc` 0.16.10, run
  on 2026-12-31. It lists 57c8982 and 0718483 as mixed, and nothing else as mixed.
- The decision 4 of `docs/plan/take-up-v0-19-0/spec.md`.

## Consequences

- Positive: the cut of a template release that removes a `NUC-` ADR reports no false mixed commit.
- Positive: the folding of the `NUC-` ADRs that the backlog plans can remove an ADR without a
  finding to explain.
- Negative / trade-offs: the sensor departs from the bash's `is_correction`, which no release
  from the floor on ships.
- Negative / trade-offs: API-sensors-ported-settings-read-inside reads as if `review-binding`
  printed the bash's report. The next normalization folds this exception into its item *Standard
  output*.
- Negative / trade-offs: the sensor asks git for the deleted file at the parent, as it asks for a
  kept one. A removal costs no git call beyond those of a correction.
- Follow-ups: the release notes of `nuc` 0.16.11 name this ADR and the sensor, as clause 4 of
  DEV-checks-change-here-against-copies asks. The sensor's `decides` and its `nuc explain` text
  name the removal.

## Enforcement

The unit tests of the core in `src/sense/review_binding/tests.rs` must cite this ADR with
`Verifies: API-review-binding-passes-adr-removal`. On the fake repository they check:

- a removed `NUC-` ADR whose Status line holds 🟢 at the parent, with its budget line deleted, is
  not listed;
- the same removal beside a kept `NUC-` ADR that the commit corrects is not listed;
- a removal whose budget patch deletes no line of its path is listed;
- a removal whose budget patch deletes its line and adds one of its path is listed;
- a removed ADR whose Status line at the parent is not 🟢 is listed;
- a removed ADR whose ID does not start `NUC-`, such as `API-`, is listed;
- a removal on a tree without `TEMPLATE-SETUP.md` is listed;
- a `NUC-` file that the commit empties but keeps is listed;
- of two mixed commits, one a removal that passes, `<n>` falls by one and `<k>` keeps its value;
- each case of the existing test of a correction keeps its result.

`tests/git_cli.rs` must cite this ADR with the same marker. In a fixture repository, a commit
deletes an accepted `NUC-` ADR and its line of `docs/budget.txt`. The test checks that
`nuc sense review-binding` lists no mixed commit and exits 0. It checks that the first headline
counts no finding for it.
