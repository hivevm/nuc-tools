# Ticket: The ADR of the setup command

## What to build

A proposed ADR, through `propose-adr`, of `nuc setup --open|--close`: one command that runs the
core's part and then the GitHub adapter's part with the same option (maintainer, 2026-12-30); the
core's part names no file of the host. It decides the options, what each mode prints and removes,
the refusals, the exit codes, which repository the command acts on, and each way it differs from the
two scripts.

## Acceptance criteria

- [ ] Given the draft, when `nuc gate` runs, then the plain rules sensor names no long sentence in
      it and `nuc check` passes.
- [ ] Given the draft, when the human reads it, then it names each difference from the core's and
      the adapter's script, and why the two are one command.

## Read first

- Touches: `docs/adr/`
- The scripts and self-tests at template release v0.18.0: `.agents/skills/setup-project/setup.sh`,
  its `test-setup.sh`, `.github/scripts/setup.sh`, and its `test-setup.sh`; `TEMPLATE-SETUP.md`.
- The template's NUC-host-is-an-adapter §2, §5, NUC-checks-run-by-nuc §5; this repository's
  API-remap-names-its-differences.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the ADR needs the human's acceptance.
