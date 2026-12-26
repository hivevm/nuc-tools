# Ticket: The texts and the shims cite the successor and the paths a tree has

## What to build

The texts of #229, points 3, 6, and 7, and the shims of 0.15.0:

- each message, refusal, and `nuc explain` text that cites NUC-checks-are-bash cites its successor
  by the map of v0.16.0;
- each that names a script under `scripts/` that a release from v0.15.0 does not ship leads with
  what holds on a tree without the runner; `docs/check-lists` and `docs/check-tables` say that
  they hold nothing there;
- the `boundary/core` message names the directory of the adapter;
- the two entries of the list labelled by scripts that are gone are labelled by the rules they run;
- the shims name `nuc gate` and `nuc check` in their comments, cite the successor in their four
  refusals, and keep each comment line within 100 columns; `.githooks/nuc.blobs` and the pin
  follow.

## Acceptance criteria

- [ ] Given the source and the shims, when they are searched for NUC-checks-are-bash, then no
      message, refusal, or `nuc explain` text cites it but where a tree's copy is in force.
- [ ] Given each `nuc explain` text, when it is read, then none leads with a path of `scripts/`
      that v0.15.0 does not ship.
- [ ] Given the shims, when `comments/width` runs on them unpinned, then it reports nothing.
- [ ] Given a project on v0.16.0, when its pre-commit hook refuses, then the refusal cites
      `NUC-checks-run-by-nuc §3`.

## Read first

- Touches: `src/hook.rs`, `src/rules/`, `src/gate/lists.rs`, `shims/`, `.githooks/`,
  `tests/hooks.rs`
- #229, points 3, 6, and 7, with the map of v0.16.0
- The seam: the rule tests, the explain tests, and the hooks' contract tests

## Blocked by

- docs/plan/nuc-0-15-0/04-budget-list-and-shell-mode.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
