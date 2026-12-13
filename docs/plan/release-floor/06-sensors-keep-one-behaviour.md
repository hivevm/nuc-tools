# Ticket: The sensors keep one behaviour from v0.11.0 on

## What to build

`nuc sense` reports each sensor as the bash sensor of the release the tree carries, and five
sensors branch on releases from v0.6.2 to v0.10.0: the place of a module, the options and the
positional arguments, the split of prose, the fences, the record by category, the rule keys, the
held list items, `--require`, the keyed findings, the ordinal after a date, and the files a test
names. Since the tracer, `nuc sense` refuses a tree before v0.11.0, so none of these branches is
reached. This ticket removes them. The changes from v0.11.0 on stay: the linear history of
review-binding at v0.11.0 and the tokens of plain-rules at v0.11.1.

The branches to remove, counted on `main` at d6e86fc as lines outside the tests that read a release
before v0.11.0:

| Module | Lines | Constants that go |
|---|---|---|
| `src/sense/binding_adrs.rs` | 27 | v0.6.2, v0.7.0, v0.8.0, v0.8.1, v0.9.0, v0.10.0 |
| `src/sense/plain_rules.rs` | 20 | v0.8.1, v0.9.0, v0.9.1, v0.10.0 |
| `src/sense/review_binding.rs` | 11 | v0.7.0, v0.9.0, v0.10.0; v0.11.0 becomes always true |
| `src/sense/revision_due.rs` | 7 | v0.6.2, and its read of the record before v0.9.0 |
| `src/shell/sense.rs` | 6 | the arguments, `--require`, and the listing before v0.10.0 and v0.9.0 |
| `src/sense/tests_kept.rs` | 5 | v0.6.2, v0.10.0 |
| the `since` of the eight sensors | 8 | a `since` before v0.11.0, where the floor decides it |

The unit tests that set a release before v0.11.0 go with each branch: 10 of the 13 tests of
binding-adrs, 7 of the 11 of review-binding, and about 10 in the other sensors. The rows
`sense/<name>` of `tests/parity/releases.tsv` keep the releases from v0.11.0 on. The sensor
scenarios and `tests/parity/sensor-exits.tsv` lose what names only an earlier release.

## Acceptance criteria

- [ ] Given the change, when `scripts/check-parity.sh` runs, then the sensor scenarios pass with
  the same runs on the trees that stay.
- [ ] Given the change, when `tests/tables.rs` runs the table of plain-rules, then every case agrees
  or is listed as before.
- [ ] Given a tree of v0.11.0, when `nuc sense review-binding` runs on a history with a merge, then
  it reports as the bash of v0.11.0 does.
- [ ] Given the change, when `grep` looks for a release constant before v0.11.0 under `src/sense/`
  and in the shell's sensor module, then it finds none.

## Read first

- Touches: `src/sense.rs`, `src/sense/`, `src/shell/sense.rs`, `tests/parity/releases.tsv`,
  `tests/parity/sensors.tsv`, `tests/parity/sensor-exits.tsv`, `tests/parity/sensor-scenarios.sh`
- `docs/adr/API-sensor-cores-ask-the-shell.md`: *Decision*, the clause *Release*
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, clause 5
- `docs/ARCHITECTURE.md`: the paragraph on `nuc sense`
- The seam: the unit tests of each sensor, the sensor scenarios of the parity harness

## Blocked by

- docs/plan/release-floor/02-tracer-refuse-before-v0-11.md

## Mode

with the human: it removes code and tests of the sensors, which the gates run, and
DEV-one-agent-one-ticket allows no unattended work. The stop: when removing a branch changes a
report or an exit on a tree of v0.11.0 or later, the session restores the branch, writes here which
one, and hands off.
