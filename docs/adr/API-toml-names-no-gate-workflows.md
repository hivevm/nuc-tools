# API-toml-names-no-gate-workflows: On a tree without the runner, `nuc.toml` names the workflows that are no gate

- **Status:** 🟡 proposed
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** the key `not_gates` of `nuc.toml` and how `nuc` reads it, and the rule `github/check-lists` on a tree held to the list `nuc` carries

## Context

Up to template release v0.14.5, `scripts/check-all.sh` names each workflow that publishes rather
than checks on a line `# Not a gate:`, such as a release or a benchmark. The rule
`github/check-lists` reads those lines. It does not hold the jobs of such a workflow to run the
runner's list, but it holds each script they run to a `run` line of the runner.

Template release v0.15.0 ships no runner, and with it go both kinds of line. On such a tree the rule
compares the workflows with the list `nuc` carries (API-rules-read-list-without-scripts §3), and no
file names a workflow that is no gate. So the rule fails each job of a release or a scheduled
workflow with `[github/check-lists:direct]` or `:inline`. The notes of v0.15.0 tell a project with
such a workflow to turn the rule off until `nuc` 0.13.0. That also turns off its check of the
required checks. NUC found the gap while it took the release up in two derived projects, and
reported it on issue #203. This repository has four such workflows: `benchmark.yml`, `release.yml`,
`release-test.yml`, and `parity-and-platforms.yml`.

The runner's other mark, `# On instruction:`, named a script the runner did not run, such as a
sensor that runs only when a human asks. Without the runner, a check runs only where `nuc.toml`
declares it (API-gate-runs-runner-lists §13). A script that runs on instruction is then one that no
`[[check]]` declares, and no file has to say so.

The maintainer decided on 2026-12-25: a list of paths in `nuc.toml`, and no successor for
`# On instruction:`. It serves G-11 and Q-1: the gate's rule keeps its check of the required checks
on a project with such a workflow. Q-2 holds the rule to the last runner, but where an accepted ADR
of this repository changes it, as this one does. Q-6 holds, since a `nuc.toml` without the key
reads as before.

## Decision

We will have `nuc.toml` name the workflows that are no gate, and `github/check-lists` read that
list on a tree held to the list `nuc` carries.

1. **The key.** `not_gates` is a key at the top of `nuc.toml`. Its value is an array of strings,
   each the path of a workflow from the root of the repository, such as
   `".github/workflows/release.yml"`.
   - A missing key is an empty list.
   - `nuc` reads the array as it reads `rules`. A value of another form, or the key set twice,
     makes `nuc.toml` unreadable, with the line and the reason, as
     API-toml-refusals-keyed decides for every key.
   - A `nuc` before 0.13.0 refuses the key as unknown. A project that sets it sets a `minimum` of
     0.13.0 or later.
2. **The rule on a tree without the runner.** On a tree held to the list `nuc` carries,
   `github/check-lists` reads `not_gates` in place of the `# Not a gate:` lines.
   - Each entry is checked as a `# Not a gate:` line is today. An entry that names
     `.github/workflows/checks.yml` fails with the reason `gate`. One that names no file directly
     under `.github/workflows/`, by the form `.github/workflows/<name>.yml` or `.yaml`, fails with
     the reason `nonworkflow`. The location of such a finding is `nuc.toml`.
   - A workflow the list names is not held to run the list. Its jobs are neither `direct` nor
     `inline`.
   - Each other finding of the rule stays as it is, the required checks among them.
   - The rule reads no other `nuc.toml` than the one `nuc check` reads. A file that `nuc check`
     refuses stops it before any rule runs, this one included.
3. **The rule on a tree with the runner.** Where the tree is read by its runner, the
   `# Not a gate:` lines decide, as the bash does. An entry of `not_gates` there fails with the
   reason `runner`, at `nuc.toml`, and names the line the runner takes instead. Without that
   finding, the key is read on one tree and passed over on another, and a project does not see
   which.
4. **On instruction.** `nuc` has no successor for `# On instruction:`. On a tree without the runner,
   a script that runs on instruction is one that no `[[check]]` of `nuc.toml` declares.

**Out of scope:**

- what `nuc upgrade` does with the `# Not a gate:` lines of a project's runner, which a take-up
  moves by hand;
- the workflows of the template and of derived projects, which their own ADRs decide;
- a list of scripts that a workflow which is no gate runs, which the runner's `run` lines held and
  the list `nuc` carries does not.

## Latitude

None.

## Alternatives considered

- **A line `# Not a gate` in the head of the workflow itself** — the mark stands in the file it
  frees. But a change to the workflow could then free it from the gate in the same diff, out of
  sight of `nuc.toml`, which the reviewer reads as part of the gate (SEC-gate-judges-in-ci).
- **A table `[[workflow]]` with `path` and `gate = false`** — open to more keys per workflow. But
  no second key is asked for, and a list of paths says the same in less syntax.
- **Tell a workflow that is no gate by its triggers**, such as one without `pull_request` — no
  declaration at all. But the rule reads no `on:` (SEC-gate-judges-in-ci §8), and a workflow that
  only `workflow_dispatch` triggers may still be a gate.
- **Turn the rule off in each such project**, as the notes of v0.15.0 ask until 0.13.0 — no change
  in `nuc`. But the check of the required checks goes with it.
- **Read the key on every tree, the runner's too** — one reading. But on a tree with the runner the
  bash does not read it, and the rule would no longer agree with the bash there (Q-2).
- **Pass the key over in silence on a tree with the runner** — no finding. But a project would see
  its list read on one release and not on the next, and could not tell why.
- **A key for the scripts that run on instruction** — the mark of the runner kept. But without the
  runner nothing reads it: a script runs only where `nuc.toml` declares it.

## Sources / Prior art

- The notes of template release v0.15.0, *What a project acts on beyond the steps*:
  <https://github.com/hivevm/nuc/releases/tag/v0.15.0>, read on 2026-12-25.
- NUC's report of the gap on issue #203, comment 8053264453, and the maintainer's answers of
  2026-12-25.
- This repository's `scripts/check-all.sh` at a50f751c: four `# Not a gate:` lines and four
  `# On instruction:` lines.

## Consequences

- Positive: a project with a release or a scheduled workflow keeps `github/check-lists` on, and
  with it the check of the required checks (Q-1).
- Positive: the declaration stands in `nuc.toml`, which the reviewer reads as part of the gate.
- Negative: on a tree without the runner, a script that a workflow which is no gate runs is held to
  nothing. The runner held it to one of its `run` lines.
- Negative: a project that sets the key needs `nuc` 0.13.0, and a `nuc` before it refuses the file.
- Negative: `github/check-lists` reads `nuc.toml`, one input more, and each of its tests on a tree
  held to the list needs one.
- Follow-ups: whether `nuc upgrade` moves the `# Not a gate:` lines into the key when it takes a
  project across the cut.

## Enforcement

The unit tests of `src/rules/github_check_lists.rs` must cite this ADR with
`Verifies: API-toml-names-no-gate-workflows`. They must check, on a tree held to the list:

- a workflow without a gate step fails `direct` or `inline` where `not_gates` does not name it, and
  passes where it does;
- an entry that names `checks.yml` fails `gate`, and one that names no workflow fails
  `nonworkflow`, each at `nuc.toml`;
- the required checks are still compared where the key names every other workflow.

On a tree read by its runner, they must check that an entry fails `runner`, and that the
`# Not a gate:` lines still decide.

The unit tests of `src/config.rs` must cite it too. They must check that an array of strings reads,
and that a missing key reads as an empty list. A value of another form and a key set twice must be
refused with their line.
