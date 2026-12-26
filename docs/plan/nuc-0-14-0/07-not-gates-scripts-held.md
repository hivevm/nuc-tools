# Ticket: `github/check-lists` holds the scripts of the workflows under `not_gates`

## What to build

On a tree held to the list, `github/check-lists` reads each script that a workflow under
`not_gates` runs (#220). It holds the script to a `run` value of a `[[check]]` table, or to an
entry of the carried list. It reports a script that neither names at `nuc.toml`, with the reason
`unrun`, as the runner's check did at the runner. A tree of a release with bash decides as its bash
does. The branch deletes the backlog entry nothing-holds-the-scripts-of-not-gates.

## Acceptance criteria

- [ ] Given `release.yml` under `not_gates` running `scripts/release.sh`, and no table that
      runs it, when `nuc check` runs on v0.15.0, then it fails at `nuc.toml` with
      `github/check-lists:unrun`, naming the script.
- [ ] Given a table whose `run` names `scripts/release.sh`, when it runs, then it passes.
- [ ] Given a script that the carried list runs, when it runs, then it passes.
- [ ] Given the same tree as v0.14.5 with a runner, when it runs, then it decides as the bash of
      v0.14.5 does (a pin).
- [ ] Given the case in `tests/tables.cases`, when `tests/tables.rs` runs, then the row carries
      "decided by" with its ADR.
- [ ] Given this repository's tree, when `nuc check` of the branch runs, then its four workflows
      under `not_gates` pass, or each finding is fixed in the same branch.

## Read first

- Touches: `src/rules/github_check_lists.rs`, `src/check_lists.rs`, `tests/tables.cases`,
  `docs/backlog/nothing-holds-the-scripts-of-not-gates.md`
- API-not-gates-scripts-held, API-toml-names-no-gate-workflows,
  OPS-toolchain-checks-declared-for-gate §9
- The golden path: the hold of the runner's `# Not a gate:` lines in the same rule
- The seam: the rule's unit tests and the copied tables

## Blocked by

- docs/plan/nuc-0-14-0/01-the-adrs-of-0-14-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause, or a parity row the ADR does not name.
