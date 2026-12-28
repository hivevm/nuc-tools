# SEC-action-shas-checked-by-nuc: The workflows reference every action by full commit SHA with a version comment, kept current by Dependabot and held by `nuc sense action-refs --require sha`

- **Status:** ⚪ superseded by SEC-action-shas-declared-in-toml
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, and the run of `nuc sense action-refs --require sha` by `.github/scripts/check-action-refs.sh`, which `nuc.toml` declares as a check
- **Supersedes:** [SEC-actions-pinned-by-sha](SEC-actions-pinned-by-sha.md)

## Context

This ADR carries every clause of SEC-actions-pinned-by-sha and changes only the program behind
its gate. The project takes up template release v0.15.0. That release has no bash runner and no
template sensor under `scripts/`. `nuc gate` runs the checks that `nuc.toml` declares, and
`nuc sense action-refs` is the port of the template's sensor of the action references. The
project's host checks move to `.github/scripts/`, beside the host scripts of the template. The
maintainer decided that move on 2026-12-25.

The rest of this section is the context of SEC-actions-pinned-by-sha, as it stood.

A compromised release pipeline is a threat to every derived project (*Threats*). The release
workflow of this repository holds a token that publishes releases, pushes the release commit and
its tags, and writes attestations
([OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md)). Every `uses:` line runs
third-party code with it. Q-3 puts the supply chain third among the quality goals. The template
ships its workflows with first-party actions by major version tag and Dependabot configured.

The catalogue entry *Action references* fits a major tag to first-party actions and few
maintainers. It fits a full commit SHA to a release pipeline or a token with write access. A tag
can be repointed and runs in CI before anyone sees a diff, as the tags of
`tj-actions/changed-files` were. SHA pins without a tool that updates them freeze security fixes
out.

## Decision

We will pin every action the workflows run to its full commit SHA with a version comment, kept
current by Dependabot and gated by `nuc sense action-refs`.

- **Form:** `owner/action@<40-hex SHA> # vX.Y.Z`. A `docker://` image carries an explicit tag.
  Local actions (`./…`) are exempt.
- **Updates:** `.github/dependabot.yml` keeps the `github-actions` ecosystem, which updates a pin
  with its comment. It adds the `devcontainers` ecosystem for the Features and the `cargo`
  ecosystem. So the crates arrive as pull requests that `scripts/check-deps.sh` audits
  ([OPS-toolchain-checks-declared-for-gate](OPS-toolchain-checks-declared-for-gate.md)).
- **Gate:** `.github/scripts/check-action-refs.sh` runs `nuc sense action-refs --require sha`.
  `nuc.toml` declares it as a check, and `nuc gate` runs it, locally and in the job `checks`.

**Out of scope:** how derived projects reference the Action of this repository and the Feature of
`nuc`, which [OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md) decides. Workflow
audits beyond the form of the reference, such as zizmor's, are out of scope too.

## Latitude

None.

## Alternatives considered

- **Major version tag with Dependabot** — what the template ships. Fixes arrive without a pull
  request, but a repointed tag runs with the release token before anyone sees it.
- **Tags for `actions/*`, SHAs for every other owner** — the check needs a list of trusted owners,
  and the release token is as exposed to a repointed first-party tag.
- **pinact instead of Dependabot** — a second tool where Dependabot, already configured, updates
  the pins with their comments.
- **A declared check that runs `nuc sense action-refs --require sha` itself** — no script to
  keep. But the check's self-test and its `Verifies:` marker live in the script, and the ADR
  would lose its one citation with it.
- **A copy of the template's sensor at v0.14.5** — a second implementation beside the port, which
  the parity harness already holds equal to the bash.

## Sources / Prior art

- The catalogue entry
  [*Action references*](../../.agents/skills/propose-adr/concepts/action-references.md) and its
  sources, among them GitHub's *Security hardening for GitHub Actions* and advisory
  GHSA-mrrh-fwg8-r2c3 on `tj-actions/changed-files`.
- The release notes of template release v0.15.0, on the sensors as `nuc sense <name>`.

## Consequences

- Positive: every change of the code that runs with the release token is a reviewed diff (Q-3).
- Negative / trade-offs: fixes within a major arrive as Dependabot pull requests to review, not by
  themselves. The workflows read less easily, which the version comment offsets. The check needs
  `nuc` on the path, as every hook does.
- Follow-ups: a workflow audit such as zizmor, if a design revision finds a mistake it would have
  caught.

## Enforcement

`nuc gate` runs `.github/scripts/check-action-refs.sh`, which runs
`nuc sense action-refs --require sha`, locally and in the job `checks` of `checks.yml`. It fails
on every reference in another form. It cites this ADR with
`Verifies: SEC-action-shas-checked-by-nuc`.
