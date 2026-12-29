# Ticket: nuc's own citations name the ADR in force, and move back on an older tree

## What to build

The source of `nuc` names `NUC-hooks-and-index-run-nuc` whole in every message and `decides` entry
that cites it today through `explain::HOOKS_RUN_NUC` or the macro `hooks_run_nuc!`. The shell moves
such a citation back to the old ADR where the tree's `docs/adr/` lacks the successor's file, so a
derived project sees exactly what it sees today: the old ADR on a tree of v0.16.0 or v0.17.0, the
successor on a tree that holds it (API-own-citations-follow-the-successor §1). `nuc explain` answers
for both identifiers as today (API-own-citations-follow-the-successor §2). Only the row of
`explain::SUCCESSORS` spells the old identifier, in two parts.

The survey of the design revision of take-up-v0-18-0 found the current form costly:

- 39 lines under `src/rules/` and one of `tests/check.rs` build the citation from
  `HOOKS_RUN_NUC` or `hooks_run_nuc!`, and the rules now import from `src/explain.rs`, which
  imports every rule to gather `nuc explain`: the two modules depend on each other.
- Review round 1 of #283 found that no test pinned the spelling of the old identifier; a test of
  `explain` now builds it from its parts.
- By the implementer's account, the take-up moved those citations with `nuc remap`, restored them by
  `git checkout -- src tests`, and then split the lines with a script that left lines short (ticket
  02).
- With the successor named whole, the map line of the next take-up moves the messages as `nuc
  remap` moves every other file. Only the one row of `SUCCESSORS` is spelt by hand.

The maintainer chose the spelling in two parts on 2026-12-29 among the forms offered then; this
form was not among them. The maintainer decides whether to take it.

An ADR is due before the code: a successor of API-own-citations-follow-the-successor, through
`propose-adr`. Its clause 1 decides the direction, from the old ADR to the successor, and that a
citation is the old identifier followed by a space and `§`. Its *Consequences* quote the case of
`Extends: NUC-hooks-run-nuc §9`, a field of the tree that a message quotes with its clause, which
this form would move otherwise.

Where `decides` names the successor, the exception for `devcontainer/git-settings` and clause 8 in
`tests/contract.nuc-decides` may fall: weigh it, as `nuc explain` of the old ADR exits 2 beyond the
shared clauses.

## Acceptance criteria

- [ ] Given a tree of v0.17.0 without the successor's file, when `nuc check` reports `hooks/pin`,
      `hooks/toml`, `devcontainer/nuc`, or `devcontainer/lock`, then each citation names the old
      ADR with its clause, byte for byte as nuc 0.16.5 prints it.
- [ ] Given a tree that holds `docs/adr/NUC-hooks-and-index-run-nuc.md`, when the same rules
      report, then each citation names the successor.
- [ ] Given the source, when it is searched for the old identifier, then it stands, in parts, only
      in the row of `explain::SUCCESSORS` and in the test that pins its spelling, and no message or
      `decides` entry under `src/rules/` takes its citation from `src/explain.rs`.
- [ ] Given `nuc explain` of either identifier with a shared clause, when it runs, then it lists
      the same rules as today.

## Read first

- Touches: `src/explain.rs`, `src/shell/mod.rs` (`cited`), `src/rules/hooks_pin.rs`,
  `src/rules/hooks_toml.rs`, `src/rules/devcontainer_nuc.rs`, `src/rules/devcontainer_lock.rs`,
  `src/rules/traceability_coverage.rs`, `tests/check.rs`, `tests/contract.rs`,
  `tests/contract.nuc-decides`
- ADR: API-own-citations-follow-the-successor, its Decision, Consequences, and Enforcement, which
  the successor ADR supersedes.
- The unit tests of `explain` and `a_finding_cites_the_successor_whose_file_the_tree_holds` of
  `tests/contract.rs` are the seam.

## Blocked by

- None (can start immediately); its ADR comes first.

## Mode

with the human: the ADR is the human's to accept, and it reverses the form the maintainer chose on
2026-12-29.
