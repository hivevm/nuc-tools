# Ticket: One reading of whether a tree is held to the list nuc carries

## What to build

Whether a tree is held to the list `nuc` carries is answered in five places, and they disagree on a
tree of `unreleased` without the runner:

- `Inputs::held_to_list` in `src/rules/mod.rs` holds a tree without the runner whose release is
  v0.15.0 or later, and not one of `unreleased`;
- `rule_load::compares_no_blob` reads the release alone, not the runner, and not `unreleased`;
- `review_binding::budget_of` reads the runner alone, not the release;
- `upgrade::across::list_labels` looks up the list by its own walk of `gate::lists::LISTS`, not by
  `gate::lists`;
- `gate::lists::source` runs the newest list on a tree of `unreleased` without the runner.

On such a tree, `nuc gate` runs the list of v0.15.0, while `docs/check-lists` and
`github/check-lists` report `absent` in it: the gate is red on the tree it runs. By
API-rules-read-list-without-scripts §1, API-gate-runs-runner-lists §13, and
API-releases-nuc-knows §4, that tree is held to the list; the code holds it to the bash, as the
copies of the tables of TEST-tables-copied-from-last-runner expect
(`tests/tables/check-github.txt`, "no local runner"). No ADR decides that exclusion.

The ticket decides it with the human, by a proposed ADR or by a change of the code to the ADRs
in force (DEV-checks-change-here-after-bash §2). Then one function answers the question, and each
of the five reads it. `Budget::moved` (`src/budget.rs`), which the shell copies from the same
predicate and the unit tests set alone, goes with it, and so does the tie of
`rules::WITHOUT_SCRIPTS` to `LISTS[0].release` in a unit test of `github/check-lists`. Where the
ADRs in force decide this piece by piece, the ADR may consolidate them; that is the human's call.

Evidence: 3ddcfdfd deleted the criterion of ticket 07 of `release-without-scripts` that held
such a tree to the list; review fix 4d57289d in review-binding; a red run of check-all on
`feat/release-without-scripts` from a unit test that set a release its module's code does not
read.

## Acceptance criteria

- [ ] Given a tree of `unreleased` without `scripts/check-all.sh`, when `nuc gate` and `nuc check`
      run on it, then both decide it by the same reading: either both by the list of the newest
      release or both by the bash, as the decision says.
- [ ] Given each of the five readers above, when the reading changes, then a single function
      decides, and a unit test that set `Budget::moved` or a release alone sets the tree's state
      instead.
- [ ] Given a tree of v0.15.1 without the runner, when `nuc upgrade` and the rules read it, then
      each names the release it is read as.

## Read first

- Touches: `src/rules/mod.rs`, `src/sense/rule_load.rs`, `src/sense/review_binding.rs`,
  `src/upgrade/across.rs`, `src/gate/lists.rs`, `src/budget.rs`, `src/shell/mod.rs`,
  `src/placement.rs`, `tests/tables/check-github.txt`
- ADRs: API-rules-read-list-without-scripts, API-gate-runs-runner-lists, API-releases-nuc-knows,
  API-sensors-ported-to-the-list, TEST-tables-copied-from-last-runner,
  DEV-checks-change-here-after-bash
- Overview: `docs/ARCHITECTURE.md`, the paragraph on `Inputs::held_to_list` and on
  `placement::compared`.
- Convention: A rule changes everywhere it is stated.

## Blocked by

- None (can start immediately)

## Mode

with the human: the reading of `unreleased` is a decision no ADR takes, and which way it goes
decides what the template's `main` without `scripts/` passes.
