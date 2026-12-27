# Ticket: nuc-tools takes up template v0.16.0 with nuc 0.15.0

## What to build

`nuc` 0.16.0 refuses a tree of v0.15.x, and this repository is on v0.15.0. Before the pin of
ticket 13, it takes up template v0.16.0 with `nuc` 0.15.0, in commits of its own on
feat/nuc-0-16-0. It waits for tickets 02 and 03, which remove the parity runner's copy and the code
that names NUC-checks-are-bash (now NUC-checks-run-by-nuc).

The release is v0.16.0, the maintainer's choice of 2026-12-27; it replaces v0.17.0, chosen on
2026-12-26. v0.16.0 supersedes
NUC-checks-are-bash (now NUC-checks-run-by-nuc) and keeps its file, so a citation of it reads
`inactive`, not `unmatched`. v0.17.0 deletes the file, and `nuc` 0.15.0 offers no way out for a
pinned copy that names it. This repository takes up v0.17.0 after the pin of 0.16.0, whose
`docs/adr-refs` reports nothing on a file `.githooks/nuc.blobs` pins or `.gitattributes` marks
`linguist-generated`, for every reason (API-releases-from-v0-16-0 §13).

- v0.16.0 supersedes `NUC-checks-are-bash` by `NUC-checks-run-by-nuc`, and its notes carry the map
  of the clauses. The citations of this repository move by it, as step 5 of section 7 of the skill
  `normalize` allows.
- The copied tables under `tests/tables/` are marked `linguist-generated` in `.gitattributes`, as
  the ADR of ticket 01 for the copied tables decides. The mark exempts their citations of the
  superseded ADR from `inactive`.
- v0.16.0 marks `docs/budget.txt` `linguist-generated` for the line of the superseded ADR. Under
  API-budget-holds-adrs-in-force the budget counts an ADR only while it is in force, so this
  repository drops that line and takes neither the mark nor its comment.
- The own sensors' self-tests cite `NUC-checks-run-by-nuc` (API-sensor-tests-cite-successor).

## What the first run found

A first run on 2026-12-27 took up v0.17.0 and stopped before its first commit. Its work is in
`.scratch/t12-take-up-v0-17-0-wip.patch`. It targets v0.17.0, so it is redone against v0.16.0 with
`nuc upgrade v0.16.0`; it stays a guide for the hand merges. It held the claim tables taken out of
`nuc.toml`, which v0.16.0 still ships and so keeps, and `CONTRIBUTING.md`, `README.md`, and
`docs/CONVENTIONS.md` merged by hand. Check the merge of the paragraph of `CONTRIBUTING.md` on a
project's own `scripts/*.sh`: it takes the template's paragraph, keeps `.github/scripts/` under
`shell/mode`, and drops the sentence on `shell/root`, which `nuc` does not port. `nuc check` on the
patch gave 221 findings, in four groups:

1. **Copies that keep the identifier.** `tests/tables/check-shell.txt` names
   NUC-checks-are-bash (now NUC-checks-run-by-nuc)
   on four lines and is pinned by its blob. TEST-copies-keep-foreign-identifiers §2 keeps its
   words. `tests/runners/check-all.v0-15-0` names it too. Ticket 02 keeps it, since the tests of
   the list hold its labels to it (API-gate-runs-the-carried-list), so it takes the mark as well.
   With v0.16.0 the lines read `inactive`, which the mark of `linguist-generated` exempts.
2. **The code of `nuc`.** About 50 lines of `src/`, `tests/`, and `shims/` name it. Ticket 03
   removes them.
3. **The proposed ADRs of ticket 01.** Six of them name it. This ticket may edit them, since they
   are accepted in the same step.
4. **The accepted ADRs of this repository.** Their citations move by the map of the release.
   DEV-review-reads-mutants-outside-gate and OPS-unrun-lines-as-declared-check drew what the map
   does not carry, and ticket 01 proposes their successors. The ADRs that ticket 01 supersedes stop
   being read once it is accepted.

The moves the first run left, by the map:

- `.github/scripts/check-macos-floor.sh:6`, `.github/workflows/release.yml`, and
  `.github/workflows/release-test.yml`: clause 1 to clause 6;
- `.github/scripts/test-check-gates.sh:75` and `.github/scripts/test-check-workflows.sh:74`: clause
  9 to clause 6;
- `.github/workflows/checks.yml:4`, clause 5 to clause 3, and its line 32, clause 7 to clause 5;
- the markers of `scripts/test-sensor-unrun-lines.sh:11` and
  `scripts/test-sensor-surviving-mutants.sh:10`: to `NUC-checks-run-by-nuc`, which also ends
  `traceability/sensor-tests:uncited`;
- the citations under `docs/plan/`.

What the map does not carry:

- `scripts/test-check-dashboards.sh:72` and `scripts/test-check-parity.sh:90` cite clause 9 for the
  root and exit 2 of this repository's own scripts. That clause carries neither, so the comment
  drops the citation.
- `.github/workflows/checks.yml:10` cites the `--changed` mode of clause 6. It is reworded as the
  template's header reads: every declared check on every run (`NUC-checks-run-by-nuc §2`).

No repository setting changed between v0.15.0 and v0.17.0: only the comment on the required
checks did. The take-up compares v0.15.0 with v0.16.0 again.

What ticket 03 left for this ticket, since this repository's record lacks the file of
`NUC-checks-run-by-nuc` until the take-up:

- the markers of `tests/check.rs` that cite
  NUC-checks-are-bash (now NUC-checks-run-by-nuc) move to `NUC-checks-run-by-nuc`,
  and `CITED_BY_NUC` of `src/rules/traceability_coverage.rs` names the successor in its place;
- with it, the special case `|| id == CHECKS_ADR` of that rule's `cited_by_nuc` and the sentence of
  its explain text on the tests that cite the superseded ADR go, as redundant;
- the nine cases of `tests/tables.cases` pending on this ticket, of `check-traceability` and
  `check-shell`, stand as decided by API-releases-from-v0-16-0 §12 once it is accepted, each with
  its cause: for the cases of `shell/mode`, the citation that moved from clause 9 of
  NUC-checks-are-bash (now NUC-checks-run-by-nuc)
  to the clause that binds the path; for the six of `traceability`, the
  successor's file their tree lacks.

## Acceptance criteria

- [ ] Given the take-up, when `nuc gate` of `nuc` 0.15.0 runs, then it passes.
- [ ] Given the README, when it is read, then its `Template release` line names the release taken
      up.
- [ ] Given `nuc.toml`, when it is read, then no declared check names a file the tree lacks.
- [ ] Given each link of an ADR of this repository, when `docs/links` and `docs/adr-refs` run, then
      they report nothing.

## Read first

- Touches: `README.md`, `nuc.toml`, `docs/adr/`, `docs/budget.txt`, `AGENTS.md`, `.agents/`,
  `scripts/template.blobs`, `scripts/sensor-unrun-lines.sh`,
  `scripts/sensor-surviving-mutants.sh`, `CONTRIBUTING.md`
- API-upgrade-from-v0-15-0, API-sensor-tests-cite-successor, NUC-base-is-fixed
- The golden path: the take-up of v0.15.0, `docs/plan/take-up-v0-15-0/spec.md` and its history
- The skill `normalize`, section 7, and the release notes of v0.16.0 with the map

## Blocked by

- docs/plan/nuc-0-16-0/02-the-floor-at-v0-16-0.md
- docs/plan/nuc-0-16-0/03-the-old-adr-goes.md

## Mode

with the human: the release to take up is the human's choice, and the merge is theirs. It runs on
feat/nuc-0-16-0 in commits of its own, as the maintainer decided on 2026-12-27: one branch and one
pull request. The stop: a gate that stays red in two attempts on one cause.

It runs after tickets 02 and 03, and the ADRs of ticket 01 are accepted in the same step, as the
maintainer decided on 2026-12-27. The take-up, the flips, and the map of ticket 01 land together.
The branch is pushed after this step, the first milestone.

The flip of this step takes nine ADRs of ticket 01; SEC-gate-jobs-split-declared-checks and
API-tree-without-adapter-reports-nothing flip with tickets 04 and 05. Its map leaves
SEC-gate-runs-checks-on-files unmapped, and the markers that would claim a clause tickets 04 or 05
build stay on the old identifier. It adds `Verifies: DEV-checks-change-here-against-copies` to the
test of `tests/tables.rs` that reads the `decided by` lines, since no map brings it. By the map of
v0.16.0 it also moves `NUC-checks-are-bash §5` in OPS-toolchain-checks-held-without-parity to
`NUC-checks-run-by-nuc §3`.
