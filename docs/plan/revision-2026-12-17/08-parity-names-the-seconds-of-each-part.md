# Ticket: Parity names the seconds of each part

## What to build

`scripts/check-parity.sh` prints the runs of each part it compares, as "the sensor scenarios —
1448 run(s)", and the whole run's seconds, but not the seconds of a part. Each of its lines that
ends a part names the part's seconds as well: the rules on each tree with its variants, the hook
scenarios, the sensor scenarios, the branch scenarios, the gate scenarios, the take-ups, and the
pins of the blob lists. A run of one shard names those it ran. The self-test holds the form of the
line.

Then the hand-off of the ticket reports, from one local run and from the six shards of one CI run
where the human gives the session the logs, which part costs what, and proposes where to cut. The
cut itself is a ticket of its own, chosen by the human, since what the harness compares on each
tree is decided in TEST-parity-corpus-from-v0-11, TEST-hook-scenarios-on-bash-hooks, and
API-sensors-ported-while-git-only.

Evidence: the gate's run grew from 720 s at ticket 01 of `nuc-v0-13` to 1110 s at ticket 21, by
the logs of each ticket's gate. Parity set the whole run in every log: the total stood within 2 s
of Parity's own. Ticket 11 alone raised it from about 805 s to 940 s, when it pinned five more
trees: the sensor scenarios went from 486 to 1296 runs and the branch scenarios from 144 to 384.
The self-tests of the normalization map and of Parity, run beside it, went from about 90 s to 280
s. Nine of the first eleven tickets of `nuc-v0-13` waited a whole run for a failure of the comment
width, found in its first second. No run shows which part of the 1110 s grew, so the next cut would
be a guess. The backlog entry `parity-costs-not-measured-in-ci` is about the costs that deal the
shards, not about this.

## Acceptance criteria

- [ ] Given a full run of `scripts/check-parity.sh`, when it ends, then each part's line names its
  seconds, and the self-test fails where a part's line lacks them.
- [ ] Given a run with `--shard <k>/<n>`, when it ends, then it names the seconds of each part it
  ran and no other.
- [ ] Given one local run, when the hand-off is written, then it lists each part with its seconds
  and its runs, and names the parts that grew most since the run of ticket 01 of `nuc-v0-13`.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `scripts/check-parity.sh`, `scripts/lib/sensor-parity.sh`,
  `scripts/lib/branch-parity.sh`, `scripts/lib/gate-parity.sh`, `scripts/lib/hook-parity.sh`,
  `scripts/lib/take-up-parity.sh`, `scripts/test-check-parity.sh`, `scripts/fixtures/` where its
  cases stand
- TEST-parity-corpus-from-v0-11, NUC-checks-are-bash; the backlog entry
  `docs/backlog/parity-costs-not-measured-in-ci.md`
- `docs/CONVENTIONS.md`: *A check's cases are a table*

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the CI logs are the
human's to hand over. The stop: a part whose seconds the harness cannot tell apart, because it
runs inside another part's jobs. The session names it and asks before it changes the job control.
