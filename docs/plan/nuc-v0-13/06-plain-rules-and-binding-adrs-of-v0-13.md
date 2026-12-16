# Ticket: The plain-rules and binding ADRs sensors report as v0.13.0 and v0.13.1

## What to build

`nuc sense plain-rules` and `nuc sense binding-adrs` report on a tree of v0.13.0 and later as the
bash sensors of that release do, byte for byte:

- **plain-rules** (v0.13.0). With `--require`, `rules/long-sentence:words` fails in a project ADR
  that is proposed at the change, at its base, or at any commit of the range.
- **binding-adrs** (v0.13.0). It lists each path of a predecessor's *Applies to* that a proposed
  successor drops. It reads the `Supersedes:` field with the readers `scripts/lib/adr.sh` gained,
  `adr_field_block` and `adr_refs`.
- **binding-adrs** (v0.13.1). `--sections` prints an *Applies to* written in prose whole
  (`has_prose`).

`scripts/lib/adr.sh` changed at v0.13.0, and every sensor that sources it reports by that release
or gives the reason in its row. The rows `sense/plain-rules` and `sense/binding-adrs` of
`tests/parity/releases.tsv` name the releases, ahead of the corpus until ticket 11. The sensor
scenarios gain rows that reach the new behaviour. They compare on the trees of v0.13.x once ticket
11 pins them. The pending cases of `plain-rules.txt` on this ticket agree.

Ticket 18 builds the rule-load sensor on the `--sections` report of v0.13.2.

## Acceptance criteria

- [ ] Given a proposed project ADR with a sentence of 26 words on an added line, when
  `nuc sense plain-rules --require` runs on v0.13.0, then it exits 1 with the bash's report; on
  v0.12.3 it exits 0.
- [ ] Given the ADR proposed at the base and accepted at the head, or proposed at one commit of the
  range only, when the sensor runs on v0.13.0, then it fails as the bash does.
- [ ] Given a proposed successor whose *Applies to* drops a path of its predecessor, when
  `nuc sense binding-adrs` runs on v0.13.0, then it lists that path as the bash does.
- [ ] Given an ADR in force whose *Applies to* is prose over several lines, when
  `nuc sense binding-adrs --sections` runs on v0.13.1, then it prints it whole; on v0.13.0 as
  before.
- [ ] Given `tests/parity/releases.tsv`, when `tests/releases.rs` runs, then each row names the
  releases its sensor reports by, or a reason covers them.
- [ ] Given the copy of `plain-rules.txt`, when `tests/tables.rs` runs, then no case stays pending
  on this ticket.

## Read first

- Touches: `src/sense/plain_rules.rs`, `src/sense/binding_adrs.rs`,
  `src/sense/binding_adrs/tests.rs`, `src/adr.rs`, `src/shell/sense.rs`,
  `tests/parity/releases.tsv`, `tests/parity/sensors.tsv`, `tests/tables.cases`,
  `tests/contract.rs`
- `docs/adr/API-sensors-ported-while-git-only.md`: *Decision*, *Core* and *Release*
- The template's `scripts/sensor-plain-rules.sh`, `scripts/sensor-binding-adrs.sh`, and
  `scripts/lib/adr.sh` at v0.12.3, v0.13.0, and v0.13.1
- The golden path: the sensors' release branches, and their scenario rows
- The seam: the sensors' unit tests, `tests/tables.rs`, the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/02-tables-of-v0-13-2.md
- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the sensors parse ADR
files. The stop: where a report of v0.13.0 needs a git call the bash does not make, the session
writes the call here and hands off.
