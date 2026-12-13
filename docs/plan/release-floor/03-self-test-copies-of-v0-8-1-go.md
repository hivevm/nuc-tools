# Ticket: The copies of the bash self-tests of v0.8.1 go

## What to build

The unit tests of the rules are held to the cases of the template's bash self-tests of v0.8.1, the
last release before its fixture tables, through the list beside `tests/bash_cases.rs`. Once `nuc`
decides no release before v0.11.0, those cases describe behaviour no tree reaches; the copies of
the template's fixture tables of v0.12.0 hold the rules instead. This ticket removes the copies of
v0.8.1 and keeps the one list of an inline self-test that has no table, that of the hooks pin check
of v0.12.0.

- The frozen lists of `test-check-docs.sh`, `test-check-traceability.sh`, and
  `test-check-devcontainer.sh` at v0.8.1 go, with their 164 rows of the list (119, 19, and 26).
- 166 `// bash: <name>` comments in 25 rule modules and `src/markdown.rs` name those cases. Each
  goes. The unit test under it stays where it tests behaviour of v0.11.0 or later; a test of an
  earlier release alone stays until ticket 04 or 05 removes its branch.
- The 20 cases of `test-check-hooks.sh` at v0.12.0 and their comments in the two `hooks/` rules
  stay.
- `tests/bash_cases.rs` cites TEST-template-tables-alone and fails on a list frozen at a release
  before v0.11.0. Its header says what it holds now.
- The human accepts TEST-template-tables-alone in this change, or before it. The change moves the
  citations of TEST-template-table-cases, by the steps of section 5 of the `propose-adr` skill.
- `docs/CONVENTIONS.md` and `docs/ARCHITECTURE.md` stop naming the copies of v0.8.1 where they name
  them.

## Acceptance criteria

- [ ] Given the change, when `cargo test` runs, then `tests/bash_cases.rs` passes with the list of
  the hooks pin check alone.
- [ ] Given a list under `tests/bash_cases/` frozen at v0.8.1, when `tests/bash_cases.rs` runs, then
  it fails naming the release.
- [ ] Given the change, when `tests/tables.rs` and `scripts/check-parity.sh` run, then both pass
  unchanged in what they compare.
- [ ] Given each unit test the change removes, when the hand-off is written, then it names the test
  and the release it tested.

## Read first

- Touches: `tests/bash_cases.rs`, `tests/bash_cases.tsv`, `tests/bash_cases/`, `src/rules/`,
  `docs/CONVENTIONS.md`, `docs/ARCHITECTURE.md`
- `docs/adr/TEST-template-tables-alone.md`: header, *Decision*, *Enforcement*
- `docs/CONVENTIONS.md`: "A port copies the bash, quirks included"
- The seam: `tests/bash_cases.rs` and the runner `tests/tables.rs`

## Blocked by

- docs/plan/release-floor/02-tracer-refuse-before-v0-11.md

## Mode

with the human: it removes tests and needs the acceptance of an ADR, and DEV-one-agent-one-ticket
allows no unattended work. The stop: when a case of v0.8.1 tests behaviour of v0.11.0 or later that
no case of the fixture tables of v0.12.0 and no variant covers, the session keeps its unit test,
lists the case here, and hands off for the human to judge.
