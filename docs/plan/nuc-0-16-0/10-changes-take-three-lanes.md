# Ticket: nuc branch ready reads the lane, and nuc.toml takes a [lanes] table

## What to build

The part of `NUC-changes-take-three-lanes` that the template asks of `nuc` for v0.18.0 (#240):

- `nuc.toml` takes a `[lanes]` table of routine and risky paths;
- `nuc branch ready` refuses a hand-off without its `Lane:` trailer, or with a lane below the one
  the paths of the branch call for.

The template accepted the ADR at its main on 2026-12-27 (44fab3e1), and the ticket builds against
that text. Clause 10 of API-command-line-remap-and-lanes decides the table: the keys `routine` and
`risky`, each an array of git pathspecs. API-ready-checks-the-lane decides the check. It runs
where the branch's head holds the template's ADR and its `Status:` line names it accepted (🟢),
after the check of the sections. It refuses with exit 2, an empty standard output, and a line that
opens with `nuc:` and ends in `[branch/ready:lane]`, as clause 8 of
API-command-line-remap-and-lanes names. API-branch-commands-check-the-handoff makes it the
exception where `ready` leaves the bash. The ticket builds once the human accepts the three.

The ticket also adds `branch/ready:lane` to `tests/contract.rule-keys`, and has the text of
`nuc explain branch/ready` name the reason `lane`.

## Acceptance criteria

- [ ] Given a `nuc.toml` with a `[lanes]` table, when any command reads it, then it reads; a
      `nuc.toml` without the table reads as today.
- [ ] Given a malformed `[lanes]` table, when `nuc check` runs, then it refuses with
      `[config/toml:unreadable]` and names the table and the key.
- [ ] Given a branch that touches a risky path and a hand-off with `Lane: routine`, when
      `nuc branch ready` runs, then it exits 2 with an empty standard output, names the path, and
      ends in `[branch/ready:lane]`. A branch that renames a file out of a risky path calls for
      `risky` too.
- [ ] Given a branch whose only change is the README's line `- **Template release:** `, when
      `nuc branch ready` runs with `Lane: routine`, then it passes.
- [ ] Given a hand-off without a `Lane:` trailer on a tree whose head names the template's ADR
      accepted (🟢), when `nuc branch ready` runs, then it exits 2 with the key. On a tree without
      the ADR, or with it proposed, it passes as today.
- [ ] Given `nuc explain branch/ready`, when it runs, then it names `lane`; the contract test of
      the keys finds `branch/ready:lane` in the list.

## Read first

- Touches: `src/config.rs`, `src/branch/ready.rs`, `src/branch/ready/tests.rs`,
  `src/shell/branch.rs`, `src/shell/mod.rs`, `tests/contract.rs`, `tests/contract.rule-keys`
- `NUC-changes-take-three-lanes` at the template's main, API-ready-checks-the-lane,
  API-command-line-remap-and-lanes, API-branch-commands-check-the-handoff, and
  API-toml-refusals-keyed
- The seam: the configuration's tests and the branch tests of `ready`

## Blocked by

- docs/plan/nuc-0-16-0/09-handoff-has-five-sections.md

## Mode

with the human: the ADRs are the human's to accept, and the ticket builds only once the human says
"<ID> ist angenommen". After it, as the other tickets: worked on feat/nuc-0-16-0, pushes as the
human approves, the stop two red runs of the gate on one cause.
