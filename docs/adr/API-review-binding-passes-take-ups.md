# API-review-binding-passes-take-ups: `nuc sense review-binding` passes the template's removal of a `NUC-` ADR in force before the commit, where the commit deletes its line of the budget list, and passes a take-up, a commit that carries `ADR map:` or changes no ADR text but the base

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `review-binding` of `nuc sense`, in `src/sense/review_binding.rs` and `src/sense/review_binding/tests.rs`, how it tells the template's correction of its own `NUC-` ADRs and a take-up from a mixed commit, the commit message it reads for a line `ADR map:`, its `decides` and `nuc explain` text, and its tests in `tests/git_cli.rs`
- **Supersedes:** [API-review-binding-passes-adr-removal](API-review-binding-passes-adr-removal.md)
- **Narrows:** [NUC-decisions-are-proposed-then-accepted §4](NUC-decisions-are-proposed-then-accepted.md)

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

The item *Standard output* of API-sensors-ported-settings-read-inside kept each report byte for
byte as the bash wrote it. A change of what a sensor reports is this repository's to make, by an
ADR (clause 2 of DEV-checks-change-here-against-copies). API-review-binding-passes-adr-removal set
that item aside for `review-binding` alone, on a commit that removes a `NUC-` ADR.
API-release-notes-sum-the-budget narrowed the same item for `release-notes`, as
API-tests-kept-skips-the-plan did before it.

The `Narrows:` field names a clause of a `NUC-` ADR alone (clause 1 of NUC-base-is-fixed). So
API-review-binding-passes-adr-removal carried none, and its Context named the item it set aside.

Q-6 bounds the change: every other report stays byte for byte. The sensor fails nothing, so no
change of its report turns a tree red.

A take-up of v0.19.0 in a derived project then filed hivevm/nuc#215, as a question.

- `nuc upgrade` writes the `NUC-` files, the blob list, `AGENTS.md`, the skills, and other files
  in one working tree. Section 7 of the normalize skill commits them as one change.
- The sensor listed that commit as one that mixes ADR text with other paths.
- The first bullet of NUC-decisions-are-proposed-then-accepted §4 says that a commit that changes
  the text of an ADR changes nothing outside `docs/adr/`. Its second bullet exempts a
  normalization. Section 7 of the skill says that a take-up is no normalization.
- So the project split the take-up by hand. The blob list holds the blob of `AGENTS.md`, so the
  commit of ADRs kept the old line of the list, written by `git update-index --cacheinfo`.

The take-up of v0.18.0 here was committed whole and merged with the sensor's note. So the record
left open whether the split was due.

The maintainer decided on 2027-01-01, in decision 2 of
`docs/plan/take-up-findings-v0-19-0/spec.md`:

- the first bullet of NUC-decisions-are-proposed-then-accepted §4 does not bind a take-up;
- the exemption lives in this repository's successor of the review-binding ADR, and `nuc`
  enforces it. No `NUC-` ADR changes for it;
- the sensor passes a commit that carries an `ADR map:` line, and a commit whose changed ADR texts
  are all files of the base;
- section 7 of the normalize skill, in v0.20.0, only describes what `nuc` does and points to this
  ADR. A skill states no rule (NUC-procedures-are-skills §3).

So this ADR narrows NUC-decisions-are-proposed-then-accepted §4 for a take-up, in its `Narrows:`
field (NUC-base-is-fixed §1). A take-up writes the base as the release ships it. Its commit
changes a project ADR only by the move of a citation, which clause 6 of that ADR permits, and it
carries the map under `ADR map:`. The review reads that commit whole, as the skill asks.

A commit that carries `ADR map:` passes too where it is a normalization or an acceptance. A
normalization may carry the restated ADRs with the text that cites them, by the second bullet of
NUC-decisions-are-proposed-then-accepted §4. An acceptance moves the citations of the ADRs it
supersedes in the same change, as section 3 of `propose-adr/supersede.md` describes. The
sensor then no longer lists either. 6129b9cb here is such an acceptance.

This ADR restates API-review-binding-passes-adr-removal whole, as
DEV-own-clauses-change-by-supersession §1 asks. It keeps the pass of a removal and adds the pass
of a take-up. So it changes clause 4 and its *Out of scope*, and adds clause 6. Every clause keeps
its number.

This ADR sets aside no item of another ADR. DEV-own-clauses-change-by-supersession holds the
maintainer's ruling of 2026-12-31 that no later ADR does so. The item *Standard output* of
API-sensors-ported-pass-take-ups names the report of this sensor for each commit this ADR passes.
That successor restates API-sensors-ported-settings-read-inside whole.

## Decision

We will have `nuc sense review-binding` pass the template's correction that removes a `NUC-` ADR
together with its line of the budget list, and pass a take-up.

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
4. **The report.** A commit that clauses 1 to 3 pass, or clause 6, leaves the list of mixed
   commits.
   - Its entry under the headline `Review binding sensor: <n> commit<s> mixing ADR text with other
     paths, ...` goes, and `<n>` counts one fewer.
   - Where no mixed commit remains, that headline goes too.
   - Where that headline goes, the first headline's `; <k> finding<s> below` counts one fewer;
     where `<k>` falls to 0, the clause goes.
   - Every other line keeps the bytes `nuc` 0.16.13 printed for the same commits.
5. **The release.** The change decides every tree `nuc` decides, from `nuc` 0.16.11 on. No case
   of the copied tables moves, since they keep no table of this sensor. Clause 6 decides from
   `nuc` 0.16.14 on.
6. **A take-up.** The first bullet of NUC-decisions-are-proposed-then-accepted §4 does not bind a
   take-up of a template release. A commit that would be listed as mixed passes in two cases:
   - **The map.** The commit's message holds a line whose bytes are `ADR map:` alone, as
     `git log -1 --format=%B` gives it. A normalization and an acceptance that carry the line leave
     the list too. For them, the pass only leaves the sensor's list. The exemption of this clause
     holds for a take-up alone, and NUC-decisions-are-proposed-then-accepted §4 binds them as
     before.
   - **The base.** The commit's tree holds no `TEMPLATE-SETUP.md`. Each ADR whose text it changes
     is a file of the base, `docs/adr/NUC-<name>.md`, with a name of letters, digits, `_`, and `-`
     alone. A file it adds, changes, or removes counts alike.

   The sensor reads the message only of a commit it would list as mixed. A commit that carries no
   such line and changes the text of an ADR of the project is listed as before.

**Out of scope:**

- an ADR that a commit renames, which counts as it does today;
- a path that the commit turns into another kind of entry, which counts as kept;
- the removal of a project's own ADR, which only a normalization makes and the sensor lists;
- a removal whose commit leaves the budget list unchanged, which lists nothing beside the record;
- the blob list `docs/adr/NUC.blobs`, which lies inside the record and the sensor does not read;
- the other findings of the sensor, the hand-off and the merges among them;
- every other sensor. The item *Standard output* of API-sensors-ported-pass-take-ups holds each,
  and API-release-notes-sum-the-budget decides the budget lines of `release-notes`;
- what a take-up writes, which `nuc upgrade` decides, and how its commit is reviewed, which the
  normalize skill describes;
- a line `ADR map:` with text after it on the same line, or with leading blanks, which passes
  nothing. The map stands on the lines below it;
- whether the map below the line is valid, which `nuc remap` reads and the review judges;
- the template's own commits of `NUC-` ADRs on a tree with `TEMPLATE-SETUP.md`, which clauses 1 to
  3 decide as before.

## Latitude

None.

## Alternatives considered

- **Keep the report, and name it in each hand-off that holds a removal.** The sensor fails
  nothing. But the folding of the `NUC-` ADRs, which the backlog plans, would meet the report
  again. Each hand-off would explain a known false finding.
- **Set aside the item *Standard output* of the sensors' ADR here, as the predecessor did** — no
  second successor. But no later ADR sets aside an item of another, by the maintainer's ruling of
  2026-12-31 in DEV-own-clauses-change-by-supersession. So API-sensors-ported-pass-take-ups names
  the case in that item.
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
- **The split of the take-up named in section 7 of the normalize skill** — the other answer to
  hivevm/nuc#215. Each project then splits its take-up by hand, the old line of `AGENTS.md` in the
  blob list among it. The maintainer chose the pass (decision 2).
- **The exemption stated in section 7 of the normalize skill** — one sentence, as the finding
  proposes. But a skill states no rule (NUC-procedures-are-skills §3).
- **The pass of the map alone** — one case. But a take-up that moves no citation of the project's
  ADRs has no map to carry, and its commit changes the base alone.
- **The pass of the base alone** — no read of the message. But a take-up that moves citations in
  the project's accepted ADRs changes their text, and the base pass lists it.
- **A line that starts with `ADR map:`** — a looser match. But the commits here write the line
  alone, with the map on the lines below. One exact form is what a test decides.
- **The base pass on every tree, the template's among them** — one rule. But on the template, a
  change of a `NUC-` ADR with other paths is its correction, which clauses 1 to 3 hold to its
  budget lines. The base pass would hide such a commit there.
- **A trailer `ADR-map:`, read by `git interpret-trailers`** — git reads it. But the commits and
  the skills here write `ADR map:` with a blank, and a map of several lines is no trailer.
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
- hivevm/nuc#215, and decision 2 of `docs/plan/take-up-findings-v0-19-0/spec.md`.
- 6129b9cb, an acceptance here that carries `ADR map:` and moves citations outside `docs/adr/`.
- Section 7 of the normalize skill of template release v0.19.0.

## Consequences

- Positive: the cut of a template release that removes a `NUC-` ADR reports no false mixed commit.
- Positive: the folding of the `NUC-` ADRs that the backlog plans can remove an ADR without a
  finding to explain.
- Negative / trade-offs: the sensor departs from the bash's `is_correction`, which no release
  from the floor on ships.
- Neutral: the item *Standard output* of API-sensors-ported-pass-take-ups names this sensor's
  report for the commits this ADR passes. Both take effect in the same acceptance.
- Negative / trade-offs: the sensor asks git for the deleted file at the parent, as it asks for a
  kept one. A removal costs no git call beyond those of a correction.
- Positive: a take-up commits in one commit without a finding of the sensor (hivevm/nuc#215).
  A project splits no blob list by hand.
- Negative / trade-offs: a commit that mixes an own ADR with code and carries `ADR map:` passes,
  whatever the map holds. The review reads the commit, and the line names what it moved.
- Negative / trade-offs: the sensor asks git for the message of each commit it would list as
  mixed. A change without such a commit costs no git call more.
- Negative / trade-offs: the exemption narrows a clause of the base in this repository's record.
  A derived project reads it through the `Narrows:` field and the sensor's `decides`.
- Follow-ups: the release notes of `nuc` 0.16.11 named API-review-binding-passes-adr-removal and
  the sensor, as clause 4 of DEV-checks-change-here-against-copies asks. Those of `nuc` 0.16.14
  name this ADR and the pass of a take-up. The sensor's `decides` and its `nuc explain` text name
  the removal and the take-up. Section 7 of the normalize skill in v0.20.0 points to this ADR.

## Enforcement

The unit tests of the core in `src/sense/review_binding/tests.rs` must carry the marker
`Verifies: API-review-binding-passes-take-ups, API-sensors-ported-pass-take-ups`. On the fake
repository they check:

- a removed `NUC-` ADR whose Status line holds 🟢 at the parent, with its budget line deleted, is
  not listed;
- the same removal beside a kept `NUC-` ADR that the commit corrects is not listed;
- a removal whose budget patch deletes no line of its path is listed;
- a removal whose budget patch deletes its line and adds one of its path is listed;
- a removed ADR whose Status line at the parent is not 🟢 is listed;
- a removed ADR whose ID does not start `NUC-`, such as `API-`, is listed;
- a removal on a tree without `TEMPLATE-SETUP.md` is not listed, since clause 6 passes it;
- a `NUC-` file that the commit empties but keeps is listed;
- of two mixed commits, one a removal that passes, `<n>` falls by one and `<k>` keeps its value;
- each case of the existing test of a correction keeps its result, but the case of a tree
  without `TEMPLATE-SETUP.md`. Clause 6 passes that commit, and the test checks that it is not
  listed;
- a commit of a derived tree that changes `docs/adr/NUC-*.md`, `docs/adr/NUC.blobs`, `AGENTS.md`,
  and a skill is not listed;
- the same commit on a tree with `TEMPLATE-SETUP.md` is listed, where clauses 1 to 3 do not pass
  it;
- a commit of an own ADR and a source file, whose message holds the line `ADR map:`, is not
  listed. Without that line it is listed as before;
- a message whose line reads `ADR map: x`, or `  ADR map:`, passes nothing;
- a commit that changes a `NUC-` ADR and an own ADR together, without the line, is listed;
- of two mixed commits, one a take-up, `<n>` falls by one.

`tests/git_cli.rs` must cite this ADR with the same marker. In a fixture repository, a commit
deletes an accepted `NUC-` ADR and its line of `docs/budget.txt`. The test checks that
`nuc sense review-binding` lists no mixed commit and exits 0. It checks that the first headline
counts no finding for it. A second fixture commits a take-up of a derived tree, the base and
`AGENTS.md` and a skill, and the test checks the same.
