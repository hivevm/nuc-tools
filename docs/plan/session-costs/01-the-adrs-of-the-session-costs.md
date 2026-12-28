# Ticket: The ADRs of the session costs

## What to build

Part of the release of nuc 0.16.2, as the maintainer decided on 2026-12-28. The decisions the
three forms need before any code, each proposed through the `propose-adr` skill
after the maintainer's answers, reviewed once by a fresh session, and accepted by the maintainer:

- the compact form of `nuc sense binding-adrs` (#265): its option, what it prints for the ADRs
  that name a path and for the prose ADRs, and how a session asks for one ADR's sections;
- the findings-only form of `nuc gate` and of the sensors (#267): its option, which lines it keeps,
  and which sensors take it;
- the hand-off written by a command (#266): its subcommand, what it reads and writes, what it
  refuses, the gate recording the seconds of its last run, and `ready` refusing `tokens -` where
  `nuc measure` can read the harness, which changes a port of the template's script.

## Acceptance criteria

- [ ] Given the three findings, when the maintainer has answered the questions of each, then each
      decision is a `proposed` ADR with its Enforcement naming the tests.
- [ ] Given the proposed ADRs, when a fresh session has reviewed them and the maintainer accepts
      them, then each is `accepted`, and a superseded one is flipped in the same change.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: API-sensors-ported-or-own, API-gate-runs-lists-per-release,
  API-command-line-explains-clauses, API-ready-judges-base-and-main, API-reads-outside-measure-alone
- Issues: #265, #266, #267

## Blocked by

- None (can start immediately once the plan is on main)

## Mode

with the human: each ADR needs the maintainer's answers and acceptance.
