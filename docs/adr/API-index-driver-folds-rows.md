# API-index-driver-folds-rows: `nuc hook merge-adr-index` folds the rows of one ADR into the one row the three sides imply, and stops with git's conflict where they imply none

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the merge driver `nuc hook merge-adr-index`, the rows of `docs/adr/README.md` it writes, its decision in `src/hook.rs` and its shell in `src/shell/hook.rs`, and its tests in `src/hook.rs` and `tests/hooks.rs`

## Context

G-3 asks `nuc` to write the index both sides of a merge imply, or to stop with a conflict where
both sides changed its prose. The driver ports the template's last bash driver. It has git merge
the prose of the three sides, every line but a table row. It has git merge the whole index with
`--union` too. Where the prose of the union is the prose merged on its own, it writes the union
into ours and exits 0. Otherwise it writes git's conflict and exits 1.

The union keeps both sides' lines of every hunk that conflicts. Two rows of different ADRs that
both sides append are such a hunk, and the union keeps both, as it must. But a row whose status
one side changed is then a second line beside the old one, not a changed line.

On 2026-12-31 a rebase of `feat/nuc-0-16-12` onto `feat/nuc-0-16-11` replayed the commits that
proposed three ADRs onto the commit that accepted them. The driver kept both rows of each ADR:
the proposed row beside the accepted one. The rebased commit held three rows twice:

- the rows of the two ADRs it proposed;
- the row of the ADR they supersede, whose status had flipped and whose row had moved to the
  table of superseded ADRs.

That commit was never pushed. Only the reflog of the clone that worked 0.16.12 kept it.
`docs/adr-index` failed on it, and the rebase was redone by hand. The sessions of that day counted
three such rebases. Only this one could be confirmed. Ticket 02 of the design revision of
2026-12-31 asks for one row per ADR.

A row changed differently on both sides merges today as well: the prose merges on its own, and the
union keeps both rows. The driver exits 0 and leaves the index to fail `docs/adr-index`.

The rows of one ADR share their first cell, the link to the ADR's file. So the driver can tell
them apart from the rows of other ADRs without reading the ADR files. A row leaves the status
`🟡 proposed` at the flip and never returns to it. So where both sides added a row of one ADR, the
proposed row is the older one.

DEV-checks-change-here-against-copies §2 asks an ADR of this repository for a change that makes
the driver decide otherwise than the last bash. No copied table of the last bash holds the driver.
So no case of the copies moves. The bash's two cases of the driver, that it keeps the rows both
sides appended and stops on a line changed right below such a row, stay as they are.

API-pre-push-names-uncommitted-paths decides the driver's contract: `nuc` writes the merged file
into ours, and exits 0 on a merge, 1 on a conflict, and 2 where it cannot decide. This ADR keeps
that contract. ARCH-rules-hooks-plans-with-findings decides the shape: two pure functions over the
bytes of the sides decide the merge, and the shell writes the union or git's conflict. The fold is
a third such function, and the shell writes the folded union. The maintainer judged on 2027-01-01
that this changes that item. So its successor ARCH-core-folds-index-rows restates it with the
fold, as DEV-own-clauses-change-by-supersession §1 asks.

## Decision

We will have `nuc hook merge-adr-index` fold the rows of one ADR into the one row the three sides
imply. Where they imply none, the driver stops with git's conflict.

1. **A row of an ADR.** A row of an ADR is a line of the index that starts with `| [`. Its key is
   its first cell, the link to the ADR. A header and a separator are no row of an ADR, though each
   table repeats them.
2. **The fold.** The driver folds where the union stands over the prose merged on its own. For each
   key that the union holds on more than one line, the driver decides the one row the sides imply:
   - where ours and theirs hold the same row, that row;
   - where one side holds the base's row, the other side's row;
   - where the base holds no row of the key, and one side's row is `🟡 proposed` and the other's is
     not, the row that is not.

   The driver writes that row where the union holds it first. It drops every other line of the key.
   Every other line of the union stays in its place.
3. **The conflict.** The sides imply no row where none of the three cases holds, or where a side
   holds two rows of the key. Two such cases are these:
   - both sides changed the row, each in its own way;
   - both sides added it, each in its own way, with neither row proposed or both proposed.

   There the driver writes git's conflict with git's labels into ours and exits 1, as it does
   where the prose does not merge.
4. **What stays.** The rows of different ADRs that both sides add both stay, in the order of the
   union. The prose, the labels, and the exit codes stay as
   API-pre-push-names-uncommitted-paths decides them.
   - A key that the union holds on one line only stays as the union holds it. So does a row that
     one side deleted while the other side kept or changed it, where the union keeps it.
5. **The release.** The change decides every merge of the index from the first release of `nuc`
   after 0.19.0 on. Its release notes name this ADR and `nuc hook merge-adr-index`.

**Out of scope:**

- the merges of `nuc branch`, whose driver SEC-branch-driver-and-identity names;
- the shim `merge-adr-index` without `nuc`, which merges the index as text;
- which table a row belongs in, which `docs/adr-index` decides after the merge;
- a row whose first cell is no link, which the driver keeps as the union holds it.

## Latitude

None.

## Alternatives considered

- **The union as it stands** — the status quo, as the bash driver decided. But a replayed
  proposal leaves two rows of one ADR, and a row both sides changed merges without a conflict.
  `docs/adr-index` fails only after the merge, and the rebase has to be redone by hand.
- **A conflict wherever the union holds two rows of one ADR** — no row is chosen by status. But
  the rebase of 2026-12-31 would stop on each replayed proposal, three rows of one commit, though
  the sides imply one row each.
- **Read the status from the ADR files of each side** — the status line of the file decides the
  row. But the driver gets the three versions of the index alone. It would read the working tree,
  which a rebase writes while it runs.
- **The later status by the whole life cycle** — accepted before superseded as well as proposed
  before accepted. But a row may move from accepted to superseded and never back. Two sides that
  both added a row, one accepted and one superseded, are rare. A conflict there costs one hand
  merge, and the simpler rule decides the case that happened.
- **Fix the rebase, not the driver** — a rebase that skips a commit already upstream leaves the
  index alone. But git replays a commit whose patch differs from the one upstream, as it did on
  2026-12-31.

## Sources / Prior art

- Ticket 02 of the design revision of 2026-12-31, and the rebase of `feat/nuc-0-16-12` onto
  `feat/nuc-0-16-11` it reports.
- git, *git-merge-file*, the options `--union` and `-p`, and *gitattributes*, the section
  *Defining a custom merge driver*.
- G-3, DEV-checks-change-here-against-copies §2, API-pre-push-names-uncommitted-paths,
  ARCH-rules-hooks-plans-with-findings, and its successor ARCH-core-folds-index-rows.
- `src/hook.rs` and `src/shell/hook.rs`, the driver as it stood before this ADR.

## Consequences

- Positive: a rebase that replays a proposal onto its acceptance leaves one row per ADR, the
  accepted one (G-3).
- Positive: a row both sides changed otherwise stops the merge, where the index used to fail only
  at the next check.
- Negative: the driver departs from the last bash in both cases. A contributor without `nuc` still
  gets the bash's text merge from the shim.
- Negative: a merge that adds a row of one ADR on both sides, neither proposed, now stops for a
  hand merge.
- Follow-ups: the release notes of the next `nuc` name this ADR, as
  DEV-checks-change-here-against-copies §4 asks. The template's `NUC-hooks-and-index-run-nuc`
  leaves the rows to an ADR of `nuc-tools`, so no issue to the template follows.

## Enforcement

The unit tests of `src/hook.rs` must cite this ADR:

- `the_rows_of_one_adr_fold_into_the_row_the_sides_imply` checks the three cases of clause 2, in
  either order of the sides. It checks that the rows of different ADRs and the repeated headers
  stay.
- `rows_the_sides_imply_no_single_one_of_stay_a_conflict` checks clause 3. Its cases are these:
  - a row both sides changed otherwise;
  - a row both sides added, neither proposed or both;
  - a side that holds a row twice.

`tests/hooks.rs` must cite this ADR, with `nuc` itself as the driver:

- `a_replayed_proposal_leaves_one_row_per_adr_the_accepted_one` cherry-picks the commit that
  proposed a successor onto the commit that accepted it and moved the old row. The index must hold
  one row of each, as the accepting side holds it, and the row the proposal added beside them.
- `a_row_both_sides_changed_otherwise_stays_a_conflict` merges two changes of one row. The merge
  must fail with git's conflict in the index.

The tests `nuc_as_the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed` and
`the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed` pin clause 4.
