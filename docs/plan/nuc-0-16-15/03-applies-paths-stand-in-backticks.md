# Ticket: The paths of *Applies to* stand in backticks

## What to build

A rule `docs/adr-applies-paths`, off until `nuc.toml` names it, fails a path that the
*Applies to* of a draft project ADR names outside a code span. A project that turns it on no
longer loses an ADR from `nuc sense binding-adrs`, which reads only backticked paths. This is
check 1 of #332, decided by the ADR drafted as `API-applies-paths-stand-in-backticks`.

The rule copies the form of `docs/adr-clauses`. It has a key and a reason, its `decides`, and a
text for `nuc explain`. It joins the rules `nuc` carries and the key list.

## Acceptance criteria

- [ ] Given a draft project ADR whose *Applies to* names `scripts/x.sh` bare, when the rule
      runs, then it fails `docs/adr-applies-paths:bare` at that line, naming the word.
- [ ] Given the same path in backticks, or a word such as `e.g.`, when it runs, then it passes.
- [ ] Given a bare path in an ADR that is not a draft, or in a `NUC-` ADR, when it runs, then it
      passes.
- [ ] Given a file name without a slash that the tree tracks, such as `Makefile`, bare, when it
      runs, then it fails.
- [ ] Given a `nuc.toml` that does not name the rule, when `nuc check` runs, then no finding of
      the rule stands. `tests/tables.cases` is unchanged.
- [ ] Given `nuc explain docs/adr-applies-paths`, when it runs, then it prints a text that names
      the ADR.
- [ ] Given this repository's tree, when the built `nuc` runs the rule, then the hand-off names
      what it finds.

## Read first

- Touches: `src/rules/`, `src/rules/mod.rs`, `tests/check.rs`, `tests/contract.rule-keys`
- The ADR drafted as `API-applies-paths-stand-in-backticks`; API-clause-citations-name-held-clauses
  as the golden path, with `src/rules/docs_adr_clauses.rs`.
- mbrigl/imedge `scripts/check-adr-applies-paths.sh` for what counts as a path.
- The seam: the check suite.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
