# Ticket: Specification G-6 and G-11 after gate-without-runner

## What to build

Drafts for `docs/SPECIFICATION.md`, which only the human lands (NUC-documents-are-fixed §2).

- G-11: the tests decide that a check `nuc.toml` declares, which no step of the workflow runs,
  fails without running (`one_step_of_nuc_gate_ci_counts_for_every_declared_check`); the text does
  not say it. Draft: "…it runs the checks `nuc.toml` declares too, and fails where one of them fails
  or where no step of the workflow runs it; and it stops with exit 2 where it cannot decide."
- G-6: the text says each finding names a stable rule ID and `file:line`. `history/fixups` of
  `nuc gate --ci` names a commit, and a hook's finding a ref. Draft: "…its output names a stable
  rule ID and its location, `file:line`, the ref a hook guards, or the commit a pull request
  carries, and `nuc explain <id>` gives the reason." API-command-line-with-branch already names a
  ref as a location; the draft moves no accepted ADR.

Also for the human: a tree of v0.14.3 with a `nuc.toml` and its runner deleted passed the hooks
under 0.9.0 and is refused under 0.10.0 (Q-6). No tree of the corpus has that shape.

## Acceptance criteria

- [ ] Given the drafts, when the human decides, then each is landed by the human, changed, or
  dropped.

## Read first

- Touches: `docs/SPECIFICATION.md`
- G-6, G-11, Q-6

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's (NUC-documents-are-fixed §2).
