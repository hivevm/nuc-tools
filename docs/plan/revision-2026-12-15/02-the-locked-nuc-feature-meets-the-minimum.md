# Ticket: A check fails where the Dev Container locks a `nuc` older than the minimum

## What to build

`scripts/check-gates.sh` fails where `release/gate/VERSION`, the `nuc` CI installs, is older than
the `minimum` of `nuc.toml`. Nothing compares the other installation, the Feature
`ghcr.io/hivevm/features/nuc` that `.devcontainer/devcontainer-lock.json` locks, with that
minimum. The rule `devcontainer/nuc` of `scripts/check-devcontainer.sh` checks only that the
definition names the Feature.

Evidence: #149, review 1 of ticket 10, must-fix M1. A commit of that branch, before its rebuild by
topic, raised the `minimum` to 0.3.0 while the lock still named the Feature at 0.2.2. A Dev
Container rebuilt from that commit installs a `nuc` that the shims refuse as older than the
minimum, so every hook refuses. Every check passed on that commit. The branch was rebuilt so that
the lock moves with the minimum, and both landed together in 111202b. A check would have caught
it, and so it becomes one, as
[`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) asks.

`scripts/check-gates.sh` gains the comparison beside the one it makes for `release/gate/VERSION`:
it fails where the `version` of the entry of the Feature `nuc` in the lock is older than the
`minimum`, and where the definition names the Feature and the lock has no entry for it. It passes
where the Dev Container names no Feature `nuc`. The cases go into a table under `scripts/fixtures/`
before the code, which `scripts/test-check-gates.sh` reads (`docs/CONVENTIONS.md`, *A check's
cases are a table*).

The same gap stands in the template's `scripts/check-devcontainer.sh` for every project that locks
the Feature. The design revision of 2026-12-15 drafted that finding for the template, and the
maintainer sends it or not; this ticket does not wait for it.

Made from the backlog entry `docs/backlog/locked-nuc-feature-below-minimum.md`, deleted with this
ticket.

## Acceptance criteria

- [ ] Given a lock that names the Feature `nuc` at 0.2.2 and a `minimum` of 0.3.0, when
  `scripts/check-gates.sh` runs, then it fails and names the lock, both versions, and the rule.
- [ ] Given the lock at the minimum or above, when it runs, then it passes.
- [ ] Given a definition that names the Feature `nuc` and a lock without its entry, when it runs,
  then it fails.
- [ ] Given a definition without the Feature `nuc`, when it runs, then this comparison reports
  nothing.
- [ ] Given the cases above, when `scripts/test-check-gates.sh` runs, then it reads them from a
  table under `scripts/fixtures/` and each passes.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes.

## Read first

- Touches: `scripts/check-gates.sh`, `scripts/test-check-gates.sh`, `scripts/fixtures/`,
  `docs/ARCHITECTURE.md` (*Gates*, the list of what `scripts/check-gates.sh` fails on)
- SEC-gates-switch-per-check, OPS-dev-container-carries-and-reaches, NUC-checks-are-bash
- `docs/CONVENTIONS.md`: *A check's cases are a table*

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the lock's
`version` is no plain `X.Y.Z`, such as a tag of one or two parts, the session names the form and
asks the human whether the check refuses it or reads it as a floor.
