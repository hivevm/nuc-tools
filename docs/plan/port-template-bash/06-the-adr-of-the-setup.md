# Ticket: The ADR of the setup command

## What to build

A proposed ADR, through `propose-adr`, of `nuc setup --open|--close`: one command that runs the
core's part and then the GitHub adapter's part with the same option (maintainer, 2026-12-30); the
core's part names no file of the host. It decides the options, what each mode prints and removes,
the refusals, the exit codes, which repository the command acts on, and each way it differs from the
two scripts.

The template's comment on nuc-tools#288 proposes points the ADR decides, each taken or rejected with
its reason:

- the adapter's part runs where the tree carries `.github/`;
- `--open` reads the rules in-process on a view of the tree without the setup file, with no copy;
- the close's core asks and acts through a trait, as ARCH-branch-cores-act-through-shell decides for
  `nuc branch`, and refuses before its first write;
- Q-8 and Q-12 hold for every path the close removes;
- the command refuses, with exit 2 and the script's name, on a tree that still ships the core's
  setup script.

With the ADR comes the draft of the setup's criterion, G-13 of `docs/SPECIFICATION.md`, for the
human to land beside G-12, which ticket 01 landed for the sensor.

## Acceptance criteria

- [ ] Given the draft, when `nuc gate` runs, then the plain rules sensor names no long sentence in
      it and `nuc check` passes.
- [ ] Given the draft, when the human reads it, then it names each difference from the core's and
      the adapter's script, and why the two are one command.

## Read first

- Touches: `docs/adr/`, `docs/SPECIFICATION.md` (the human's)
- The scripts and self-tests at template release v0.18.0: `.agents/skills/setup-project/setup.sh`,
  its `test-setup.sh`, `.github/scripts/setup.sh`, and its `test-setup.sh`; `TEMPLATE-SETUP.md`.
- The template's NUC-host-is-an-adapter §2, §5, NUC-checks-run-by-nuc §5; this repository's
  API-remap-names-its-differences and ARCH-branch-cores-act-through-shell.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the ADR needs the human's acceptance.
