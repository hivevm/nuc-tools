# SEC-bash-defaults-keep-the-step: A `defaults:` that only sets the shell to `bash` keeps a step standing for its declared checks

- **Status:** 🟢 accepted
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** the rule `checks/declared` and how it reads a `defaults:` of a workflow or of a job in `.github/workflows/checks.yml`, and the same reading in `nuc gate`

## Context

A check that `nuc.toml` declares must run in a job of `checks.yml` (SEC-gate-judges-in-ci §8). A
step runs it where its `run` is the check's own words, or `nuc gate --ci` with three variables. What
keeps a step from counting for a declared check, such as its own `shell:`, keeps it from counting as
`nuc gate --ci` as well. The rule `checks/declared` reads every `defaults:` of the workflow or of
the job as such a key since 37c2e610. A `defaults:` may set the shell or the directory of every
`run` step, and the step's words then may run elsewhere than from the root, or through another
shell.

Template release v0.15.0 has a project replace its runner step with `nuc gate --ci`. NUC took the
release up in a derived project whose own rule requires a `defaults: run: shell: bash` in its
checks workflow. Every declared check there failed `[checks/declared:unmatched]`, locally too, and
NUC reported it on issue #203. The notes of v0.15.0 promise that from `nuc` 0.13.0 on such a
`defaults:` leaves the step standing.

GitHub runs a `run` step on Linux or macOS without a `shell` as `bash -e {0}`, and with
`shell: bash` as `bash --noprofile --norc -eo pipefail {0}`. Neither reads a profile or an rc file,
since bash reads them only as a login or an interactive shell. Both read the file `BASH_ENV` names,
as every bash that runs a script does. The step's directory is the same. A
`run` of one line of plain words, which is all the rule matches, runs the same program with the same
arguments under both. `pipefail` only changes the exit of a pipeline, and the rule matches no line
with a `|`.

The maintainer decided on 2026-12-25 that only `run: shell: bash` counts, at the workflow or at the
job. It serves G-11 and Q-1: the gate step stands where it runs the same, and only there.

## Decision

We will have a `defaults:` whose only setting is `run: shell: bash` keep a step standing for its
declared checks, at the workflow and at the job.

1. **The form.** A `defaults:` keeps the step standing where it holds one key, `run:`, and that
   holds one key, `shell:`, whose value is `bash`. The value may be plain, or quoted in single or
   double quotes. Nothing but spaces may follow it on its line.
   - The rule reads the lines as it reads the rest of the workflow, by their columns. A blank line
     and a comment line are no keys.
   - Every other `defaults:` keeps the step from counting, as before. Such are one with a
     `working-directory:`, or with another shell such as `sh`, `pwsh`, or `bash` with options. So
     are one whose value goes on, on a deeper line, and one with a key the rule does not know.
2. **The levels.** The workflow's `defaults:` and the job's are each read so. A step counts where
   neither keeps it from counting. Its own `shell:` or `working-directory:` still keeps it from
   counting, whatever its value.
3. **Windows.** A job whose `runs-on:` names Windows, or one the rule cannot read, still keeps its
   steps from counting. `shell: bash` there runs the bash of Git for Windows.
4. **Both kinds of step.** The form keeps a step standing for a declared check of the same words,
   and as `nuc gate --ci` for every declared check. `nuc gate` decides the same before it runs the
   declared checks.

**Out of scope:**

- what `github/check-lists` reads of a `defaults:`, which its own ADRs decide;
- a sandbox or a shell of a declared check, which SEC-gate-judges-in-ci decides.

## Latitude

None.

## Alternatives considered

- **Every `defaults:` keeps the step from counting** — what `nuc` 0.12.0 does. Simple, but a
  project whose own rule requires `shell: bash` cannot run `nuc gate --ci` as its gate.
- **Any shell of bash counts**, such as `bash -e {0}` or `bash --noprofile --norc {0}` — wider. But
  the rule would have to read GitHub's command templates, and an option such as `-x` or `--login`
  changes what runs.
- **`sh` counts as well** — the words run the same under a POSIX shell. But no project asked for
  it, and a shell `nuc` does not name in its own workflows is one more to hold.
- **A `working-directory:` of `.` counts too** — the same directory. But the rule then reads paths,
  and `./` and `${{ github.workspace }}` would follow.
- **Leave it to the project to drop its `defaults:`** — no change in `nuc`. But it turns off a rule
  of the project's own for no difference in what runs.

## Sources / Prior art

- GitHub Docs, *Workflow syntax for GitHub Actions*, `jobs.<job_id>.defaults.run.shell` —
  <https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax>, read on
  2026-12-25. On Linux and macOS a step without a shell runs `bash -e {0}`. `shell: bash` runs
  `bash --noprofile --norc -eo pipefail {0}`. On Windows it runs the bash of Git for Windows. A
  default of the job overrides one of the same name of the workflow.
- The manual page of GNU bash 5.2.37, *INVOCATION* and the options `--noprofile` and `--norc`,
  read on 2026-12-25: the profiles are read by a login shell, the rc files by an interactive one,
  and a shell started to run a script reads the file `BASH_ENV` names.
- The notes of template release v0.15.0, step 4 of *Taking it up*:
  <https://github.com/hivevm/nuc/releases/tag/v0.15.0>, read on 2026-12-25.
- NUC's report on issue #203, comment 8053264453, and the maintainer's answers of 2026-12-25.

## Consequences

- Positive: a project that requires `shell: bash` in its checks workflow keeps both its rule and
  `nuc gate --ci` as its gate (G-11).
- Positive: the step counts only where it runs the same words as without the `defaults:` (Q-1).
- Negative: the rule reads one more form, and a `shell: bash` with a comment after it on the line
  still keeps the step from counting.
- Negative: a `defaults:` with `shell: bash` and a `working-directory:` still fails, and the project
  sets the directory per step or drops it.

## Enforcement

The unit tests of `src/rules/checks_declared.rs` must cite this ADR with
`Verifies: SEC-bash-defaults-keep-the-step`. They must check:

- a workflow `defaults: run: shell: bash`, and the same of a job, keep two steps standing. One is
  `nuc gate --ci`, the other a declared check's words. The value is plain, or in single or double
  quotes;
- a `defaults:` with `working-directory:`, with `shell: sh`, `pwsh`, or `bash -e {0}`, with a
  comment after `bash`, with a key beside `run:`, or with a key beside `shell:`, keeps them from
  counting;
- a job on Windows with `defaults: run: shell: bash` keeps them from counting;
- a step's own `shell: bash` still keeps it from counting.

A contract test of `nuc gate` must cite it too, and run a declared check under a workflow with
`defaults: run: shell: bash`.
