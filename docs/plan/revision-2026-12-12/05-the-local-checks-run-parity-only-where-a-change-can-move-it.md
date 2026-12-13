# Ticket: The local checks run the parity comparison only where a change can move it

## What to build

`scripts/check-all.sh` runs `scripts/check-parity.sh` on every run, and the pre-push hook runs
`scripts/check-all.sh`. The comparison takes nearly the whole run:

- the hand-offs since 2026-11-20 give checks of 784 s to 1121 s a run. #134 gives 859 s, of which
  Parity took 856 s;
- the 30 logs of `scripts/check-all.sh` under `.scratch/` since 2026-11-20 show Parity as the
  slowest check in each, from 781 s to 1068 s;
- in none of those 30 runs did Parity fail. The four red runs failed on the comment width, the
  normalize map self-test, the dependency audit, and the unrun lines sensor;
- several changes touched nothing the comparison reads, and still waited on it: #127 (784 s) and
  #133 changed only `docs/`, and #128 took up a template release without a line under `src/`.

Added by the revision of 2026-12-13: the runs of `nuc branch claim` (#137) took 900 s and 980 s,
Parity 896 s and 973 s; those of the transport (#138) 812 s and 864 s, Parity 810 s and 863 s;
the acceptance of the ADRs of `nuc branch` on this revision's branch, whose lines under `src/` and
`tests/` change only citations in comments, 887 s, Parity 886 s. Parity failed in none of them.

The comparison reads the `nuc` built from `src/`, the harness under `scripts/check-parity.sh` and
`scripts/lib/`, and the tables and pins under `tests/parity/` and `tests/tables.blobs`. A change
outside those paths cannot change its result. CI runs it in six shards on every pull request
(TEST-parity-corpus-from-v0-11).

The run outside CI says that it leaves the comparison out, and why, where a change touches none of
those paths. CI still runs it on every pull request. NUC-checks-are-bash §6 gives `--changed` that
form for self-tests by their `# Inputs:` line, not for a check. TEST-parity-corpus-from-v0-11 says
the comparison runs "from `scripts/check-all.sh`". So the session first asks the human whether
this needs a superseding ADR of TEST-parity-corpus-from-v0-11, and proposes it through
`propose-adr` where it does.

## Acceptance criteria

- [ ] Given the human's decision, when the session starts, then the decision stands in the record:
  a proposed ADR, or this ticket's note that none is needed.
- [ ] Given a change that touches only `docs/`, when `scripts/check-all.sh --changed` runs, then it
  names the Parity check as left out and why, and the run takes under a tenth of the time it took
  with the comparison.
- [ ] Given a change to a file under `src/`, `tests/parity/`, or the harness, when the same run
  starts, then the comparison runs as before.
- [ ] Given a pull request, when CI runs, then every shard of the comparison runs, whatever the
  change touches.

## Read first

- Touches: `scripts/check-all.sh`, `scripts/test-check-all.sh`, `scripts/check-parity.sh`
- TEST-parity-corpus-from-v0-11, NUC-checks-are-bash §5 and §6, OPS-coverage-names-unrun-lines (how
  the unrun lines sensor leaves out a change outside `src/`)
- `CONTRIBUTING.md`: *Git hooks*

## Blocked by

- None (can start immediately)

## Mode

with the human: the run of the checks before a push is a gate the human relies on, and the change
may need an ADR. The stop: `scripts/check-all.sh` is the template's, and the project adds only its
own `run` lines to it. Where the change needs more of it than such a line, the session writes a
template finding draft under `.scratch/template-findings/` instead and hands off.
