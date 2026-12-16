# Ticket: The revision-due sensor leaves out the changes a closed spec covers

## What to build

`nuc sense revision-due` reports on a tree of v0.13.0 and later as the bash sensor of that release
does, byte for byte:

- **v0.13.0.** The count of changes since the last design revision leaves out the changes a closed
  spec covers. The report names how many it left out and which specs, up to three. A spec is
  closed by deleting its `spec.md`. The sensor finds a spec's changes through these:
  - the merges of its branches `ticket/<spec>/`;
  - the merge that closes it;
  - the messages that name one of its tickets or the spec, such as `ticket 03 of <spec>`.
- **v0.13.1.** A closing merge counts only its own spec's changes.

The row `sense/revision-due` of `tests/parity/releases.tsv` names v0.13.0 and v0.13.1, ahead of
the corpus until ticket 11. The sensor scenarios gain rows with a closed spec, a ticket branch's
merge, and a closing merge.

## Acceptance criteria

- [ ] Given a history whose spec was closed after two ticket merges, when `nuc sense revision-due`
  runs on v0.13.0, then the count leaves those changes out and the report names the spec, as the
  bash's does; on v0.12.3 it counts them.
- [ ] Given four closed specs, when the sensor runs, then it names three, as the bash does.
- [ ] Given a closing merge that also carries a change of another spec, when the sensor runs on
  v0.13.1, then it leaves out only its own spec's changes; on v0.13.0 as the bash of v0.13.0.
- [ ] Given a message that names a ticket of a closed spec, when the sensor runs, then that change
  is left out as the bash leaves it out.
- [ ] Given `tests/parity/releases.tsv`, when `tests/releases.rs` runs, then the row names the
  releases the sensor reports by.

## Read first

- Touches: `src/sense/revision_due.rs`, `src/shell/sense.rs`, `tests/parity/releases.tsv`,
  `tests/parity/sensors.tsv`, `tests/contract.rs`
- `docs/adr/API-sensors-ported-while-git-only.md`: *Decision*, *Core*, for whether its core takes
  values or asks the shell
- The template's `scripts/sensor-revision-due.sh` and its self-test at v0.12.3, v0.13.0, and
  v0.13.1
- The seam: the sensor's unit tests and the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the sensor's
core would need to ask the shell, and the two conditions of the *Core* clause do not plainly hold,
the session writes the reads here and hands off.
