# Ticket: The commits a document cites are reachable

## What to build

A rule `docs/cited-commits`, off until `nuc.toml` names it, fails a document under `docs/` that
cites a commit `HEAD` does not reach. A rebase then leaves no citation of an object that no branch
holds. This is check 4 of #332, decided by the ADR drafted as `API-cited-commits-reachable`.

The core reads the words of 7 to 40 lower-case hex digits. The shell asks git, once per word, for
the object and whether `HEAD` reaches it, and hands the answers to the core as values
(ARCH-rules-hooks-plans-with-findings). A `NUC-` ADR is not read.

## Acceptance criteria

- [ ] Given a file under `docs/` that cites a commit `HEAD` does not hold, when the rule runs,
      then it fails `docs/cited-commits:unreachable` at the word's `file:line`.
- [ ] Given an ancestor of `HEAD`, a word of no object, and a blob's id, when it runs, then each
      passes.
- [ ] Given a shallow clone and a cited commit not found as an ancestor, when it runs, then it
      fails `docs/cited-commits:shallow`, or as the ADR decides.
- [ ] Given the same citation in a `NUC-` ADR, when it runs, then it passes.
- [ ] Given a `nuc.toml` that does not name the rule, when `nuc check` runs, then no finding of the
      rule stands. No git call for it is made.
- [ ] Given `nuc explain docs/cited-commits`, when it runs, then it names the ADR.
- [ ] Given this repository's tree, when the built `nuc` runs the rule, then the hand-off names
      each finding, and fixes each outside an accepted ADR.

## Read first

- Touches: `src/rules/`, `src/rules/mod.rs`, `src/shell/`, `tests/check.rs`,
  `tests/contract.rule-keys`
- The ADR drafted as `API-cited-commits-reachable`; TEST-fixtures-keep-own-home for the fixture
  repositories; SEC-git-transport-on-users-route for the git calls.
- mbrigl/imedge `scripts/check-cited-commits.sh` and its self-test for the cases.
- The golden path: `src/rules/docs_adr_clauses.rs`, and a rule whose inputs the shell gathers from
  git, such as `docs/base-blobs`.

## Blocked by

- docs/plan/nuc-0-16-15/01-the-adrs-of-the-seven-checks.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended ticket.
