# Ticket: A command writes the blob list of the base

## What to build

Milestone 0.16.1, #256. As the accepted ADR of the command decides: a command of `nuc` writes
`docs/adr/NUC.blobs` from the tree, for the template repository, and the fix that `docs/base-blobs`
prints names it in place of a script no release ships. Its writer of a blob list is the one ticket
07 uses for the hooks' pin.

## Acceptance criteria

- [ ] Given a template tree whose `NUC-` ADR changed, when the command runs, then
      `docs/adr/NUC.blobs` names the new blob, and `docs/base-blobs` passes.
- [ ] Given a derived project's tree, when the command runs, then it does as the ADR decides, since
      a derived project keeps the list of its release (NUC-base-is-fixed §2).
- [ ] Given a stale list, when `docs/base-blobs` fails, then its message names the command.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #256 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/rules/docs_base_blobs.rs`, `src/adr.rs`, `src/shell/mod.rs`, `src/main.rs`,
  `tests/contract.rs`
- ADRs: the ADR of the command from ticket 01, NUC-base-is-fixed, API-command-line-and-claim-exits

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the contract tests decide it, it touches no release
and no remote, and the stop is a test that stays red in two attempts on one cause.
