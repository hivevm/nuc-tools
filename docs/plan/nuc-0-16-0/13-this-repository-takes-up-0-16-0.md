# Ticket: nuc-tools takes up nuc 0.16.0

## What to build

This ticket starts only after the release of 0.16.0, which the human approves, its Feature, and the
pin of this repository to it. The release waits for tickets 06 to 08 and for the two changes
without a ticket that spec.md names: the record and the lane read at the merge base, and
`comments/width` without vendored files. Then this repository:

- names `minimum` 0.16.0;
- takes the shims of 0.16.0 into `.githooks/`, and their blobs into `.githooks/nuc.blobs` under
  their release;
- uses what 0.16.0 adds where it fits this repository, such as gate jobs split by label;
- drops what the floor and the retired harness left in its own scripts, workflows, and texts;
- then takes up template v0.17.0 in a take-up of its own, as the maintainer decided on
  2026-12-27. With 0.16.0, `docs/adr-refs` skips the hooks the pin holds and each file
  `.gitattributes` marks `linguist-generated`, so the deletion of the file of
  NUC-checks-are-bash (now NUC-checks-run-by-nuc)
  leaves the marked copies green. The first run of ticket 12, in
  `.scratch/t12-take-up-v0-17-0-wip.patch`, is its guide: the claim script, its self-test, and its
  library go, and with them the "Claim self-test" table of `nuc.toml` and their paths in the own
  ShellCheck check.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` of `nuc` 0.16.0 runs, then it passes.
- [ ] Given `CONTRIBUTING.md` and the workflows, when `github/check-lists` runs, then the required
      checks match the jobs, and the ruleset on `main` names the same.
- [ ] Given `.githooks/`, when `hooks/pin` and `hooks/toml` run, then they report nothing.
- [ ] Given the take-up of v0.17.0, when `nuc gate` of `nuc` 0.16.0 runs, then it passes, and the
      README's `Template release` line names v0.17.0.

## Read first

- Touches: `nuc.toml`, `.githooks/`, `.github/workflows/`, `CONTRIBUTING.md`, `.devcontainer/`,
  `release/gate/`
- OPS-toolchain-checks-held-without-parity, OPS-nuc-version-by-change, and
  SEC-gates-run-a-released-nuc
- The golden path: ticket 05 of nuc-0-15-0 and the pin of 0.15.0 (#239), in the history

## Blocked by

- docs/plan/nuc-0-16-0/06-branch-exits-and-the-release-first.md
- docs/plan/nuc-0-16-0/07-measure-form-and-explain-of-sensors.md
- docs/plan/nuc-0-16-0/08-labels-shell-mode-hooks-pin-and-nits.md

## Mode

with the human: the release, the pin, and the ruleset are the human's. It runs on a branch of its
own after the release, not on feat/nuc-0-16-0. The stop: a gate that stays red in two attempts on
one cause.
