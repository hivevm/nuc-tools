# Ticket: propose the superseding ADRs the switch needs

## What to build

Three ADRs, each proposed through `propose-adr` and handed to the maintainer before the tickets
that build on them:

- a successor of API-hook-contract-keyed-shims: on answer 3, the shims of `pre-commit` and
  `pre-push` run `nuc gate --changed`; on answer 4, and in `pre-merge-commit`, the documentation
  check runs through `nuc gate`, in a form this ADR decides, such as an option that runs one line
  of the list;
- a successor of API-command-line-with-sense: the keys and syntax of `nuc.toml` that declare a
  check, a label and an argument vector, within the TOML subset `nuc` reads without a crate;
- a successor of SEC-gates-switch-per-check: its first clause holds the narrowing back until a
  released `nuc` reaches parity for every check the gates run; the successor lets the hooks run the
  checks `nuc` ports, held by the parity harness, and keeps every other clause.

Each restates what its predecessor decided and still holds.

## Acceptance criteria

- [ ] Given each successor, when the documentation check runs, then it passes, with each
  predecessor named in `Supersedes` and its index row added.
- [ ] Given each successor, when the plain-rules sensor runs alone, then it names no long sentence
  in its *Decision* or *Enforcement*.
- [ ] Given the hand-off, when the maintainer reads it, then it names each path a successor drops
  from its predecessor's *Applies to*, with the reason.

## Read first

- Touches: `docs/adr/`
- API-hook-contract-keyed-shims, API-command-line-with-sense, SEC-gates-switch-per-check, read
  whole; API-gate-runs-check-all-list; SEC-gate-runs-declared-commands
- The skill `propose-adr`, steps 3 and 4

## Blocked by

- None (can start immediately)

## Mode

with the human: the maintainer alone decides ADRs (DEV-one-agent-one-ticket). The stop: each ADR is
proposed and handed off; nothing is implemented against it here.
