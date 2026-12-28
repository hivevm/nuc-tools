# Ticket: The gate records its seconds, and `ready` refuses `tokens -` where tokens can be read

## What to build

#266, first part, as the accepted ADR of ticket 01 decides. `nuc gate` records the seconds of its
last run where the ADR decides, for the hand-off command of ticket 05 to read. `nuc branch ready`
refuses a Measures line with `tokens -` where `nuc measure` can read the harness's transcripts of
the branch, and accepts it where it cannot, as in CI.

## Acceptance criteria

- [ ] Given a run of `nuc gate`, when it ends, then its seconds stand where the ADR decides, written
      by a function `tests/functional_core.writers` names.
- [ ] Given a hand-off with `tokens -` and a transcript directory holding requests of the branch,
      when `nuc branch ready` runs, then it exits 2 with its key and writes nothing.
- [ ] Given the same hand-off and no transcripts of the branch, when `nuc branch ready` runs, then
      it accepts the line as before.

## Read first

- Touches: `src/shell/gate.rs`, `src/gate.rs`, `src/branch/ready.rs`, `src/shell/branch.rs`,
  `src/measure.rs`, `src/shell/measure.rs`, `tests/contract.rs`, `tests/functional_core.writers`
- ADRs: the ADR of the hand-off from ticket 01, API-ready-judges-base-and-main,
  API-reads-outside-measure-alone
- The seam: the transcript directory `nuc measure --transcripts <dir>` reads, as `tests/measure.rs`
  sets it up

## Blocked by

- docs/plan/session-costs/01-the-adrs-of-the-session-costs.md

## Mode

unattended once the ADR is accepted: the contract tests decide it, it touches no release and no
remote, and the stop is a test that stays red in two attempts on one cause.
