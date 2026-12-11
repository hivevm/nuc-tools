# Ticket: `nuc branch ready` prepares a branch as the readiness script does

## What to build

`nuc branch ready` fetches `origin`, refuses a branch that carries a fixup, squash, or amend commit
or a merge commit `origin/main` lacks, and rebases the branch onto `origin/main` unless it contains
it already. A rebase that stops on a conflict stops in the state the script stops in. It refuses
the checkout of `main`, a detached `HEAD`, a working tree with changes or untracked files, a merge
or rebase in progress, and a repository without `origin` or `origin/main`, as the script does. It
pushes nothing and names the push and the readiness command as the script does.

## Acceptance criteria

- [ ] Given each case of the readiness script's self-test as a scenario with a local bare remote,
  when `nuc branch ready` runs, then the parity harness finds the state, the output, and the exit
  status equal to the script's.
- [ ] Given a branch whose rebase onto `origin/main` conflicts, when `nuc branch ready` runs, then
  it exits 1 with the rebase stopped as the script leaves it.
- [ ] Given a hook that writes a canary on a rebase, when `nuc branch ready` rebases, then the
  canary is not created.
- [ ] Given an active filter on a path the rebase would write, when `nuc branch ready` runs, then
  it exits 2 with `[branch/ready:filter]` before the rebase.

## Read first

- Touches: the core and shell of `nuc branch`, `tests/contract.rs`, `tests/parity/`,
  `scripts/ready-for-main.sh`, `scripts/test-ready-for-main.sh`
- API-branch-commands-change-the-repository, NUC-main-only-via-pr §4 and §5
- The golden path: `nuc branch drop` of the tracer bullet

## Blocked by

- docs/plan/nuc-branch/01-tracer-drop.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a state the shape of
the tracer bullet cannot express, written here before handing off.
