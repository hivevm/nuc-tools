# Ticket: The floor at template v0.16.0, and the parity harness goes

## What to build

The tracer bullet of the plan, and first, so that every later ticket reads no release before
v0.16.0. The parity harness goes with it, since its one tree, the last runner of v0.15.0, is one
the floor refuses.

As the ADRs of ticket 01 say:

- each command that decides a tree refuses one of v0.15.x with exit 2 and the keys of the floor.
  The refusal names `nuc` 0.15.0 as the release that takes it up to v0.16.0. The hooks refuse too;
- `nuc upgrade` takes a tree from v0.16.0 on to a later release only;
- the paths only v0.15.0 needs go, with each table, constant, and test that only they need;
- the parity harness goes: its script, its self-test and libraries, and the job `parity` of the
  second workflow. Its declared checks in `nuc.toml`, its corpus and scenarios, its stamp, and the
  take-up replay of `CONTRIBUTING.md` go too. The copied fixture tables stay;
- the required checks of `CONTRIBUTING.md` drop `parity`, and the hand-off asks the human to drop
  it from the ruleset on `main`;
- a draft of the lines of the specification that name the parity corpus: G-1, G-9, Q-1, Q-2, and
  Q-6. It is a commit of its own, which the human lands with the merge or drops.

## Acceptance criteria

- [ ] Given a tree whose README names v0.15.0, when each command that decides a tree runs, then
      it refuses with its key and names `nuc` 0.15.0.
- [ ] Given a tree of v0.16.0 or v0.17.0, when the tests run, then every verdict of the copied
      tables is as before.
- [ ] Given the tree, when it is searched for the harness, then no script, job, declared check,
      corpus file, or text in force names it, but the record of its ADRs.
- [ ] Given `CONTRIBUTING.md` and the workflows, when `github/check-lists` runs, then the required
      checks match the jobs.
- [ ] Given the hand-off, when it is read, then it names each removed test with its reason, the
      lines of code removed, and the minutes each push saves.

## Read first

- Touches: `src/placement.rs`, `src/upgrade.rs`, `src/shell/upgrade.rs`, `src/rules/`,
  `src/gate/lists.rs`, `src/hook.rs`, `tests/releases.rs`, `tests/contract.rs`,
  `scripts/check-parity.sh`, `scripts/test-check-parity.sh`, `scripts/lib/`, `tests/parity/`,
  `.github/workflows/parity-and-platforms.yml`, `nuc.toml`, `CONTRIBUTING.md`,
  `docs/SPECIFICATION.md`, `docs/ARCHITECTURE.md`
- The ADRs ticket 01 lands for the floor and the harness, and those they supersede
- The golden path: the floor of v0.15.0 in the history of this repository, ticket 02 of nuc-0-15-0
- The seam: the floor's contract tests and the placement's tests

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the ruleset and
the merge are the human's. The stop: two red runs of the gate on one cause.

It builds against the proposed ADRs of ticket 01, which two rounds of review read. Their acceptance
comes with ticket 12, after this ticket and ticket 03, as the maintainer decided on 2026-12-27. So
ticket 01 cannot block it. A change the human makes at the acceptance comes back to this ticket's
code.
