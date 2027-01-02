# Ticket: This repository turns both checks on and drops its script of the review binding

## What to build

The ticket starts once a released `nuc` carries the work of tickets 02 and 03, and the gate's pin
under `release/gate/` names that release. This repository then names `docs/adr-length` in the
`rules` of `nuc.toml`, and the gate step of `.github/workflows/checks.yml` passes `--author` with
the login of the pull request, which turns the review binding on. The script of the review
binding and its self-test go, with their `[[check]]` tables, the paragraph of the workflow's
header, and the comment of the gate step that explain them. A finding to the template, drafted for
the maintainer to send, proposes that the template's workflow passes `--author`.

## Acceptance criteria

- [ ] Given the new gate step, when a pull request into `main` has an unbound head, then CI fails
  with `history/review-binding:unbound`.
- [ ] Given a pull request of Dependabot, when CI runs, then the check passes it.
- [ ] Given a proposed ADR over 1500 words, when CI runs, then it fails with
  `docs/adr-length:words`.
- [ ] Given the tree, when `nuc gate` runs locally, then it passes, and no file names the deleted
  script.
- [ ] The finding's draft lies under `.scratch/` and names the release of `nuc` that carries the
  check.

## Read first

- Touches: `nuc.toml`, `.github/workflows/checks.yml`, `.github/scripts/`, `release/gate/`
- SEC-gates-never-run-their-build, SEC-checks-and-gh-spawned-directly.

## Blocked by

- docs/plan/leaner-process/02-the-gate-holds-the-review-binding.md
- docs/plan/leaner-process/03-proposed-adrs-stay-short.md

## Mode

with the human: the change touches the CI workflow, a protected part, and the finding is sent only
on the maintainer's instruction.
