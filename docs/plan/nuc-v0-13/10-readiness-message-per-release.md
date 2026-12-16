# Ticket: `nuc branch ready` words its last line as the readiness script of the tree's release

## What to build

At v0.13.1 the readiness script's last line changes from `…, then gh pr ready.` to
`…, then mark the pull request ready for review on the host.` No other code line of the readiness or
the drop script changes from v0.12.3 to v0.13.2. `nuc branch ready` words its last line as the
script of the release the tree carries, as API-branch-commands-keep-remote-hooks decides for the
release.

From v0.13.1 on, the hand-off of a branch is an empty commit at its head. The readiness script's
rebase keeps a commit that starts empty, as `git rebase` does by default. `nuc branch ready` keeps
it as well, and a test holds it.

The branch scenarios compare the message on the trees of v0.13.x once ticket 11 pins them; this
ticket adds the release to the branch's own release reading and its unit and process tests.

## Acceptance criteria

- [ ] Given a tree of v0.13.1 or later, when `nuc branch ready` passes, then its last line ends in
  `then mark the pull request ready for review on the host.`, as the script of v0.13.1 prints it.
- [ ] Given a tree of v0.13.0 or earlier, when `nuc branch ready` passes, then its last line ends in
  `then gh pr ready.`, as before.
- [ ] Given a branch whose head is an empty commit with the trailers `Reviewed-tree:` and
  `Reviewed-base:`, when `nuc branch ready` rebases it onto a moved `origin/main`, then the empty
  commit stays at the head, as the readiness script's rebase keeps it.
- [ ] Given the existing tests of `nuc branch ready`, when they run, then they pass unchanged.

## Read first

- Touches: `src/branch/ready.rs`, `src/shell/branch.rs`, `tests/contract.rs`,
  `tests/parity/branches.tsv`
- `docs/adr/API-branch-commands-keep-remote-hooks.md`: *Decision*;
  `docs/adr/ARCH-branch-cores-act-through-shell.md`: *Decision*
- The template's `scripts/ready-for-main.sh` at v0.13.0 and v0.13.1
- The golden path: how `nuc branch` places the release the tree carries, as `nuc sense` does
- The seam: the core's unit tests and the process seam of the contract tests

## Blocked by

- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and `nuc branch ready` writes
the repository through a rebase. The stop: where the rebase of `nuc branch ready` drops an empty
commit, the session writes the git call here and hands off, since a fix of the rebase is a change
to the transport of `nuc branch`.
