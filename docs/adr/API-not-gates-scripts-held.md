# API-not-gates-scripts-held: From template release v0.15.0, `github/check-lists` holds each script a workflow under `not_gates` runs to a declared check or the list `nuc` carries

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rule `github/check-lists` on a tree held to the list `nuc` carries, where it reads the workflows `not_gates` of `nuc.toml` names, its reasons, and the cases of `tests/tables.cases` it moves

## Context

Up to template release v0.14.5, a workflow that is no gate stands on a `# Not a gate:` line of
`scripts/check-all.sh`. Such a workflow may run its own commands. `github/check-lists` holds each
script it runs to a `run` line of the runner, with the reason `unrun`. So a script that only a
release workflow runs is still run by the local gate.

API-toml-names-no-gate-workflows moved those workflows into `not_gates` of `nuc.toml`, on a tree
without the runner. Its *Out of scope* left "a list of scripts that a workflow which is no gate
runs, which the runner's `run` lines held and the list `nuc` carries does not". So on a tree held to
that list, a workflow under `not_gates` may run any script (nuc-tools#220).

The derived project's scenario: `release.yml` stands under `not_gates` and runs
`scripts/release.sh`. A change renames or drops the `[[check]]` table that runs that script.
`nuc check` passes. The release workflow then runs a script the gate no longer runs, and nobody sees
it until a release fails. From v0.15.0, the template ships no bash, and a change of what a check
decides there is this repository's to make (DEV-checks-change-here-after-bash §2).

## Decision

We will have `github/check-lists` hold, on a tree held to the list `nuc` carries, each script that a
workflow under `not_gates` runs to a check `nuc gate` runs.

1. **The rule and the first release.** The rule is `github/check-lists`. The change decides from
   template release v0.15.0 on, on a tree held to the list `nuc` carries.
2. **The scripts read.** The rule reads the scripts of a workflow under `not_gates` as it reads them
   of a `# Not a gate:` workflow up to v0.14.5.
3. **What holds a script.** A script is held where either names it:
   - a `[[check]]` table of `nuc.toml`, by a string of its `run`;
   - an entry of the list `nuc` carries for the release, by the script the entry ports.
4. **The finding.** A script that neither holds is a finding at `nuc.toml`, with the reason
   `unrun`. Its message names the script and says that CI and the local gate disagree, as the
   finding up to v0.14.5 does.
5. **Releases with bash.** A tree of a release up to v0.14.5 is decided as its bash decides it.
6. **Parity.** The change moves no row of the parity harness: the harness compares only the
   releases with bash. A case of `tests/tables.cases` that the change moves is listed as decided
   by this ADR, with its cause.

**Out of scope:**

- the commands of such a workflow that are no script;
- which workflows are no gate, which API-toml-names-no-gate-workflows decides;
- the releases with bash, which their bash still decides.

## Latitude

None.

## Alternatives considered

- **Leave the hold to review**, as API-toml-names-no-gate-workflows did. No change, but a project's
  ADR then keeps a guarantee the runner kept by a check, and a release fails late.
- **A new key of `nuc.toml` listing the scripts of each workflow.** Explicit, but a second list to
  keep beside the tables, which drifts from them as the runner's lines would.
- **A reason of its own.** The cause is the one `unrun` names up to v0.14.5. A second word for one
  cause would split a key a reader already branches on.
- **The finding at the workflow's line.** It points at the step, but the runner's finding stands
  at the runner, the list that lacks the script. Here that list is `nuc.toml`.

## Sources / Prior art

- nuc-tools#220, and the backlog entry of nuc-tools that recorded it on 2026-12-25.
- `src/rules/github_check_lists.rs` as it stands on 2026-12-26: the scripts a workflow that is no
  gate runs, held to the runner's `run` lines with the reason `unrun`.

## Consequences

- Positive: a script only a workflow that is no gate runs is run by the local gate too, as it was
  up to v0.14.5 (Q-1).
- Negative: a tree of v0.15.0 whose release workflow runs a script no table runs turns red under
  0.14.0. The release notes of 0.14.0 name this ADR and the rule
  (DEV-checks-change-here-after-bash §4).
- Follow-ups: this repository's ADR on its declared checks takes the hold back into its
  enforcement once `nuc` decides it.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-not-gates-scripts-held`:

- `release.yml` under `not_gates` runs `scripts/release.sh`, and no table runs it: the rule fails
  at `nuc.toml` with `unrun`;
- a table whose `run` names `scripts/release.sh` passes it;
- a script an entry of the list `nuc` carries ports passes;
- the same tree as v0.14.5, with its runner, is decided as its bash decides it.
