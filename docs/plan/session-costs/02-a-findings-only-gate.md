# Ticket: `nuc gate` prints its findings alone

## What to build

#267, as the accepted ADR of ticket 01 decides. `nuc gate` takes an option that prints only the
findings, the skipped checks, and the one summary line; the sensor lines the gate prints follow
it. `nuc sense` is unchanged. The default and `--verbose` stay as they are.

## Acceptance criteria

- [ ] Given a green tree, when `nuc gate` runs with the option, then it prints the summary line
      alone, and exits as without it.
- [ ] Given a tree with a finding and a skipped check, when it runs with the option, then it prints
      the finding, the skipped check, and the summary line, and no line of a check that passed.
- [ ] Given the default and `--verbose`, when the tests run, then their output is as before.
- [ ] Given `--findings` with `--verbose`, `--ci`, or `--only`, when the gate runs, then it acts as
      the ADR of ticket 01 decides.
- [ ] Given `nuc sense <name>`, when it runs, then its output is as before.

## Read first

- Touches: `src/gate.rs`, `src/shell/gate.rs`, `tests/contract.rs`, `tests/isolation.rs`,
  `README.md`
- ADRs: the ADR of the findings-only form from ticket 01, API-gate-runs-lists-per-release
- The golden path: the gate's `--verbose`

## Blocked by

- docs/plan/session-costs/01-the-adrs-of-the-session-costs.md

## Mode

unattended once the ADR is accepted: the contract tests decide it, it touches no release and no
remote, and the stop is a test that stays red in two attempts on one cause.
