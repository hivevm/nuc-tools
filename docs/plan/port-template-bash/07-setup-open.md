# Ticket: nuc setup --open lists what the setup leaves open

## What to build

`nuc setup --open`, which changes nothing and lists, one line each, what the setup still leaves
open: the findings `nuc check` names on a copy of the tree without the setup file, in the areas that
name what the setup leaves open; each section of the specification with a line that still reads '…';
step 7 while the overview names no golden path; and the GitHub adapter's step 6. Once the setup file
is gone it lists nothing. The cases of `--open` of both self-tests hold.

## Acceptance criteria

- [ ] Given each case of `--open` of the two self-tests at template release v0.18.0, when the
      command runs on its fixture tree, then it prints the lines and exits with the code the case
      expects.
- [ ] Given a tree without the setup file, when the command runs, then it lists nothing and exits 0.
- [ ] Given the run, when it ends, then the tree, the index, and the refs are as before.

## Read first

- Touches: `src/main.rs`, `src/shell/mod.rs`, `src/host.rs`, `src/rules/`, a new core module of the
  setup under `src/`, `tests/contract.rs`
- The ADR of ticket 06.
- The seam: the contract tests of `nuc branch claim`, against fixture repositories with real git.

## Blocked by

- docs/plan/port-template-bash/06-the-adr-of-the-setup.md

## Mode

with the human: a new command; the human reviews its interface against the ADR.
