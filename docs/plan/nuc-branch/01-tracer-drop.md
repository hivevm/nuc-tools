# Ticket: `nuc branch drop` takes up a merged branch as the drop script does

## What to build

The tracer bullet through new ground: the first command of `nuc` that changes refs and reaches a
remote. `nuc branch drop` fetches `origin` over its transport, refuses unless the branch's head is
one `origin/main` has, switches to `main`, takes up `origin/main` by a fast-forward, deletes the
branch, and names the deletion on the remote, exactly as the drop script of the release the tree
carries does. It runs no hook, refuses an active filter on a path the switch would write, and
refuses a release without the script.

Before the code, the session proposes through `propose-adr` the ADR that decides the shape of a
command that plans git steps (the spec's *ADR impact*), and hands it to the human. It builds on it
once the human has reviewed it.

## Acceptance criteria

- [ ] Given a fixture with a local bare remote on which the branch has merged into `main`, when
  `nuc branch drop` runs, then the refs, `HEAD`, the index, the working tree, the remote's refs,
  the standard output, and the exit status are those the drop script leaves; the parity harness
  compares them in a new table of the subcommands, with a scenario per case of the script's
  self-test.
- [ ] Given a hook in the repository's hooks directory that writes a canary, when `nuc branch
  drop` runs, then the canary is not created.
- [ ] Given an active filter on a path the switch to `main` would write, when `nuc branch drop`
  runs, then it exits 2 with `[branch/drop:filter]`, and `HEAD` and the working tree are as they
  were.
- [ ] Given a tree whose release has no drop script, when `nuc branch drop` runs, then it exits 2
  with `[branch/drop:release]`; and with `--root`, it exits 2.
- [ ] Given every other git call of `nuc`, when the test of the neutralized keys runs, then each
  still carries `protocol.allow=never`; only the fetch of `nuc branch` allows the remote's scheme.
- [ ] The first contract test cites API-branch-commands-change-the-repository, and its status and
  index row flip to accepted in the same change, naming the maintainer's acceptance of
  2026-12-11.

## Read first

- Touches: `src/shell/mod.rs`, `src/shell/git.rs`, `src/shell/sense.rs` (the pattern),
  `src/lib.rs`, a new core module and its shell, `tests/contract.rs`, `tests/git_cli.rs`,
  `tests/git_cli.neutralized`, `tests/parity/`, `scripts/check-parity.sh`, `scripts/lib/`,
  `scripts/drop-merged-branch.sh`, `scripts/test-drop-merged-branch.sh`, `docs/adr/`
- API-branch-commands-change-the-repository, SEC-git-cleared-branch-transport (*Transport*),
  ARCH-rules-hooks-and-command-plans, API-sensor-cores-ask-the-shell, TEST-parity-harness
- The golden path: `nuc sense` from its shell to its core, and the sensor table of the parity
  harness with its scenarios
- The seam: the process seam of the contract tests; the parity harness's fixture scenarios

## Blocked by

- None (can start immediately)

## Mode

with the human: it proposes the ADR of the shape, which the human reviews before the code builds
on it, and DEV-one-agent-one-ticket allows no unattended work. The stop: where the shape the human
reviewed does not carry the drop script's steps, the session writes what it found here and hands
off.
