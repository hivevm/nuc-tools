# Ticket: A hook runs its check on a tree without a runner

## What to build

`nuc hook` answers its check where the runner is missing, `nuc.toml` is there, and the README names
no release `nuc` knows to ship a runner (API-hook-checks-without-runner, *What `nuc hook` decides*).
The shims stay byte for byte as they are.

## Acceptance criteria

- [ ] Given a `nuc.toml` that turns on `hook/commit-docs`, `hook/merge-docs`, and
  `hook/push-checks`, no runner, and a README that names a release newer than any `nuc` knows, names
  none, or says `unreleased`, when a commit, a merge, and a push run off `main` through the shims,
  then each is refused with the key of its `hook/` rule and the reason `red`.
- [ ] Given `nuc.toml`, no runner, and a README that names the newest release `nuc` knows or an
  earlier one, when they run, then each passes as today.
- [ ] Given neither a runner nor `nuc.toml`, when they run, then each passes as today.
- [ ] Given a fixture list for a later release and a tree that names it, when the core of a hook
  decides, then `pre-commit` answers 4, or 3 on the end of a conflicted merge, and
  `pre-merge-commit` and `pre-push` answer 3.
- [ ] Given no runner and a README with a NUL byte, when a commit runs with the rule of the check
  off in `nuc.toml`, then it passes; with the rule on, then it is refused with exit 2 of `nuc hook`;
  given a runner, then the README is not read.
- [ ] Given the README of `nuc`, when a reader looks up *Git hooks*, then it says when a hook checks
  without a runner.
- [ ] Given a tree in the record of green trees, when it is pushed without a runner, then it passes.
- [ ] Given the hook scenarios, when `scripts/check-parity.sh` runs, then they agree unchanged.

## Read first

- Touches: `src/hook.rs`, `src/shell/hook.rs`, `tests/hooks.rs`, `docs/ARCHITECTURE.md`, `README.md`
- API-hook-checks-without-runner: *What `nuc hook` decides*, and *Enforcement*
- API-releases-from-v0-14-2: clause 11
- The golden path: `runner` and `turned_on` in `src/shell/hook.rs`, which read a file through the
  tree and refuse one they cannot read, and `placement::of` for the form of the README. Not `placed`
  of `src/shell/gate.rs`: it places an unreadable README at the newest release, where a hook exits 2
- The seam: `tests/hooks.rs` through the shims, and the unit tests of the core for the fixture list

## Blocked by

- docs/plan/gate-without-runner/05-the-gate-runs-a-list-of-its-own.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and this one is the fail-closed
path of the hooks. The stop: where a hook scenario has to change, the session hands off.
