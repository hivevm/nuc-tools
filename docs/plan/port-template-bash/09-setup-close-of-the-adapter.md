# Ticket: nuc setup --close closes the GitHub adapter's part

## What to build

The GitHub adapter's part of `nuc setup --close`, which runs after the core's where the tree carries
the adapter: it removes the issue template for findings about the template, since a finding goes to
the template's repository, and the adapter's setup script with its self-test, and nothing else of
the adapter's scripts. It refuses on the template's title and does not refuse once the setup file is
gone, since the core's part removes it first. The cases of `--close` of the adapter's self-test
hold.

## Acceptance criteria

- [ ] Given each case of `--close` of the adapter's self-test at template release v0.18.0, when the
      command runs on its fixture repository, then the tree and the output are those the case
      expects.
- [ ] Given a tree without the adapter, when the close runs, then the core's part runs alone and the
      output says so.
- [ ] Given the core's part refusing, when the close runs, then the adapter's part changes nothing.

## Read first

- Touches: `src/host.rs`, the core module of the setup under `src/`, `tests/contract.rs`
- The ADR of ticket 06; the template's NUC-host-is-an-adapter §2, §5 and
  NUC-template-learns-from-projects §6.

## Blocked by

- docs/plan/port-template-bash/08-setup-close.md

## Mode

with the human: the close rewrites a project's tree; the human reviews what it removes.
