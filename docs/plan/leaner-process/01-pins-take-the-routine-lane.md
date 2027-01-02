# Ticket: Pins and the Dev Container's lock take the routine lane

## What to build

The ticket starts once the maintainer has accepted DEV-fresh-review-but-routine. That
acceptance flips DEV-one-agent-one-ticket
to superseded and moves its citations by `nuc remap`. `[lanes]` of `nuc.toml` then names two
routine paths, the Dev Container's lock and the gate's pin under `release/gate/`. Its comment says
why, and that `Cargo.lock` stays reviewed as a protected part. A test reads `[lanes]` of this
repository and fails where a routine path names a protected part. The next bump of either path is
the demo: its hand-off names `Lane: routine`, and `nuc branch ready` accepts it without a review.

## Acceptance criteria

- [ ] Given the new `[lanes]`, when a branch changes only `.devcontainer/devcontainer-lock.json`,
  then `nuc branch ready` accepts a hand-off with `Lane: routine`.
- [ ] Given the new `[lanes]`, when a branch changes `Cargo.lock` as well, then
  `nuc branch ready` refuses `Lane: routine` with the reason `lane`.
- [ ] Given a `nuc.toml` whose routine paths name `Cargo.lock` or a workflow, when the test runs,
  then it fails and names the path. The test cites DEV-fresh-review-but-routine with a
  `Verifies:` marker.

## Read first

- Touches: `nuc.toml`, `docs/adr/DEV-fresh-review-but-routine.md`,
  `docs/adr/DEV-one-agent-one-ticket.md`, `docs/adr/README.md`, `tests/`
- NUC-changes-take-three-lanes §1 and its *Latitude*.
- The tests of the lane in `src/branch/ready.rs`, as the golden path of a lane check.

## Blocked by

- None (can start immediately)

## Mode

with the human: the acceptance is the maintainer's, and the lanes decide which changes the
maintainer never sees reviewed.
