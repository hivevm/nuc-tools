# Ticket: The parity shards are dealt by costs measured on CI

## What to build

The parity jobs of CI take 753 to 988 s per shard, unbalanced, because the corpus costs and
`WHOLE_COST` were scaled from a workstation, never measured on a runner. Ticket 08 of this
revision made each part of a run name its seconds. With one CI run that prints those lines, the
session measures each tree's comparisons, the gate scenarios, and the last shard's scenarios on a
runner, replaces the costs and `WHOLE_COST` with those figures, and checks that the six shards
come out within about 10% of each other. It weighs a seventh shard against the runner it costs
and states the figures; it adds one only where the maintainer agrees.

The maintainer chose this cut on 2026-12-19 over cuts that narrow the corpus: coverage stays as
it is.

The backlog entry `parity-costs-not-measured-in-ci`, which this ticket replaces, recorded:

- the scaled costs of `nectar`, `ocelli`, `opamp-fleet`, `nuc-v0-12-1`, `nuc-v0-12-2`,
  `nuc-v0-13-0`, `nuc-v0-13-1`, and `nuc-v0-13-2`, at scales from 1.16 to 1.56, with reference
  runs 16 to 43% apart;
- `WHOLE_COST` raised three times by workstation figures scaled by 3.5, now 510;
- a cost decides only how the comparisons are dealt to the shards, so a wrong value unbalances
  the jobs without hiding a difference.

Ticket 08's measure of one local run and of two CI runs stands in its hand-off: comparisons 999 of
1130 s locally at 24 jobs; a CI runner about 2.9 times slower per gate scenario than this
workstation at 4 jobs; shard 6/6 at 859 s.

## Acceptance criteria

- [ ] Given a CI run of `checks.yml` on a branch that carries ticket 08, when the session reads
  the part lines of its six parity jobs, then each entry's `cost` in `tests/parity/corpus.toml`
  and `WHOLE_COST` in `scripts/check-parity.sh` are the measured figures, each comment says where
  and when it was measured, and no comment says "scaled".
- [ ] Given the new costs, when the next CI run deals the comparisons, then the longest and the
  shortest parity job lie within 10% of each other, or the hand-off names the entry that keeps
  them apart.
- [ ] Given the parity self-test, when it runs, then it passes, its cases of the dealing
  unchanged or restated with their reason.

## Read first

- Touches: `tests/parity/corpus.toml`, `scripts/check-parity.sh` (`WHOLE_COST` and the dealing),
  `.github/workflows/checks.yml` only where a seventh shard is agreed
- TEST-parity-corpus-from-v0-11; the header of `tests/parity/corpus.toml`
- The hand-off of ticket 08 of this revision, in its pull request

## Blocked by

- docs/plan/revision-2026-12-17/08-parity-names-the-seconds-of-each-part.md

## Mode

with the human: it starts once a CI run on `main` prints the part lines of ticket 08, after this
revision's pull request merges. DEV-one-agent-one-ticket allows no unattended work, and the CI logs
are read on the maintainer's grant of 2026-12-18 (read only). The stop: a seventh shard, which
costs a runner; the session states the figures and asks.
