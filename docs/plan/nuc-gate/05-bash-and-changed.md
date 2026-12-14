# Ticket: `nuc gate` runs the rest of the list as bash, with `--changed`

## What to build

`nuc gate` runs every `run` line it does not run in-process: `bash`, the script, and the line's
arguments, from the root, with git's local variables unset, its output kept and shown as the runner
shows it. `--changed` skips a self-test run as bash whose `# Inputs:` line names no path the branch
changed against the merge base with `origin/main`, else `main`, untracked files included, exactly
as the runner decides. A check skipped in changed mode shows no time. Still one check at a time.

## Acceptance criteria

- [ ] Given a fixture whose runner lists a stub script that passes and one that fails, when `nuc
  gate` runs, then it exits 1, shows the passing one's last line, and names the failing one with
  its whole output.
- [ ] Given a tree whose release `nuc check` cannot place, such as one before v0.11.0, when `nuc
  gate` runs, then the ported script and its self-test run as bash.
- [ ] Given a ported script with one mapped rule turned off, when `nuc gate` runs, then the script
  runs as bash and its self-test is not skipped.
- [ ] Given a ported script the project changed, or a library under `scripts/lib/` it sources, so
  that its blob is not the template's of the carried release, when `nuc gate` runs, then the script
  runs as bash and its self-test is not skipped.
- [ ] Given a README without a release line, when `nuc gate` runs, then every ported check but the
  documentation check runs as bash.
- [ ] Given `--changed` on a branch that changed one self-test's input, when `nuc gate` runs, then
  only that self-test of those run as bash runs; on `main`, and without a merge base, every one
  runs.
- [ ] Given a self-test without an `# Inputs:` line, or naming a path that does not exist, when
  `nuc gate --changed` runs, then it runs.
- [ ] Given a script that cannot be started, such as bash missing from the `PATH`, when `nuc gate`
  runs, then that check fails the run.
- [ ] Given an empty and a relative entry before the absolute one that holds bash, when `nuc gate`
  runs a script, then it spawns the bash of the absolute entry.
- [ ] Given `GIT_DIR` set to a decoy in the environment of `nuc gate`, when a script runs, then
  the script does not see it (Q-9).
- [ ] A structural test holds that only the gate's shell module spawns a process other than git;
  the canary tests of Q-7 still pass for every other command.

## Read first

- Touches: the gate's core and shell modules, `src/shell/git.rs` (the merge base), `tests/`,
  `tests/functional_core.*`, `docs/ARCHITECTURE.md`
- SEC-gate-runs-declared-commands, API-gate-runs-check-all-list §3 and §5,
  SEC-git-transport-on-users-route
- The runner's `needs_run` and its self-test's cases of `--changed`
- The seam: the process seam; the tests of the bash path put bash on the `PATH` of `nuc gate`, as
  the specification's change of Q-4 allows, and every other test keeps none

## Blocked by

- docs/plan/nuc-gate/02-every-ported-script.md
- docs/plan/nuc-gate/03-specification-change.md (landed by the maintainer)

## Mode

with the human: it adds the first spawn of a process other than git, a protected part, and
DEV-one-agent-one-ticket allows no unattended work. The stop: where the runner's `--changed` and
`nuc gate` disagree on a case its self-test has, the session writes the case here and hands off.
