# Ticket: `nuc sense binding-adrs` prints a compact report

## What to build

#265, as the accepted ADR of ticket 01 decides. An option of `nuc sense binding-adrs` prints the
sections only of the ADRs whose *Applies to* names a path of the change, lists the prose ADRs one
line each, and prints a named ADR's sections on request. The default stays the bash's, byte for
byte.

## Acceptance criteria

- [ ] Given a change of two paths that two ADRs name, and ADRs whose *Applies to* is prose, when the
      compact form runs, then it prints the sections of the two and one line per prose ADR.
- [ ] Given two named prose ADRs, when `--compact --adr <ID> --adr <ID>` runs, then the sections
      of both are printed.
- [ ] Given the default, when the parity cases run, then the report is the bash's, byte for byte.
- [ ] Given a fixture with ten prose ADRs and a change that two ADRs name, when the compact form
      runs, then it prints at most a quarter of the default's lines; on this repository, as a
      demo, two paths give at most a quarter of today's 650.

## Read first

- Touches: `src/sense/binding_adrs.rs`, `src/sense/binding_adrs/`, `src/shell/sense.rs`,
  `src/sense.rs`, `tests/contract.rs`, `tests/isolation.rs`, `README.md`
- ADRs: the ADR of the compact form from ticket 01, API-sensors-ported-or-own
- The golden path: the option `--sections` of the same sensor

## Blocked by

- docs/plan/session-costs/01-the-adrs-of-the-session-costs.md

## Mode

unattended once the ADR is accepted: the contract and parity tests decide it, it touches no
release and no remote, and the stop is a test that stays red in two attempts on one cause.
