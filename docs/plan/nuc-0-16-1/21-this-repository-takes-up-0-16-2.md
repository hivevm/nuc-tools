# Ticket: nuc-tools takes up nuc 0.16.2

## What to build

Milestone 0.16.2. It runs on a branch of its own after the release of 0.16.2, its Feature, and the
pin of this repository to it. This repository names `minimum` 0.16.2, takes its shims where they
changed, and uses what 0.16.2 adds where it fits, such as `nuc budget --lower`. Its hand-off is
written by the hand-off command of docs/plan/session-costs, with tokens in its Measures line. The
issues of the milestone close with the link of the release, #265, #266, and #267 among them.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` of `nuc` 0.16.2 runs, then it passes.
- [ ] Given `.githooks/`, when `hooks/pin` and `hooks/toml` run, then they report nothing.
- [ ] Given the release, when the ticket closes, then #236, #265, #266, and #267 are closed with
      its link.
- [ ] Given the hand-off of this ticket, when `nuc branch ready` runs, then it accepts it, and its
      Measures line reads `tokens <n> + <n> cached`.

## Read first

- Touches: `nuc.toml`, `.githooks/`, `.devcontainer/devcontainer-lock.json`, `release/gate/`
- ADRs: OPS-nuc-minor-names-its-floor, SEC-gates-run-a-released-nuc, NUC-hooks-run-nuc
- The golden path: ticket 11 of this plan

## Blocked by

- docs/plan/nuc-0-16-1/13-nuc-budget-lower.md
- docs/plan/nuc-0-16-1/14-the-citations-sensor.md
- docs/plan/nuc-0-16-1/15-explain-names-the-rules-of-a-clause.md
- docs/plan/nuc-0-16-1/16-the-list-of-v0-17-0.md
- docs/plan/nuc-0-16-1/19-the-locale-of-the-boundary-check.md
- docs/plan/nuc-0-16-1/20-measure-counts-the-branch-alone.md
- docs/plan/session-costs/02-a-findings-only-gate.md
- docs/plan/session-costs/03-a-compact-binding-adrs.md
- docs/plan/session-costs/05-the-hand-off-by-a-command.md

## Mode

with the human: the release chain stops before the tag, which the maintainer approves; the merges
are the maintainer's. The stop: the tag, and a gate that stays red in two attempts on one cause.
