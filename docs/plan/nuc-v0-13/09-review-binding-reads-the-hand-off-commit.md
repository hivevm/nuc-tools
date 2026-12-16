# Ticket: The review-binding sensor reads the hand-off commit of v0.13.1

## What to build

From v0.13.1 on, the hand-off is a commit. `nuc sense review-binding [base [head]]` reports on a
tree of v0.13.1 and later as the bash sensor of that release does, byte for byte:

- `find_handoff` of `scripts/lib/git.sh` finds the hand-off: the newest commit of `base..head`,
  merges left out, with a `Reviewed-tree:` or a `Reviewed-base:` trailer. Its `Reviewed-base:`
  is the merge base of the two, or no hash at all. A commit whose `Reviewed-base:` names another
  hash is passed over, and the newest one passed over is named too.
- So the hand-off of a ticket on a `feat/` branch binds the pull request into that branch, and a
  pull request into `main` passes over it.
- That the hand-off commit changes no file is the sensor's finding, not the finder's test.
- The review binds while the head keeps the reviewed tree and base. Where the base moved, or no
  commit has the reviewed tree, only a review of the whole branch binds. Otherwise the commits
  after the newest one with the reviewed tree that change it are listed.
- A trailer without a hash, or a hand-off commit that changes files, binds nothing. Without a
  hand-off commit, the sensor counts the commits and says that only one binds them.
- `--hand-off <file>` is gone. The bash refuses it as an argument it does not read, exit 2, and so
  does `nuc sense` on such a tree. On a tree before v0.13.1 it reads the file as before.

The finder of the hand-off commit and the name of a merge, `merge_name` of `scripts/lib/git.sh`,
become functions of the core that ticket 17 reuses for the work-measures and release-notes
sensors. The row `sense/review-binding` names v0.13.1, ahead of the corpus until ticket 11.

## Acceptance criteria

- [ ] Given a branch with a hand-off commit whose trailers name the head's tree and base, when
  `nuc sense review-binding` runs on v0.13.1, then the review binds, as the bash reports.
- [ ] Given a commit after the hand-off that changes the tree, when the sensor runs, then it is
  listed; given a fold that keeps tree and base, then nothing is listed.
- [ ] Given a hand-off commit that changes a file, or a trailer without a hash, when the sensor
  runs, then it binds nothing, as the bash reports.
- [ ] Given a ticket's hand-off on a `feat/` branch and the base `main`, when the sensor runs, then
  it passes over that hand-off as the bash does.
- [ ] Given `--hand-off <file>` on a tree of v0.13.1, when `nuc sense review-binding` runs, then it
  exits 2; on v0.13.0 it reads the file as before.
- [ ] Given the shared finder, when its unit tests run, then it finds the commit `find_handoff`
  finds in each case of the sensor's self-test of v0.13.1.

## Read first

- Touches: `src/sense/review_binding.rs`, `src/sense/review_binding/tests.rs`,
  `src/sense/change.rs`, `src/sense.rs`, `src/shell/sense.rs`, `tests/parity/releases.tsv`,
  `tests/parity/sensors.tsv`, `tests/parity/sensor-exits.tsv`, `tests/contract.rs`
- `docs/adr/API-sensors-ported-while-git-only.md`: *Decision*, *Core* and *Arguments*;
  `docs/adr/API-reads-outside-without-repo-links.md`: the hand-off file, which v0.13.1 no longer
  reads
- The template's `scripts/sensor-review-binding.sh`, `scripts/lib/git.sh`, and the self-test at
  v0.13.1, and its `.agents/skills/review/handoff.md` for the form of the hand-off commit
- The golden path: ticket 08's change of the same sensor
- The seam: the sensor's unit tests and the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/08-review-binding-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the sensor parses commit
messages for trailers. The stop: where the redesign does not fit one session beside the release
branch of v0.13.0, the session ports the finder and the binding, writes the rest as a ticket of
its own under this spec, and hands off.
