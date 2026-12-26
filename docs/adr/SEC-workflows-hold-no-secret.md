# SEC-workflows-hold-no-secret: The workflows use no stored secret, only `GITHUB_TOKEN` and OIDC with permissions set per job, held by a check that `nuc gate` runs

- **Status:** 🟢 accepted
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** every workflow under `.github/workflows/`, its `permissions`, and every reference to `secrets.` in them
- **Supersedes:** [SEC-no-stored-secrets](SEC-no-stored-secrets.md)

## Context

This ADR carries every clause of SEC-no-stored-secrets and changes only its enforcement. The
project takes up template release v0.15.0, which has no bash runner. `nuc gate` runs the checks
that `nuc.toml` declares, locally and in the job `checks`. The check of the workflows moves with
the other host checks of the project to `.github/scripts/`, beside the host scripts of the
template. The maintainer decided that move on 2026-12-25.

The rest of this section is the context of SEC-no-stored-secrets, as it stood.

The specification names tokens as an asset (*Threats*). The release publishes binaries, their
checksums, and attestations. It pushes a release commit and its tags
([OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md)). The short-lived
`GITHUB_TOKEN` and the workflow's OIDC token can do all of it. The project has no credential of
its own shape. The Dev Container Feature of `nuc` is published from `hivevm/features`, which pulls
each release. So no workflow here needs a token for another repository. The catalogue entry
*Secrets* fits the baseline to one developer with few credentials, all in GitHub's scanning
patterns. Secret scanning with push protection is among the repository settings `CONTRIBUTING.md`
lists.

## Decision

We will store no secret for this repository and have its workflows authenticate only with
`GITHUB_TOKEN` and OIDC, each job with the `permissions` it needs.

**Out of scope:** the tokens of the environments `nuc` runs in, which Q-10 and
[SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md) protect. A workflow that
needs a stored secret is a decision of its own.

## Latitude

None.

## Alternatives considered

- **A scanner in CI (gitleaks, TruffleHog)** — for credentials of the project's own shape. There
  are none, and push protection covers GitHub's.
- **A personal access token for the release** — long-lived and broader than the job needs. The
  `GITHUB_TOKEN` and OIDC suffice.
- **Keep the check under `scripts/host/github/`** — the template's host scripts live under
  `.github/scripts/` from v0.15.0. Two places for the scripts of one host split what one adapter
  holds.

## Sources / Prior art

- The catalogue entry [*Secrets*](../../.agents/skills/propose-adr/concepts/secrets.md) and its
  sources.
- The release notes of template release v0.15.0, on the runner that is gone and on
  `.github/scripts/`.

## Consequences

- Positive: no long-lived credential exists to leak. Each job holds only the permissions it names.
- Negative / trade-offs: a channel that needs a stored token, such as crates.io, needs a new
  decision first. So does a push into another repository, which is why `hivevm/features` pulls
  the releases.
- Follow-ups: none.

## Enforcement

`.github/scripts/check-workflows.sh` is a check that `nuc.toml` declares. `nuc gate` runs it,
locally and in the job `checks`. Its self-test `.github/scripts/test-check-workflows.sh` is
declared too and cites this ADR with `Verifies: SEC-workflows-hold-no-secret`. The check reads
every workflow under `.github/workflows/`. It fails on the word `secrets` other than as
`secrets.GITHUB_TOKEN`, on a `secrets:` key, and on a job without a `permissions` key of its own.
That no secret is stored in the repository's settings is outside the tree. The check of the
workflows holds the decision where the tree can.
