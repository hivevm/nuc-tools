# Ticket: nuc-tools takes up nuc 0.16.1

## What to build

Milestone 0.16.1. It runs on a branch of its own after the release of 0.16.1, its Feature, and the
pin of this repository to it. This repository names `minimum` 0.16.1, takes the shims of 0.16.1 into
`.githooks/` and their blobs into `.githooks/nuc.blobs`, and turns on in the `rules` of `nuc.toml`
the rules 0.16.1 adds: `shell/sed-in-place`, `shell/grep-q-pipefail`, and the width rules of ticket
09, where its files have them. The released `nuc` 0.16.0 refuses these names, so they wait for this
ticket. It follows ticket 13 of nuc-0-16-0 for 0.16.0. The issues of the milestone close with the
link of the release.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` of `nuc` 0.16.1 runs, then it passes with the new rules on.
- [ ] Given `.githooks/`, when `hooks/pin` and `hooks/toml` run, then they report nothing.
- [ ] Given the release, when the ticket closes, then #251, #252, #255, #256, and #218 are closed
      with its link.

## Read first

- Touches: `nuc.toml`, `.githooks/`, `.devcontainer/devcontainer-lock.json`, `release/gate/`
- ADRs: OPS-nuc-minor-names-its-floor, SEC-gates-run-a-released-nuc, NUC-hooks-run-nuc,
  API-toml-rules-and-hooks
- The golden path: the pin of 0.16.0 (#257) and ticket 13 of nuc-0-16-0 (#258)

## Blocked by

- docs/plan/nuc-0-16-1/02-drop-the-wait-on-substitution-check.md
- docs/plan/nuc-0-16-1/03-one-reader-of-the-checks-workflow.md
- docs/plan/nuc-0-16-1/04-the-release-tag-names-the-pinned-commit.md
- docs/plan/nuc-0-16-1/05-pre-push-names-uncommitted-paths.md
- docs/plan/nuc-0-16-1/06-a-command-writes-the-blob-list.md
- docs/plan/nuc-0-16-1/08-upgrade-reads-more-forms-of-source.md
- docs/plan/nuc-0-16-1/09-width-of-python-proto-and-workflows.md
- docs/plan/nuc-0-16-1/10-two-shell-rules.md

## Mode

with the human: the release chain stops before the tag, which the maintainer approves; the merges
are the maintainer's. The stop: the tag, and a gate that stays red in two attempts on one cause.
