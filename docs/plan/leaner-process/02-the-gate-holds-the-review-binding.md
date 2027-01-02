# Ticket: `nuc gate --ci` holds the review binding

## What to build

The tracer bullet of API-gate-ci-holds-review-binding. It starts once the maintainer has accepted
that ADR. `nuc gate --ci <target> <base> <head>` takes `--author <login>`. Where the call gives
it, the gate runs the check `history/review-binding` in-process beside the fixups check. It
decides in the order of clause 3 of the ADR: no pull request passes, a lost target stops with exit
2, a target other than `main` and the login `dependabot[bot]` pass, an
empty or unknown base or head stops with exit 2, and otherwise an unbound head fails as
`nuc sense review-binding --require` decides it. `nuc explain history/review-binding` prints its
reason. This repository does not pass `--author` yet: its CI runs a released `nuc`, which ticket 04
takes up.

## Acceptance criteria

- [ ] Given `--author` and a head that a hand-off binds, when `nuc gate --ci main <base> <head>`
  runs, then the check passes.
- [ ] Given `--author alice` and an unbound head, when the gate runs with target `main`, then it
  fails with `history/review-binding:unbound` and prints the sensor's report.
- [ ] Given an unbound head, when the gate runs with target `feat/x`, or with `--author
  dependabot[bot]`, then the check passes and says why.
- [ ] Given `--ci "" "" ""`, when the gate runs with `--author ""`, then the check passes as no pull
  request; given an empty target with a base, then the gate exits 2.
- [ ] Given target `main`, `--author alice`, and an empty base, when the gate runs, then it exits 2.
- [ ] Given `--ci` without `--author`, when the gate runs, then nothing changes from today (Q-6).
- [ ] Given `--author alice` without `--ci`, when the gate runs, then it exits 2 with its usage.
- [ ] The tests cite API-gate-ci-holds-review-binding with a `Verifies:` marker.

## Read first

- Touches: `src/shell/gate.rs`, `src/gate.rs`, `src/explain.rs`,
  `src/sense/review_binding.rs`, `tests/`
- API-gate-runs-lists-at-floor §6 and API-review-binding-fails-unbound;
  `.github/scripts/check-review-binding.sh` for the cases the script decides today.
- The fixups check `history/fixups` in `src/gate.rs` and its tests as the golden path.

## Blocked by

- None (can start immediately)

## Mode

with the human: the fail-closed path of the gate is a protected part (DEV-fresh-review-but-routine).
