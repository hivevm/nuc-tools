# Ticket: `nuc branch` writes the hand-off from a draft

## What to build

#266, as the accepted ADR of ticket 01 decides. A subcommand of `nuc branch` writes the hand-off
commit from a draft: the trailers `Reviewed-tree:` and `Reviewed-base:` from the reviewed commit
and the target, a `Lane:` where the tree has lanes, and the Measures line from `nuc measure
--branch` and the seconds of the gate's last run, which the gate now records. Before the commit
exists it refuses what `nuc branch ready` would refuse. `ready` refuses `tokens -` where
`nuc measure` can read the harness's transcripts of the branch.

## Acceptance criteria

- [ ] Given a draft with the five sections and a reviewed head, when the command runs, then the
      head is an empty hand-off commit with both trailers and a Measures line in the form, and
      `nuc branch ready` accepts it.
- [ ] Given a draft without a section, or a lane below the one its paths call for, when the command
      runs, then it exits 2 with `ready`'s key and writes no commit.
- [ ] Given a harness whose transcripts of the branch `nuc measure` reads, when the Measures line
      says `tokens -`, then the command and `ready` refuse it; without such transcripts both accept
      it.
- [ ] Given a run of `nuc gate`, when the command runs, then the Measures line names that run's
      seconds.

## Read first

- Touches: `src/branch.rs`, `src/branch/`, `src/shell/branch.rs`, `src/shell/gate.rs`,
  `src/measure.rs`, `tests/contract.rs`, `tests/isolation.rs`, `tests/functional_core.writers`,
  `README.md`, `docs/ARCHITECTURE.md`
- ADRs: the ADR of the hand-off command from ticket 01, API-command-line-explains-clauses,
  API-ready-judges-base-and-main, API-reads-outside-measure-alone
- The golden path: `nuc branch claim`, the one subcommand that writes a commit

## Blocked by

- docs/plan/session-costs/01-the-adrs-of-the-session-costs.md

## Mode

unattended once the ADR is accepted: the contract tests decide it, it touches no release and no
remote, and the stop is a test that stays red in two attempts on one cause.
