# Ticket: The floor at template v0.15.0

## What to build

The tracer bullet of the plan, and first, so that every later ticket reads no release before
v0.15.0 and its pushes wait for one parity tree, not the whole corpus.

`nuc` decides template releases from v0.15.0 on, as the floor's ADR says:

- each command that decides a tree refuses one of a release before v0.15.0, and names `nuc`
  0.14.0 as the release that takes it up to v0.15.0;
- the behaviour of each rule, sensor, and hook under a release up to v0.14.5 goes, with each
  table, constant, fixture, and test that only those releases need;
- `nuc upgrade` across the cut goes;
- the parity harness keeps the tree of the last runner of v0.15.0 alone; its hook scenarios on the
  bash hooks of v0.11.1 and the trees of v0.14.x and of derived projects go, with the shards and
  the self-test cases that only they need.

## Acceptance criteria

- [ ] Given a tree whose README names v0.14.5, when `nuc check`, `nuc gate`, `nuc hook`, and
      `nuc upgrade` run, then each refuses with its key and names `nuc` 0.14.0.
- [ ] Given the copied tables of the last runner, when the tests run, then every verdict on a tree
      of v0.15.0 or later is as before.
- [ ] Given the parity harness, when it runs, then it compares the tree of the last runner of
      v0.15.0 alone, and passes.
- [ ] Given the hand-off, when it is read, then it names each removed test with its reason, and the
      lines of code and the seconds of the gate the floor saves.

## Read first

- Touches: `src/placement.rs`, `src/rules/`, `src/gate/`, `src/upgrade/across.rs`,
  `src/hook.rs`, `tests/parity/`, `scripts/check-parity.sh`, `scripts/test-check-parity.sh`,
  `scripts/lib/`, `.github/workflows/parity-and-platforms.yml`, `docs/ARCHITECTURE.md`
- The ADRs ticket 01 lands for the floor, and those it supersedes
- The floor of v0.14.2 in the history of this repository, as the shape of such a removal

## Blocked by

- docs/plan/nuc-0-15-0/01-the-adrs-of-0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
