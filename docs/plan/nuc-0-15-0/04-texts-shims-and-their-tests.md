# Ticket: The texts and the shims cite the successor, the shims are tested, and files takes what the work tree has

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
  follow;
- the hooks' contract tests assert each refusal and each warning of every shim by its exit code and
  its key, with a stand-in `nuc` and without one, as clause 6 of NUC-hooks-run-nuc at v0.16.0
  asks (#229, point 5); a case the shims' table lacks is named and added;
- a `[[check]]` table with `files` gets only the paths git lists that the work tree has as a file,
  so a tracked file deleted and not staged no longer fails the check.

## Acceptance criteria

- [ ] Given the source and the shims, when they are searched for NUC-checks-are-bash, then no
      message, refusal, or `nuc explain` text cites it but where a tree's copy is in force.
- [ ] Given a tree where `NUC-checks-run-by-nuc` stands in place of NUC-checks-are-bash, superseded
      or absent, when `traceability/coverage` runs, then the clauses the tests of `nuc` cite for
      the old ADR count for the successor, and no project is asked to cite them (#229, point 3).
- [ ] Given each `nuc explain` text, when it is read, then none leads with a path of `scripts/`
      that v0.15.0 does not ship.
- [ ] Given the shims, when `comments/width` runs on them unpinned, then it reports nothing.
- [ ] Given a project on v0.16.0, when its pre-commit hook refuses, then the refusal cites
      `NUC-checks-run-by-nuc §3`.
- [ ] Given each shim, when its tests run, then each refusal and each warning it prints has a case,
      with `nuc` and without it, and each asserts the exit code and the key.
- [ ] Given a tracked file removed from the work tree but not staged, when a check with `files`
      that matches it runs, then the file is not among its arguments.

## Read first

- Touches: `src/hook.rs`, `src/rules/`, `src/gate/lists.rs`, `shims/`, `.githooks/`,
  `tests/hooks.rs`, `src/shell/gate.rs`
- The ADR on `files` that ticket 01 names
- #229, points 3, 6, and 7, with the map of v0.16.0
- The seam: the rule tests, the explain tests, the hooks' contract tests, and the gate's tests of
  `files`

## Blocked by

- docs/plan/nuc-0-15-0/03-upgrade-and-the-three-changed-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
