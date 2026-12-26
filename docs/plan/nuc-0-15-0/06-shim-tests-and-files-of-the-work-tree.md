# Ticket: The shims are tested for each refusal and warning, and files takes only what the work tree has

## What to build

- The hooks' contract tests assert each refusal and each warning of every shim by its exit code and
  its key, with a stand-in `nuc` and without one, as clause 6 of NUC-hooks-run-nuc at v0.16.0
  asks (#229, point 5). A case the shims' table lacks is named and added.
- A `[[check]]` table with `files` gets only the paths git lists that the work tree has as a file,
  so a tracked file deleted and not staged no longer fails the check.

## Acceptance criteria

- [ ] Given each shim, when its tests run, then each refusal and each warning it prints has a case,
      with `nuc` and without it, and each asserts the exit code and the key.
- [ ] Given a tracked file removed from the work tree but not staged, when a check with `files`
      that matches it runs, then the file is not among its arguments.
- [ ] Given this repository's `nuc.toml`, when the take-up drops the note on the deleted file,
      then the own ShellCheck still passes.

## Read first

- Touches: `tests/hooks.rs`, `shims/`, `src/shell/gate.rs`, `nuc.toml`
- The ADR on `files` that ticket 01 names
- The seam: the hooks' contract tests and the gate's tests of `files`

## Blocked by

- docs/plan/nuc-0-15-0/05-texts-and-shims-cite-the-successor.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-15-0. The pushes there and its draft pull request are free under the standing
approval of 2026-12-26; the merge is the human's. The stop: two red runs of the gate on one cause.
