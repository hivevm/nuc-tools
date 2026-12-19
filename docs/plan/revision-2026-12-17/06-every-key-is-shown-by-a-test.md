# Ticket: Every key is shown by a test

## What to build

`tests/contract.rs` holds every key `nuc` declares to `tests/contract.rule-keys`, and a key stays
once listed. Nothing holds that a test shows each key: a refusal `nuc` adds beyond its bash can
land with its key listed and no run that reaches it.

A test of `tests/contract.rs` fails on each key of `tests/contract.rule-keys` that no test and no
table of the suite names. It reads the places a key is shown in:

- the tests under `tests/` and the unit tests under `src/`;
- the copies of the template's tables under `tests/tables/` and `tests/passes/`, by the columns in
  which they name a rule and a reason;
- the variants and the normalization table of the parity harness under `tests/parity/`.

A key that only a run the suite cannot make shows, such as one the bash alone prints, stands in a
list beside the test with its reason, as `tests/tables.cases` lists a case that does not agree.
The finding names the key and says to add a test or list it with a reason.

A literal search for each key of the list in `tests/` and `src/` misses the keys a table names by
its columns, so it overcounts the unshown ones; the session sorts each key into shown, listed, or
untested by reading the tests.

Evidence: the reviews of `nuc-v0-13` found a refusal or a reading that no test decided in thirteen
of its 21 tickets. Of these, a check of the keys would have shown two:

- ticket 17, review 1, M1: the key `[sense/release-notes:name]` was listed as stable, and no test
  reached it;
- ticket 18, review 1, S2: the refusal `[sense/rule-load:file]` for a file that is gone between
  two reads had no test.

The other findings are readings that a key does not name, which
[DEV-review-reads-surviving-mutants](../../adr/DEV-review-reads-surviving-mutants.md), proposed,
takes up, and the ticket `docs/plan/revision-2026-12-17/14-the-review-reads-surviving-mutants.md`
implements.

## Acceptance criteria

- [ ] Given a key added to `tests/contract.rule-keys` and declared by a rule, which no test or
  table names, when `cargo test` runs, then the new test fails and names the key.
- [ ] Given a key a table under `tests/tables/` names by its columns, when the test runs, then it
  counts the key as shown.
- [ ] Given a key in the list of exceptions without a reason, or one that a test also shows, when
  the test runs, then it fails.
- [ ] Given this repository's tree, when the test runs, then it passes, and the hand-off lists each
  key the session added a test for and each it listed, with the reason.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes.

## Read first

- Touches: `tests/contract.rs`, `tests/contract.rule-keys` (read only), a new list beside it,
  tests the session adds under `tests/`
- API-command-line-with-branch (the key and the list of keys), API-config-refusals-keyed,
  NUC-decisions-cite-tests, TEST-template-tables-alone
- `docs/CONVENTIONS.md`: *A port copies the bash, quirks included* (the byte classes `nuc`
  refuses, each pinned by a fixture that shows exit 2)

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: more than ten keys
that the session can neither show by a test within the ticket nor list with a reason a reader
accepts. It lists them and asks the human which to test here and which to file.
