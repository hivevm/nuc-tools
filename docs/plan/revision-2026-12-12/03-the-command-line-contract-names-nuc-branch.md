# Ticket: The command-line contract names `nuc branch`

## What to build

API-command-line-declares-checks holds "every command of `nuc`" to one contract for the standard
output and the exit codes:

- each finding is one line on the standard output, "and nothing else stands there";
- 0 without a finding, 1 with findings, 2 when it cannot decide.

It names clauses of their own for `nuc measure` and `nuc sense`, not for `nuc branch`. The accepted
API-branch-commands-keep-remote-hooks decides otherwise for `nuc branch`, and the code follows
it:

- the standard output carries the script's lines, not findings;
- exit 1 means refused or stopped, with no finding (`End::Refused` maps to exit 1 in
  `src/shell/branch.rs`);
- a refusal of `nuc`'s own ends in a key `[branch/<name>:<reason>]`, a form the contract's key
  clause does not list.

Added by the revision of 2026-12-13: `nuc branch claim` (#137) ends with exit 2 where another
session was first (`End::Taken` in `src/branch.rs`), as its script does. That exit says the claim
lost a race, not that `nuc` cannot decide. Its refusals of `nuc`'s own add the reasons `identity`
and `sign`, and the transport's refusals (#138) end in `[branch/<name>:transport]`.

Two accepted ADRs now say different things about one command. The hand-off of #134 raised the
question under *Unsure*. A superseding ADR of API-command-line-declares-checks adds a clause for
`nuc branch`, as `API-command-line-with-sense` itself added one for `nuc sense` when it superseded
`API-command-line-with-measure`. The session runs the `propose-adr` skill, whose second step asks
the human; this revision could not.

## Acceptance criteria

- [ ] Given the record, when the human reads the proposal, then a proposed ADR supersedes
  API-command-line-declares-checks, carries every clause of it, and adds a `nuc branch` clause for
  the standard output, the exit codes, the exit 2 of a claim another session made first, and the
  key `[branch/<name>:<reason>]`.
- [ ] Given the proposal, when `scripts/check-docs.sh` and `scripts/sensor-plain-rules.sh` run,
  then both pass, and the index row mirrors the ADR's status and *Applies to*.
- [ ] Given the human's acceptance, when the change lands, then the `Verifies:` markers move by a
  map as the `propose-adr` skill's step 5 says, and a test of `tests/contract.rs` cites the new
  clause.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`, `tests/contract.rs`
- API-command-line-declares-checks (in full), API-branch-commands-keep-remote-hooks (*Decision*,
  *Output and exit*), `API-command-line-with-measure` (how the last supersession was cut)
- The `propose-adr` skill

## Blocked by

- None (can start immediately)

## Mode

with the human: a proposed ADR waits for the human's acceptance, and its interrogation asks the
human (NUC-decisions-are-proposed-then-accepted §3).
