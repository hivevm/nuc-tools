# Ticket: A project on another host has a green gate

## What to build

A project on another host deletes `.github/` and writes a CI file of its own, as
`NUC-host-is-an-adapter` allows without an ADR (#229, point 8). Its gate passes with every rule of
the list on, as the ADR of ticket 01 says: `checks/declared` and `github/check-lists` report nothing
on such a tree, or read the CI file the project names, whichever the ADR chose.

## Acceptance criteria

- [ ] Given a tree of v0.16.0 with `.github/` deleted and every rule of the list on, when `nuc gate`
      runs, then it passes where the tree with `.github/` passes.
- [ ] Given a tree with `.github/` and a declared check that no step runs, when `nuc check` runs,
      then `checks/declared` fails it as today.
- [ ] Given each `nuc explain` text of the two rules, when it is read, then it says what the rule
      does on a tree without `.github/`.

## Read first

- Touches: `src/rules/checks_declared.rs`, `src/rules/github_check_lists.rs`, `src/host.rs`,
  `src/gate/lists.rs`, `tests/tables.cases`
- The ADR ticket 01 lands for another host, and clause 1 of API-gate-runs-the-carried-list
- The template at v0.17.0: `docs/backlog/another-host-fails-the-gate.md`, and the section
  *Another host* of `TEMPLATE-SETUP.md`
- The seam: the two rules, and `nuc gate` on a tree without `.github/`

## Blocked by

- docs/plan/nuc-0-16-0/04-declared-checks-split-across-gate-jobs.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.

The maintainer accepted API-tree-without-adapter-reports-nothing with the batch on 2026-12-27. It is
new, so no map brings it a marker: it flips with this ticket's first test, which cites it. Its
lines 21, 80, and 87 cite clause 13 of an ADR superseded in 362be64c:
API-gate-runs-runner-lists, whose clause 13 is clause 1 of API-gate-runs-the-carried-list by the
map of that commit. Each of the three names it as history, what it had and what this ADR chose not
to narrow, so the flip keeps them as they stand; the hand-off names them.
