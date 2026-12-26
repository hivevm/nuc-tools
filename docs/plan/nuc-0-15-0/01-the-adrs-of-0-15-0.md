# Ticket: The ADRs of nuc 0.15.0

## What to build

Proposed ADRs, written through `propose-adr`, one decision each:

1. **The floor.** A successor of API-releases-nuc-knows: `nuc` decides template releases from
   v0.15.0 on, v0.16.0 among them, and refuses an earlier tree with a message that names `nuc`
   0.14.0 as the release that takes it up to v0.15.0. The parity harness keeps the tree of the
   last runner of v0.15.0 alone. With it, the supersession, or the narrowing, of each accepted ADR
   that decides only the releases before v0.15.0. The ticket lists every clause those ADRs carry
   and where each goes: into the successor, into another ADR in force, or nowhere, with the reason.
2. **Under DEV-checks-change-here-after-bash §2**, three ADRs, each with its rule ID and its first
   release:
   - `traceability/sensor-tests` accepts a self-test that cites the successor of
     NUC-checks-are-bash where the tree's copy of the old ADR reads superseded by it (#229,
     point 1);
   - `budget/list` asks a line only of each `NUC-` ADR in force (#229, point 2);
   - `shell/mode` holds `.github/scripts/*.sh` too (#229, point 4).
3. **`nuc upgrade`.** A successor of the ADR in force for the take-up from v0.15.0 on, or an ADR of
   its own: no path under `docs/plan/` or `docs/backlog/` of a template release is written; each
   is listed with the key `upgrade/file:template`. The set read from the release is its rejected
   alternative, with the template's reasons of #231.
4. **`files`.** The ticket reads SEC-gate-executes-declared-checks and says whether skipping a
   path that the work tree has no file for is within it. If not, it proposes the successor.

## Acceptance criteria

- [ ] Given each ADR, when `nuc check` and `nuc sense plain-rules --require` run, then the check
      passes and the sensor names no long sentence. Each index row mirrors its status and
      *Applies to*.
- [ ] Given the floor's successor and the ADRs it supersedes, when the clause table is read, then
      every clause of every old ADR has a line, and each that goes nowhere has its reason.
- [ ] Given each ADR under DEV-checks-change-here-after-bash, when it is read, then it names the
      rule ID, its first release, and the copied-table cases it moves, or that none does.
- [ ] Given the human's "<ID> ist angenommen" for each, when the session flips them, then the
      citations of each superseded ADR move by a map, as `propose-adr` section 5 says.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: API-releases-nuc-knows, API-upgrade-across-the-cut, API-hook-fixups-v0-14-2,
  TEST-hook-scenarios-on-bash-hooks, TEST-parity-runs-as-declared-check,
  DEV-checks-change-here-after-bash, ARCH-rules-git-gate-runs-bash, API-gate-runs-runner-lists,
  API-hook-checks-without-runner, SEC-gate-executes-declared-checks, NUC-large-work-is-planned
- The issues #229 (points 1, 2, 4), #231 with its comments, and the template's v0.16.0
  `NUC-checks-run-by-nuc`, read at its tag
- The skill `propose-adr`, sections 2 to 5

## Blocked by

- None (can start immediately)

## Mode

with the human: the human accepts each ADR, and the session stops after the proposal until the human
says "<ID> ist angenommen".
