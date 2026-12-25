# `nuc upgrade` moves no host script, no `# Not a gate:` line, and no CI step

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0` moved the own run
lines of the runner into `[[check]]` tables, but not the project's scripts under
`scripts/host/github/`, the runner's `# Not a gate:` lines, nor the step of `checks.yml` that ran
the runner. The release notes name each as the project's step; the session did them by hand.

The fix, for nuc 0.14.0: write `not_gates` from the runner's `# Not a gate:` lines, and list each
own host script and the CI step that runs the runner as a step of the take-up.

Where: `src/upgrade/across.rs`.

Drafted: 2026-12-25
