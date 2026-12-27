# Ticket: nuc-tools takes up template v0.17.0 with nuc 0.15.0

## What to build

`nuc` 0.16.0 refuses a tree of v0.15.x, and this repository is on v0.15.0. Before the pin of
ticket 13, it takes up a template release of v0.16.0 or later with `nuc` 0.15.0, in commits of its
own on feat/nuc-0-16-0. It waits for tickets 02 and 03, which remove the parity runner's copy and
the code that names NUC-checks-are-bash.

The release is v0.17.0, the maintainer's choice of 2026-12-26.

- v0.17.0 deletes `NUC-checks-are-bash`, which some 30 ADRs of this repository link. The take-up
  then needs an answer for those links, such as a normalization of the record.
- v0.17.0 also deletes the claim script, its self-test, and its library. The take-up removes the
  "Claim self-test" table of `nuc.toml` and their paths from the own ShellCheck check, since
  `nuc upgrade` does not yet.
- Either release asks the own sensors' self-tests to cite `NUC-checks-run-by-nuc`
  (API-sensor-tests-cite-successor).

## What the first run found

A first run on 2026-12-27 stopped before its first commit. Its work is in
`.scratch/t12-take-up-v0-17-0-wip.patch`, which applies with `git apply` and is the starting point.
It holds `nuc upgrade v0.17.0`, the claim tables taken out of `nuc.toml`, and `CONTRIBUTING.md`,
`README.md`, and `docs/CONVENTIONS.md` merged by hand. Check the merge of the paragraph of
`CONTRIBUTING.md` on a project's own `scripts/*.sh`: it takes the template's paragraph, keeps
`.github/scripts/` under `shell/mode`, and drops the sentence on `shell/root`, which `nuc` does not
port. `nuc check` on the patch gave 221 findings, in four groups:

1. **Copies that keep the identifier.** `tests/tables/check-shell.txt` names NUC-checks-are-bash
   on four lines and is pinned by its blob. TEST-copies-keep-foreign-identifiers §2 keeps its
   words. `tests/runners/check-all.v0-15-0` names it too, and ticket 02 deletes it. Once the file
   of the ADR is gone, `docs/adr-refs` fails each such line as `unmatched`. A mark of
   `linguist-generated` exempts a file only from the reason `inactive`, not from `unmatched`. The
   way out is still the human's.
2. **The code of `nuc`.** About 50 lines of `src/`, `tests/`, and `shims/` name it. Ticket 03
   removes them.
3. **The proposed ADRs of ticket 01.** Six of them name it. This ticket may edit them, since they
   are accepted in the same step.
4. **The accepted ADRs of this repository.** Their citations move by the map of the release, as
   step 5 of section 7 of the skill `normalize` allows. DEV-review-reads-mutants-outside-gate and
   OPS-unrun-lines-as-declared-check drew what the map does not carry, and ticket 01 proposes
   their successors. The ADRs that ticket 01 supersedes stop being read once it is accepted.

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
checks did.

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
- The skill `normalize`, if v0.17.0 is chosen and its links need it

## Blocked by

- docs/plan/nuc-0-16-0/02-the-floor-at-v0-16-0.md
- docs/plan/nuc-0-16-0/03-the-old-adr-goes.md

## Mode

with the human: the release to take up is the human's choice, and the merge is theirs. It runs on
feat/nuc-0-16-0 in commits of its own, as the maintainer decided on 2026-12-27: one branch and one
pull request. The stop: a gate that stays red in two attempts on one cause.

It runs after tickets 02 and 03, and the ADRs of ticket 01 are accepted in the same step, as the
maintainer decided on 2026-12-27. The take-up, the flips, and the map of ticket 01 land together.
