# Ticket: The release tag names the commit that carries the pinned checksums

## What to build

Milestone 0.16.1, #252. As the accepted successor of OPS-feature-in-hivevm-features decides, the
release workflow makes `vX.Y.Z` name the commit that carries `release/pinned/`, from 0.16.1 on. A
project that pins `hivevm/nuc-tools@<sha> # vX.Y.Z` and lets Dependabot move the pin installs `nuc`
after every update. The tags of earlier releases stay, and the README says from which release a SHA
pin works. The architecture overview, which describes the tag on the source commit, reads as the
release does.

## Acceptance criteria

- [ ] Given the release tooling's self-test, when it runs, then a release ends with `vX.Y.Z`,
      `pinned/vX.Y.Z`, and the major tag as the ADR decides.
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
  `release/version.sh`, `action.yml`, `README.md`, `docs/ARCHITECTURE.md`
- ADRs: the successor of OPS-feature-in-hivevm-features from ticket 01,
  SEC-workflows-hold-no-secret, OPS-nuc-minor-names-its-floor
- Issue: #252, and the installers of hivevm/comb and hivevm/ocelli it describes (read only)

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the release tooling's self-test and a dispatch of the
release test decide it; the workflow itself runs only at the release, which stops before the tag.
The stop is a test that stays red in two attempts on one cause.
