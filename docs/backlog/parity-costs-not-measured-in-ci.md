# The costs of the parity harness's shards were not measured on CI

Observed: on 2026-12-13, ticket 08 of `docs/plan/release-floor` moved the pins of `nectar`,
`ocelli`, and `opamp-fleet` in `tests/parity/corpus.toml` to their `main` on v0.11.x. The header of
that file asks for each `cost` to be measured on an `ubuntu-latest` runner, two runs within 2%. The
session could not run a workflow, so it measured on a workstation and scaled by the ratio of two
entries measured both ways. The scale was unstable: 1.56 for `nectar` and `ocelli`, 1.16 for
`opamp-fleet` an hour later, with runs of the reference entries 24 to 43% apart. Each entry's
comment says its cost is scaled.

On 2026-12-15, ticket 08 of `docs/plan/nuc-gate` added the gate scenarios to the last shard. They
took 23.3 s on a workstation with `PARITY_JOBS=4`, and the session raised `WHOLE_COST` of
`scripts/check-parity.sh` by 80 s, scaled by 3.5, the ratio of the hook scenarios' seconds on CI
to theirs on that workstation. The ratios above suggest anything from 27 to 82 s. Its comment says
so.

On 2026-12-16, ticket 11 of `docs/plan/nuc-v0-13` pinned `nuc-v0-12-1`, `nuc-v0-12-2`,
`nuc-v0-13-0`, `nuc-v0-13-1`, and `nuc-v0-13-2` the same way, at a scale of 1.50 from the two
reference entries:
- Two runs of each v0.13.x entry lay up to 12% apart. Those of the reference entry
  `nuc-tools-v0-11-0` lay 16 to 17% apart, at 122.7 and 104.4 s.
- The two runs of each v0.12.x entry, measured later with the same scale, lay within 1%.
- Every run exited 1. The variants and the gate rows name trees that a corpus of one entry
  lacks, and the harness fails on each such name. On `nuc-v0-12-1` and `nuc-v0-12-2`, the review
  binding sensor also differed on the variants without a release line: such a corpus compares
  them with the bash of its one tree, not with that of v0.13.2, the newest release `nuc` knows.
  Neither stops a comparison, so the seconds count each one.
- The pins raised the sensor scenarios of the last shard from 486 to 1296 runs, the branch
  scenarios from 144 to 384, and the gate scenarios from 33 to 55. `WHOLE_COST` was raised by an
  estimate from the workstation, which its comment states.

On 2026-12-17, ticket 12 of `docs/plan/nuc-v0-13` ran the gate scenarios on the trees of v0.13.x
and took them from 55 to 81 runs. On the workstation with `PARITY_JOBS=4`, they went from 36.8 to
42.3 s, the mean of two runs each. `WHOLE_COST` was raised by 20 s, the difference scaled by 3.5,
from 490 to 510. Its comment says so.

A cost decides only how the comparisons are dealt to the shards, so a wrong value unbalances the
parity jobs of CI without hiding a difference.

The fix: measure on a CI runner as the header of the corpus says, twice. A tree's cost needs no
new option of the harness: `--corpus` takes a file with the one entry. The gate scenarios' seconds
are those of `--gate-scenarios` on the three template trees with `PARITY_JOBS=4`. Then replace the
eight values, `WHOLE_COST`, and their comments.

Where: `tests/parity/corpus.toml`, the entries `nectar`, `ocelli`, `opamp-fleet`, `nuc-v0-12-1`,
`nuc-v0-12-2`, `nuc-v0-13-0`, `nuc-v0-13-1`, and `nuc-v0-13-2`;
`WHOLE_COST` in `scripts/check-parity.sh`.
