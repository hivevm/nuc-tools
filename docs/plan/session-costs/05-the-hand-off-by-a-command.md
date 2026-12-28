# Ticket: `nuc branch` writes the hand-off from a draft

## What to build

#266, second part, as the accepted ADR of ticket 01 decides. A subcommand of `nuc branch` writes the
hand-off commit from a draft: the trailers `Reviewed-tree:` and `Reviewed-base:` from the reviewed
commit and the target, a `Lane:` where the tree has lanes, and the Measures line from `nuc measure
--branch` and the seconds of the gate's last run, which ticket 04 records. Before the commit exists
it refuses what `nuc branch ready` would refuse, `tokens -` among it. It checks no budget line.

## Acceptance criteria

- [ ] Given a draft with the five sections and a reviewed head, when the command runs, then the
      head is an empty hand-off commit with both trailers and a Measures line in the form, and
      `nuc branch ready` accepts it.
- [ ] Given a draft without a section, or a lane below the one its paths call for, when the command
      runs, then it exits 2 with `ready`'s key and writes no commit.
- [ ] Given a transcript directory holding requests of the branch, when the command runs, then the
      Measures line carries their tokens in the form `tokens <n> + <n> cached`.
- [ ] Given a run of `nuc gate`, when the command runs, then the Measures line names that run's
      seconds.

## Read first

- Touches: `src/branch.rs`, `src/branch/`, `src/shell/branch.rs`, `src/measure.rs`,
  `tests/contract.rs`, `tests/isolation.rs`, `tests/functional_core.writers`, `README.md`,
  `docs/ARCHITECTURE.md`
- ADRs: the ADR of the hand-off command from ticket 01, API-command-line-explains-clauses,
  API-ready-judges-base-and-main, API-reads-outside-measure-alone
- The golden path: `nuc branch claim`, the one subcommand that writes a commit
- The seam: the transcript directory of `nuc measure --transcripts <dir>`, as `tests/measure.rs`
  sets it up

## Blocked by

- docs/plan/session-costs/04-measures-carry-tokens.md

## Mode

unattended once the ADR is accepted: the contract tests decide it, it touches no release and no
remote, and the stop is a test that stays red in two attempts on one cause.
