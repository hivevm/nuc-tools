# Ticket: This repository takes up template release v0.19.0

## What to build

Step 2 of the spec's decision 7: this ticket runs after this repository pins nuc 0.16.11, on a
branch and pull request of its own. It also needs the tag v0.19.0 of hivevm/nuc, which the
template's maintainer cuts; the session checks it with `git ls-remote --tags` before it starts.
Where the take-up needs a change of nuc, a patch 0.16.12 follows.

This repository carries template release v0.19.0. It follows section 7 of the `normalize` skill and
the notes of v0.19.0, as a derived project, with what is its own:

- **The base.** `nuc upgrade v0.19.0` from `refs/template/v0.19.0` replaces the `NUC-` files,
  `AGENTS.md`, and `docs/adr/NUC.blobs`. It deletes NUC-rule-text-is-budgeted,
  NUC-template-bash-moves-into-nuc, and the old ADR of the hooks
  (`NUC-hooks-run-nuc`, superseded by NUC-hooks-and-index-run-nuc).
- **The other files.** `CONTRIBUTING.md` and the skills `design-revision` and `normalize` are
  merged by hand, each file `nuc upgrade` lists as a judgment. The README's `Template release` line
  names v0.19.0.
- **The template's release procedure.** The inherited *Cutting a release* of `CONTRIBUTING.md`
  becomes *Cutting a template release*, this repository's own text. It holds the seven steps of the
  cut's hand-off. Each step cites its home in force: OPS-template-cuts-its-releases,
  OPS-template-pace-suspended-until-asked (the step that asks whether the pace resumes), and
  OPS-template-rule-text-is-budgeted §5 (the release sum that `nuc sense release-notes` prints).
  This follows the spec's question 6.
- **The minimum.** `nuc.toml` keeps this repository's minimum (at least 0.16.10, by then 0.16.11).
  The judgment that `nuc upgrade` lists on it is taken by keeping it. The Dev Container lock keeps
  this repository's pin of the nuc Feature, newer than the template's.
- **The budget list.** This repository's own `docs/budget.txt` is deleted, as on a derived tree.
  `budget/list` and `budget/size` stay in `nuc.toml`, silent here.
- **The citations.** The citations of moved clauses that this repository's own files make move by
  the map of v0.19.0, through `nuc remap`. The map lives in the notes and in the cut's hand-off.
  The `OPS-` homes exist here, so the result passes `docs/adr-refs`. These stay as they stand:
  - the restatements in the `OPS-` homes;
  - the tables of moved clauses and of successors;
  - the copies;
  - what ticket 04 lets pass.

  The commit carries the map under `ADR map:`. A citation whose clause changed its meaning goes to
  the human for a supersession.
- **The specification.** Q-15's citation of NUC-template-work-is-paced §1 moves to
  OPS-template-pace-suspended-until-asked §1 in a commit of its own, for the human to land
  (NUC-documents-are-fixed §2).
- **The plan of template-governance.** Its files pass under the ADR of ticket 01.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` runs, then every check passes. The tree has no
      `docs/budget.txt` and none of the three removed `NUC-` files, and `docs/adr/NUC.blobs` equals
      the tag's.
- [ ] Given `nuc remap --check` with the map of v0.19.0, when it runs, then each line it reports
      is a restatement, a table row, or a copy, which the hand-off lists.
- [ ] Given `CONTRIBUTING.md`, when it is read, then *Cutting a template release* holds the seven
      steps, each citing its `OPS-` home, and no step cites a clause that v0.19.0 removed.
- [ ] Given the README, when `docs/template-release` reads it, then it names v0.19.0.
- [ ] Given `nuc sense review-binding` and `nuc sense release-notes` on the branch, when they run,
      then neither fails for the missing budget list.
- [ ] Given the hand-off, when it is read, then it names the two tags, the moved citations, each
      line left for the next normalization, and the drafted commit of the specification.

## Read first

- Touches: `docs/adr/` (the `NUC-` files, `NUC.blobs`, the index, the citing ADRs), `AGENTS.md`,
  `CONTRIBUTING.md`, `.agents/skills/design-revision/`, `.agents/skills/normalize/`, `README.md`,
  `docs/budget.txt`, `nuc.toml`, `.devcontainer/devcontainer-lock.json`, `docs/SPECIFICATION.md`
  (a draft commit only), `src/`, and `tests/`, where a citation moves
- Skill `normalize`, section 7; the notes of template release v0.19.0;
  `.scratch/cut-v0-19-0-handoff.md`, *The map of v0.19.0* and *Findings for nuc-tools* (the text of
  the release procedure).
- API-upgrade-merges-rules-and-setup, NUC-releases-are-semver-tags §6,
  NUC-decisions-are-proposed-then-accepted §6, TEST-copies-keep-foreign-identifiers, and the ADRs
  of ticket 01.
- Golden path: the take-up of v0.18.0 (7a210872) and of v0.17.0 (2b4ee9c2), their commit messages.

## Blocked by

- docs/plan/take-up-v0-19-0/04-this-repository-stands-without-the-moved-adrs.md
- docs/plan/take-up-v0-19-0/05-nuc-knows-v0-19-0.md
- docs/plan/take-up-v0-19-0/07-release-0-16-11.md

## Mode

with the human: the merge by hand of the template's files takes judgments, the specification is the
human's to land, and DEV-one-agent-one-ticket allows no unattended work. The stop: where
`nuc upgrade` fails, or writes a tree that the session cannot bring to a passing gate in two
attempts, the session writes what it found into this file and hands off.
