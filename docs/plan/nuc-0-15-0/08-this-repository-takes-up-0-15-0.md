# Ticket: nuc-tools takes up nuc 0.15.0

## What to build

This ticket starts only after the release of 0.15.0, which the human approves, its Feature, and the
pin of this repository to it. Then this repository:

- names `minimum` 0.15.0;
- drops the note on the deleted file from the own ShellCheck's table;
- drops what the floor made dead in its own scripts and workflows, the parity shards among them,
  and moves the required checks of `CONTRIBUTING.md` and the ruleset with them.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` runs, then it passes, and the parity check compares the tree
      of the last runner alone.
- [ ] Given `CONTRIBUTING.md` and the workflows, when `github/check-lists` runs, then the required
      checks match the jobs.

## Read first

- Touches: `nuc.toml`, `.github/workflows/`, `CONTRIBUTING.md`, `.devcontainer/` (the pin)
- OPS-toolchain-checks-held-for-gate, OPS-nuc-version-by-change, SEC-gates-run-a-released-nuc
- The steps of the release of 0.14.0 and its pin, in the history of this repository

## Blocked by

- docs/plan/nuc-0-15-0/06-shim-tests-and-files-of-the-work-tree.md

## Mode

with the human: the release, the pin, and the ruleset are the human's. It runs on a branch of its
own after the release, not on feat/nuc-0-15-0. The stop: a gate that stays red in two attempts.
