# Ticket: The ADRs of the session costs

## What to build

Part of the release of nuc 0.16.2. The maintainer's decisions of 2026-12-28, each written as an ADR
through the `propose-adr` skill, reviewed once by a fresh session, and accepted by the maintainer:

- #265: `nuc sense binding-adrs --compact` prints the sections only of the ADRs whose *Applies to*
  names a path of the change, and the prose ADRs one line each; a repeatable `--adr <ID>` prints a
  named ADR's sections. The default stays the bash's, byte for byte.
- #267: `nuc gate --findings` prints the findings, the skipped checks, and the summary line; the
  sensor lines the gate prints follow it; `nuc sense` is unchanged. The ADR decides how it combines
  with `--verbose`, `--ci`, and `--only`.
- #266: `nuc branch handoff <draft>` writes the hand-off commit from a draft, with its trailers and
  its Measures line, and refuses before the commit what `ready` would refuse; it checks no budget
  line. The gate records the seconds of its last run, where the ADR decides. `nuc branch ready`
  refuses `tokens -` only where `nuc measure` can read the harness's transcripts of the branch.

## Acceptance criteria

- [ ] Given the maintainer's decisions of 2026-12-28, when this ticket runs, then each decision is a
      `proposed` ADR whose Enforcement names its tests.
- [ ] Given the proposed ADRs, when a fresh session has reviewed them and the maintainer accepts
      them, then each is `accepted`, and a superseded one is flipped in the same change.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: API-sensors-ported-or-own, API-gate-runs-lists-per-release,
  API-command-line-explains-clauses, API-ready-judges-base-and-main, API-reads-outside-measure-alone
- Issues: #265, #266, #267

## Blocked by

- None (can start immediately)

## Mode

with the human: each ADR needs the maintainer's answers and acceptance.
