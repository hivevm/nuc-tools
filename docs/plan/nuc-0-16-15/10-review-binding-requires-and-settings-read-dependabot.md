# Ticket: `review-binding` fails under `--require`, and `repo-settings` reads Dependabot

## What to build

Two ported sensors each gain one thing. The two fit one session together, so they are one ticket.

- **`nuc sense review-binding --require`** exits 1 where the report finds no hand-off commit, or a
  commit that changes the tree after the reviewed one. Its report keeps its bytes. This is check 6
  of #332, decided by the ADR drafted as `API-review-binding-requires-a-binding-review`.
- **`nuc sense repo-settings`** asks `gh` two more calls, `repos/<repo>/vulnerability-alerts` and
  `repos/<repo>/automated-security-fixes`. It reports each as a point, expected on, after the three
  points of today. This is check 7 of #332 and #325, decided by the ADR drafted as
  `API-repo-settings-reads-dependabot`.
- `CONTRIBUTING.md` of this repository names both Dependabot settings under *Repository settings*.

## Acceptance criteria

- [ ] Given a branch whose hand-off binds the head, when `review-binding --require` runs, then it
      exits 0 with the report unchanged.
- [ ] Given a commit that changes the tree after the hand-off, or no hand-off, when it runs with
      `--require`, then it exits 1.
- [ ] Given a stand-in `gh` that reports both Dependabot settings off, when `repo-settings` runs,
      then it names both as differing, and exits 0.
- [ ] Given a stand-in `gh` whose Dependabot calls fail, when it runs, then it reports both as
      settings it cannot read.
- [ ] Given a stand-in `gh` with every setting on, when it runs, then the three points of today
      keep their bytes. The two new ones follow.

## Read first

- Touches: `src/sense/review_binding.rs`, `src/sense/review_binding/`, `src/sense/repo_settings.rs`,
  `src/sense/repo_settings/`, `src/shell/`, `tests/contract.rs`, `CONTRIBUTING.md`
- The two ADRs drafted for checks 6 and 7; the successor of API-sensors-ported-pass-take-ups;
  SEC-checks-and-gh-spawned-directly for how `gh` is spawned.
- hivevm/ocelli `.github/scripts/check-hand-off.sh` and `sensor-dependabot-settings.sh`.
- The seams: the unit tests of both cores, and the contract tests of `repo-settings` on a stand-in
  `gh`.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
