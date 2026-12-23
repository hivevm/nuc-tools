# Ticket: `nuc upgrade` crosses the cut and drops no line of a project

## What to build

An ADR of `nuc upgrade` across the cut is proposed first and handed to the maintainer. Then
`nuc upgrade` from v0.14.5 to v0.15.0 removes the template's scripts and the runner, moves each of
the project's own `run` lines into a check `nuc.toml` declares where it can, and names each line it
cannot move as a finding. It drops no line in silence.

## Acceptance criteria

- [ ] Given the ADR draft, when the maintainer has reviewed it, then its commit is named in the
  hand-off before any code against it.
- [ ] Given a project of v0.14.5 with an unchanged runner, when `nuc upgrade` runs to the pinned
  tree, then the scripts and the runner are gone, it exits 0, and `nuc gate` passes there.
- [ ] Given a runner with a project's own `run` line, when it runs, then the line becomes a check
  in `nuc.toml` with its label, and no runner is left.
- [ ] Given a line it cannot move, such as one with an operator, when it runs, then it exits 1 and
  names the line, and keeps what the ADR decides.
- [ ] Given a project's own script under `scripts/`, when it runs, then the script stays.

## Read first

- Touches: `src/upgrade.rs`, `src/config.rs`, `tests/contract.rs`, `docs/adr/`
- API-upgrade-from-v0-14-2; SEC-gate-judges-in-ci; API-gate-runs-runner-lists clause 13
- The skill `propose-adr`
- The golden path: the migrations `nuc upgrade` writes today
- The seam: the upgrade tests of `src/upgrade.rs` and the contract tests of `nuc upgrade`

## Blocked by

- docs/plan/release-without-scripts/02-tracer-the-list-of-v0-15-0.md

## Mode

with the human: the ADR is the maintainer's decision, and DEV-one-agent-one-ticket allows no
unattended work.
