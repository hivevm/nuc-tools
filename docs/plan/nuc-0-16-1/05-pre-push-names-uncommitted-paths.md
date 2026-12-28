# Ticket: The pre-push hook names the uncommitted paths of a dirty tree

## What to build

Milestone 0.16.1, #255, option 2. As API-pre-push-names-uncommitted-paths decides:
where `nuc hook pre-push` would answer 3 and the working tree is not clean, it refuses the push
with `[hook/push-checks:dirty]`. The refusal names the uncommitted paths, the first 20 and the count
of the rest, and says to commit, stash, or push from a clean worktree. The paths come from git's
status under the same neutralization as `clean()` in `src/shell/hook.rs`. Where the tree cannot be
told clean without a command of the repository, the hook answers 3 as today, with a notice. A
clean tree runs and records as today, and a dirty tree whose `HEAD` tree the record holds passes.
No temporary worktree is made.

The shims run as today. Their header comments cite the successor at the acceptance, and the row of
0.16.1 in `src/pin.rs` takes their new blobs.

## Acceptance criteria

- [ ] Given a fixture with an uncommitted change and `hook/push-checks` on, when it pushes, then
      the push is refused with `[hook/push-checks:dirty]`, the path is named, and no check runs.
- [ ] Given the same fixture whose record holds the tree of `HEAD`, when it pushes, then it passes
      with the skip notice.
- [ ] Given a clean working tree, when it pushes, then the check runs and its tree is recorded as
      today.
- [ ] Given a checked-out submodule or a filter that cannot be neutralized, when it pushes, then
      the check runs on the working tree, with the notice.
- [ ] Given the isolation tests, when the dirty-tree case runs, then a canary filter stays unrun
      (Q-7).
- [ ] Given `tests/contract.rule-keys`, when it is read, then it lists `hook/push-checks:dirty`.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #255 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/hook.rs`, `src/shell/hook.rs`, `shims/`, `src/pin.rs`, `tests/hooks.rs`,
  `tests/isolation.rs`, `tests/contract.rule-keys`
- ADRs: API-pre-push-names-uncommitted-paths, NUC-hooks-run-nuc,
  SEC-repository-commands-neutralized-in-submodules, SEC-git-transport-on-users-route
- The seam: `tests/hooks.rs`

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the hook tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
