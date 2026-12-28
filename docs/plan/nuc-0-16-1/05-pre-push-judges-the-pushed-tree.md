# Ticket: The pre-push hook judges the tree it pushes

## What to build

Milestone 0.16.1, #255. As the accepted successor of API-shims-cite-checks-adr decides: only with a
dirty working tree, the hook runs the gate on the tree of the pushed head in a temporary worktree,
and keeps the result by that tree; a clean tree runs as today. The temporary worktree lies inside
the repository's git directory, so the hook writes nothing outside the repository (Q-8) and acts on
no other repository (Q-9); it goes on every exit. A changed shim is a new row of the pin table for
the release being built.

## Acceptance criteria

- [ ] Given a fixture whose pushed head is green and whose working tree holds an uncommitted red
      change, when it pushes, then the push passes.
- [ ] Given a fixture whose pushed head is red and whose working tree holds an uncommitted fix, when
      it pushes, then the push is refused with `[hook/push-checks:red]`.
- [ ] Given a clean working tree, when it pushes, then no temporary worktree is made.
- [ ] Given any case, when the hook exits, then no worktree and no branch of the hook is left in the
      repository.
- [ ] Given the isolation tests, when they run with the dirty-tree case, then the temporary worktree
      lies inside the repository's git directory and no file outside the repository is written
      (Q-8), and the hook touches no repository named by `GIT_DIR` or `GIT_WORK_TREE` of the caller
      (Q-9).
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #255 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/hook.rs`, `src/shell/hook.rs`, `shims/pre-push`, `src/pin.rs`, `tests/hooks.rs`,
  `tests/isolation.rs`
- ADRs: the successor of API-shims-cite-checks-adr from ticket 01, NUC-hooks-run-nuc,
  SEC-repository-commands-neutralized-in-submodules, SEC-git-transport-on-users-route
- The seam: `tests/hooks.rs`

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the hook tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
