# The costs of the derived pins of the parity corpus were not measured on CI

Observed: on 2026-12-13, ticket 08 of `docs/plan/release-floor` moved the pins of `nectar`,
`ocelli`, and `opamp-fleet` in `tests/parity/corpus.toml` to their `main` on v0.11.x. The header of
that file asks for each `cost` to be measured on an `ubuntu-latest` runner, two runs within 2%. The
session could not run a workflow, so it measured on a workstation and scaled by the ratio of two
entries measured both ways. The scale was unstable: 1.56 for `nectar` and `ocelli`, 1.16 for
`opamp-fleet` an hour later, with runs of the reference entries 24 to 43% apart. Each entry's
comment says its cost is scaled.

The cost decides only how the comparisons are dealt to the shards, so a wrong value unbalances the
parity jobs of CI without hiding a difference.

The fix: measure the three entries on a CI runner as the header says, and replace the three values
and their comments.

Where: `tests/parity/corpus.toml`, the entries `nectar`, `ocelli`, and `opamp-fleet`.
