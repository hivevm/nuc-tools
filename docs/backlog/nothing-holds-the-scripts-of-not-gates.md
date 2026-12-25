# Nothing holds the scripts a workflow under `not_gates` runs

Observed: on 2026-12-25, filed by a derived project as
[nuc-tools#220](https://github.com/hivevm/nuc-tools/issues/220). Up to v0.14.5, `github/check-lists`
held each script a `# Not a gate:` workflow runs to a `run` line of the runner.
API-toml-names-no-gate-workflows moved those workflows into `not_gates` and left that list out of
scope, so on a tree held to the list `nuc` carries, a workflow under `not_gates` may run any script.
In nuc-tools, `parity-and-platforms.yml` and the release workflows stand there.

The fix, for nuc 0.14.0: have `github/check-lists` hold each script such a workflow runs to a `run`
value of a `[[check]]` table or to an entry of the carried list. Once nuc holds them, a successor of
OPS-toolchain-checks-declared-for-gate takes the rule back into its enforcement.

Where: `src/rules/github_check_lists.rs`.

Drafted: 2026-12-25
