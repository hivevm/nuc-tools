# Ticket: The code for NUC-checks-are-bash in force goes

## What to build

On every tree `nuc` 0.16.0 decides, `NUC-checks-run-by-nuc` is the ADR of the checks. As the floor's
ADR says, the code that asks for the old one goes:

- each message, refusal, and `nuc explain` text that cites NUC-checks-are-bash where a tree's copy
  is in force cites the successor alone;
- the shims refuse citing `NUC-checks-run-by-nuc` alone, without the fallback of
  API-shims-cite-adr-in-force; their blobs and the hooks' contract tests follow;
- `traceability/sensor-tests` asks for the successor alone, and the type that chooses between the
  two ADRs goes;
- `traceability/coverage` counts the clauses of the successor alone;
- the keys that no run can reach any more stay listed, and `tests/contract.unshown` names each
  with its reason;
- `docs/adr-refs` skips each file a blob list pins, as the copied tables and the hooks are, so that
  a pinned copy may keep an identifier whose file a later release deletes. The ADR of ticket 01
  for the copied tables decides it.

Ticket 12 takes up v0.16.0 after this ticket, which keeps the file of NUC-checks-are-bash,
superseded. The take-up of v0.17.0 after the pin of 0.16.0 deletes it, and from then on
`docs/adr-refs` of `nuc` 0.15.0 would fail each line outside the record that names it as
`unmatched`. The ticket-12 run of 2026-12-27 found these files naming it, by line count:

- `shims/pre-commit`, `shims/pre-merge-commit`, `shims/pre-push`, one each
  (`checks_clause="NUC-checks-are-bash §6"`);
- `src/hook.rs` 1, `src/rules/shell_mode.rs` 4, `src/rules/traceability_coverage.rs` 3,
  `src/rules/traceability_sensor_tests.rs` 8, `src/shell/tree.rs` 1;
- `tests/check.rs` 22, `tests/contract.rs` 2, `tests/hooks.rs` 6.

Each goes or names the successor. A test that must still write the old identifier into a fixture
builds it at run time, as TEST-copies-keep-foreign-identifiers §5 asks. The copied tables are ticket
12's.

## Acceptance criteria

- [ ] Given the source and the shims, when they are searched for NUC-checks-are-bash, then only the
      record and the copied tables name it.
- [ ] Given a tree of v0.16.0 with a sensor whose self-test cites `NUC-checks-run-by-nuc`, when
      `nuc check` runs, then `traceability/sensor-tests` reports nothing on it; a self-test that
      cites neither still fails.
- [ ] Given a project on v0.16.0, when its pre-commit hook refuses, with `nuc` and without it, then
      the refusal cites `NUC-checks-run-by-nuc`. Each case of the hooks' contract tests asserts the
      exit code and the key.
- [ ] Given the contract test of the keys, when it runs, then each key that ticket 01 drops is gone
      from both lists. Each key it keeps is shown or listed with its reason.
- [ ] Given a file pinned by a blob list that names an ADR the tree lacks, when `nuc check` runs,
      then `docs/adr-refs` reports nothing on it; the same line in a file no list pins still fails
      as `unmatched`.

## Read first

- Touches: `src/rules/mod.rs`, `src/rules/traceability_sensor_tests.rs`,
  `src/rules/traceability_coverage.rs`, `src/rules/shell_mode.rs`, `src/traceability.rs`,
  `src/shell/tree.rs`, `src/hook.rs`, `src/rules/docs_adr_refs.rs`, `shims/`, `tests/hooks.rs`,
  `tests/contract.rule-keys`,
  `tests/contract.unshown`, `tests/tables.cases`
- The ADRs ticket 01 lands for the floor and the keys, and API-shims-cite-adr-in-force
- The golden path: ticket 04 of nuc-0-15-0 in the history, which moved the texts to the successor
- The seam: the rule tests, the explain tests, and the hooks' contract tests

## Blocked by

- docs/plan/nuc-0-16-0/02-the-floor-at-v0-16-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The tickets are worked in order
on feat/nuc-0-16-0; its pushes and draft pull request are the human's to approve, the merge is the
human's. The stop: two red runs of the gate on one cause.
