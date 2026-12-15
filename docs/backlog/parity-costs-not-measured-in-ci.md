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

A cost decides only how the comparisons are dealt to the shards, so a wrong value unbalances the
parity jobs of CI without hiding a difference.

The fix: measure on a CI runner as the header of the corpus says, twice. A tree's cost needs no
new option of the harness: `--corpus` takes a file with the one entry. The gate scenarios' seconds
are those of `--gate-scenarios` on the three template trees with `PARITY_JOBS=4`. Then replace the
three values, `WHOLE_COST`, and their comments.

Where: `tests/parity/corpus.toml`, the entries `nectar`, `ocelli`, and `opamp-fleet`;
`WHOLE_COST` in `scripts/check-parity.sh`.
