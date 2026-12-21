# Ticket: The three ADRs are in force, and the next release of `nuc` is ready to cut

## What to build

The maintainer accepts the three ADRs, each by its identifier. The same change supersedes the three
old ones and moves every citation, as section 5 of the `propose-adr` skill says. The overview and
the version follow. The release itself is cut after the merge, as every release is.

## Acceptance criteria

- [ ] Given the maintainer's word on each of API-gate-runs-without-runner,
  API-hook-checks-without-runner, and SEC-gate-may-judge-in-ci, when the change lands, then each is
  accepted and its predecessor is superseded by it.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-traceability.sh` run, then
  no citation outside `docs/adr/` names an old one without its successor, and a test cites each new
  one.
- [ ] Given the shims, when the change moves the citation in their comments, then only comments
  differ, `.githooks/` and `.githooks/nuc.blobs` stay as they are, and the hand-off names the new
  blob of each shim for the notes of the release.
- [ ] Given `docs/ARCHITECTURE.md`, when a reader looks up `nuc gate` and `nuc hook`, then it says
  what they do with `--ci` and without a runner, as tickets 02, 05, and 06 left it.
- [ ] Given the version of the crate, when it is raised, then it is a minor, as
  OPS-nuc-version-by-change decides.

## Read first

- Touches: `docs/adr/`, `docs/ARCHITECTURE.md`, `Cargo.toml`, `Cargo.lock`, `shims/`, and each file
  that cites one of the three old ADRs
- The `propose-adr` skill, section 5
- OPS-nuc-version-by-change: *Decision*
- The golden path: the commit `7a0cf56b`, which accepted the blob ADRs and moved their citations

## Blocked by

- docs/plan/gate-without-runner/03-ci-selects-self-tests-as-the-runner.md
- docs/plan/gate-without-runner/04-one-ci-step-for-every-declared-check.md
- docs/plan/gate-without-runner/06-a-hook-checks-without-a-runner.md

## Mode

with the human: only the maintainer accepts an ADR. The stop: without their word on all three, the
session changes no status.
