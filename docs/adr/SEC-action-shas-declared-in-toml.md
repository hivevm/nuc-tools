# SEC-action-shas-declared-in-toml: The workflows reference every action by full commit SHA with a version comment, kept current by Dependabot and held by `nuc sense action-refs --require sha`, which `nuc.toml` declares directly

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** every `uses:` line under `.github/workflows/`, `.github/dependabot.yml`, the table of `nuc.toml` that declares `nuc sense action-refs --require sha` as a check, and `.github/scripts/check-action-refs.sh`, its self-test, and their two `[[check]]` tables, which go
- **Supersedes:** [SEC-action-shas-checked-by-nuc](SEC-action-shas-checked-by-nuc.md)

## Context

This ADR carries every clause of SEC-action-shas-checked-by-nuc and changes only the program
behind its gate. That ADR had `.github/scripts/check-action-refs.sh` run
`nuc sense action-refs --require sha`. Besides its bash floor and its root handling, the script
does nothing else, and its self-test runs fixtures through that one command. The tests of `nuc`
already decide the command's exits on such fixtures. The wrapper, its self-test, and their two
declared checks cost two bash scripts and a self-test on every run of the gate
(hivevm/nuc-tools#248).
mbrigl/imedge declares the command in its `nuc.toml` directly.

SEC-action-shas-checked-by-nuc rejected a declared check without the script: the self-test and
the `Verifies:` marker lived in the script, and the ADR would have lost its one citation. A
marker may stand in any file git does not ignore that is not Markdown, `nuc.toml` among them. So
the comment above the table carries it, beside the test of `nuc` that decides the exit of the
command.

The rest of this section is the context of SEC-action-shas-checked-by-nuc, as it stood.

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
  ([OPS-toolchain-checks-held-without-parity](OPS-toolchain-checks-held-without-parity.md)).
- **Gate:** `nuc.toml` declares `nuc sense action-refs --require sha` as a check, and `nuc gate`
  runs it, locally and in the job `checks`. No script wraps it.

**Out of scope:** how derived projects reference the Action of this repository and the Feature of
`nuc`, which [OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md) decides. Workflow
audits beyond the form of the reference, such as zizmor's, are out of scope too.

## Latitude

None.

## Alternatives considered

- **Keep the wrapper script and its self-test** — what SEC-action-shas-checked-by-nuc decided.
  The marker lives in the script. But the script adds nothing to the command, and its self-test
  repeats the tests of `nuc`.
- **Major version tag with Dependabot** — what the template ships. Fixes arrive without a pull
  request, but a repointed tag runs with the release token before anyone sees it.
- **Tags for `actions/*`, SHAs for every other owner** — the check needs a list of trusted owners,
  and the release token is as exposed to a repointed first-party tag.
- **pinact instead of Dependabot** — a second tool where Dependabot, already configured, updates
  the pins with their comments.
- **A copy of the template's sensor at v0.14.5** — a second implementation beside the port.

## Sources / Prior art

- The catalogue entry
  [*Action references*](../../.agents/skills/propose-adr/concepts/action-references.md) and its
  sources, among them GitHub's *Security hardening for GitHub Actions* and advisory
  GHSA-mrrh-fwg8-r2c3 on `tj-actions/changed-files`.
- The release notes of template release v0.15.0, on the sensors as `nuc sense <name>`.
- hivevm/nuc-tools#248, and the `nuc.toml` of mbrigl/imedge, which declares the command directly.

## Consequences

- Positive: every change of the code that runs with the release token is a reviewed diff (Q-3).
  Two bash scripts and a self-test per run of the gate go.
- Negative / trade-offs: fixes within a major arrive as Dependabot pull requests to review, not by
  themselves. The workflows read less easily, which the version comment offsets. The check needs
  `nuc` on the path, as every hook does. No self-test of this repository runs the command on
  fixtures; the tests of `nuc` do, before each release of it, and the gate runs the release
  `release/gate/` pins.
- Follow-ups: a workflow audit such as zizmor, if a design revision finds a mistake it would have
  caught.

## Enforcement

`nuc gate` runs the check `nuc.toml` declares, `nuc sense action-refs --require sha`, locally and
in the job `checks` of `checks.yml`. It fails on every reference in another form. The comment
above its table cites this ADR with `Verifies: SEC-action-shas-declared-in-toml`. So does the test
of `tests/contract.rs` that has `--require sha` exit 1 on a reference by major tag.
