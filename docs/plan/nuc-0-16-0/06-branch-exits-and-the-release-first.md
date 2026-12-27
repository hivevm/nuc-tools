# Ticket: nuc branch claim exits 3 for a lost race, and nuc branch decides the release first

## What to build

As the successor of the command line's ADR that ticket 01 lands (#236, point 7, and the floor of
`nuc branch`):

- `nuc branch claim` exits 3 where another session claimed the ticket first, and the line
  `claim: … another session was first` stays as it reads. Its refusals keep exit 2: no committer, a
  signer the repository names, a missing `nuc.toml`, a usage error;
- each subcommand of `nuc branch` decides the tree's release before it reads `nuc.toml`, so a tree
  below the floor is refused by the floor, whatever its `nuc.toml` holds;
- the release notes of 0.16.0 name the new code, which the hand-off drafts.

## Acceptance criteria

- [ ] Given a repository without a committer in git's configuration, when `nuc branch claim` runs,
      then it exits 2 with the key `[branch/claim:identity]`, as before.
- [ ] Given a ticket another session claimed first, when `nuc branch claim` runs, then it exits 3
      with the line of today and no key.
- [ ] Given a usage error and a tree without `nuc.toml`, when `nuc branch claim` runs, then each
      exits 2 with its key, as before.
- [ ] Given a tree of v0.15.0 with a `nuc.toml` that cannot be read, when each subcommand of
      `nuc branch` runs, then it refuses with the floor's key, not `[config/toml:…]`.

## Read first

- Touches: `src/branch.rs`, `src/branch/claim.rs`, `src/branch/claim/tests.rs`,
  `src/shell/branch.rs`, `src/shell/mod.rs`, `tests/contract.rs`
- API-command-line-and-claim-exits, the successor of API-command-line-remap-and-lanes that
  ticket 01 proposes, and ARCH-branch-cores-act-through-shell
- #236, point 7, and the comment that keeps the line of the lost race stable
- The seam: the branch tests and the contract tests of the exit codes

## Blocked by

- docs/plan/nuc-0-16-0/05-another-host-has-a-green-gate.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

This ticket belongs to 0.17.0: the maintainer cut 0.16.0 to tickets 02 to 05 and 12 on
2026-12-27. Its ADRs stay proposed until then.
