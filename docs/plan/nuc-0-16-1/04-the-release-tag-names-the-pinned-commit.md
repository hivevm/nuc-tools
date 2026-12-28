# Ticket: The release tag names the commit that carries the pinned checksums

## What to build

Milestone 0.16.1, #252. As the accepted successor of
OPS-feature-in-hivevm-features (now OPS-release-tag-on-pinned-commit) decides, the release workflow
starts on the trigger tag `source/vX.Y.Z` and makes `vX.Y.Z` name the commit that carries
`release/pinned/`, from 0.16.1 on. It writes no `pinned/vX.Y.Z` from then on. A project that pins
`hivevm/nuc-tools@<sha> # vX.Y.Z` and lets Dependabot move the pin installs `nuc` after every
update. The tags of earlier releases stay, and the README says from which release a SHA pin works.
The architecture overview, which describes the tag on the source commit, reads as the release does.

Notes on the workflow, from the review of the ADR:

- `gh release create --verify-tag` goes, or moves after the push of `vX.Y.Z`: the tag does not exist
  when the draft is made from the source commit.
- `github.ref_name` is `source/vX.Y.Z`, so the workflow strips the prefix before
  `release/version.sh` and the steps that name the release.
- The workflow refuses a version whose `vX.Y.Z` exists already, before it builds.
- The workflow publishes the release before it moves `vN`, so a failed run leaves no `vN` on a
  draft.
- `docs/GLOSSARY.md` names `pinned/vX.Y.Z` for the release commit; it names `vX.Y.Z` and the trigger
  tag instead.

## Acceptance criteria

- [ ] Given the release tooling's self-test, when it runs, then a release ends with
      `source/vX.Y.Z` on the source commit, `vX.Y.Z` on the release commit, the major tag as the
      ADR decides, and no `pinned/vX.Y.Z`.
- [ ] Given `scripts/test-release.sh`, when it runs, then it fails a version step that lets an
      existing `vX.Y.Z` through, a workflow that moves `vN` before it publishes, a `build.rs`, and
      an `include_str!` or `include_bytes!` of `release/pinned/`.
- [ ] Given a dispatch of `release-test.yml` on the branch, when it runs, then it passes on all four
      targets.
- [ ] Given a binary built for 0.16.1 as the release test builds it, when `gh attestation verify
      --signer-workflow` checks it as the README says, then it is accepted.
- [ ] Given the README, when a SHA-pinning project reads it, then it names the pin form that
      Dependabot keeps installable, and that it works from release 0.16.1 on.
- [ ] Given `docs/ARCHITECTURE.md`, when it describes the release, then it names the commit the tag
      names as the ADR decides.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #252 carries
      a status comment that names the pull request.

## Read first

- Touches: `.github/workflows/release.yml`, `release/pin.sh`, `release/move-major.sh`,
  `release/version.sh`, `scripts/test-release.sh`, `action.yml`, `README.md`,
  `docs/ARCHITECTURE.md`, `docs/GLOSSARY.md`
- ADRs: the successor of OPS-feature-in-hivevm-features (now OPS-release-tag-on-pinned-commit) from
  ticket 01, SEC-workflows-hold-no-secret, OPS-nuc-minor-names-its-floor
- Issue: #252, and the installers of hivevm/comb and hivevm/ocelli it describes (read only)

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the release tooling's self-test and a dispatch of the
release test decide it; the workflow itself runs only at the release, which stops before the tag.
The stop is a test that stays red in two attempts on one cause.
