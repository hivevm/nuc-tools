# Ticket: nuc-tools takes up template v0.17.0 with nuc 0.15.0

## What to build

`nuc` 0.16.0 refuses a tree of v0.15.x, and this repository is on v0.15.0. Before the pin of
ticket 13, it takes up a template release of v0.16.0 or later with `nuc` 0.15.0, in commits of its
own on feat/nuc-0-16-0. It does not wait for the code tickets and may run as soon as its
blocker is closed.

The release is v0.17.0, the maintainer's choice of 2026-12-26.

- v0.17.0 deletes `NUC-checks-are-bash`, which some 30 ADRs of this repository link. The take-up
  then needs an answer for those links, such as a normalization of the record.
- v0.17.0 also deletes the claim script, its self-test, and its library. The take-up removes the
  "Claim self-test" table of `nuc.toml` and their paths from the own ShellCheck check, since
  `nuc upgrade` does not yet.
- Either release asks the own sensors' self-tests to cite `NUC-checks-run-by-nuc`
  (API-sensor-tests-cite-successor).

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

- docs/plan/nuc-0-15-0/05-this-repository-takes-up-0-15-0.md

## Mode

with the human: the release to take up is the human's choice, and the merge is theirs. It runs on
feat/nuc-0-16-0 in commits of its own, as the maintainer decided on 2026-12-27: one branch and one
pull request. The stop: a gate that stays red in two attempts on one cause.

It comes before the ADRs of ticket 01 are accepted, as the maintainer decided on 2026-12-27. It
leaves the links of those proposed ADRs alone: ticket 01 moves them at the acceptance.
