# Ticket: `nuc branch claim` claims a ticket as the claim script does, locally and on a remote

## What to build

`nuc branch claim <ticket>` creates the branch `ticket/<spec>/<NN>-<slug>` at `main` and exits 2
where another session was first, as the claim script does. With a remote, it claims there first:
it pushes an empty commit on top of the remote's `main` with a nonce, under a lease that lets the
push through only while the branch does not exist there, skipping the pre-push hook; this is the
one push `nuc` makes. A ticket not on `main` is refused, as the script refuses it.

## Acceptance criteria

- [ ] Given each case of the claim script's checks as a scenario, the remote's a local bare one,
  when `nuc branch claim` runs, then the parity harness finds the local and the remote refs, the
  output, and the exit status equal to the script's.
- [ ] Given two claims of the same ticket on one remote, when both run, then one exits 0 and the
  other 2, and the remote holds one branch.
- [ ] Given a pre-push hook that writes a canary, when `nuc branch claim` pushes, then the canary
  is not created.

## Read first

- Touches: the core and shell of `nuc branch`, `tests/contract.rs`, `tests/parity/`,
  `.agents/skills/work-tickets/claim.sh` and its checks
- API-branch-commands-change-the-repository (*Push*), SEC-git-cleared-branch-transport,
  NUC-main-only-via-pr §2, NUC-large-work-is-planned §4
- The golden path: `nuc branch drop` of the tracer bullet

## Blocked by

- docs/plan/nuc-branch/01-tracer-drop.md

## Mode

with the human: it adds the one push of `nuc`, and DEV-one-agent-one-ticket allows no unattended
work. The stop: a lease the git of the floor version does not honour, written here.
