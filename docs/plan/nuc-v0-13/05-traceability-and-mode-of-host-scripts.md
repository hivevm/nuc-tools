# Ticket: The traceability rules and `shell/mode` check v0.13.0 and v0.13.1, the host scripts included

## What to build

`nuc check` checks a tree of v0.13.0 and later as the traceability check and the shell lint of
that release do:

- **`traceability/citations`, reason `split`** (v0.13.0). A `Verifies:` marker that ends in `,` or
  `and`, with a line of identifiers after it, fails. `and` now joins the identifiers of a marker.
- **`traceability/sensor-tests`** (v0.13.1). A sensor `scripts/host/<host>/sensor-*.sh` needs its
  self-test `test-sensor-*.sh` in the same directory.
- **`traceability/criteria` and `traceability/coverage`.** The whole script changed at v0.13.0 and
  v0.13.1, but these parts check alike. Their rows give the reason.
- **`shell/mode`** (v0.13.1). A script `scripts/host/<host>/*.sh` is held to mode 100755, as
  `held_script` of `scripts/lib/host.sh` holds it. At v0.13.2 ShellCheck runs in batches, which
  the rule does not read; the row gives the reason.

`rules::RELEASES` gains the releases these rules read. The rows of `tests/parity/releases.tsv`
stand ahead of the corpus until ticket 11. The pending cases of `check-traceability.txt` and
`check-shell.txt` on this ticket agree.

## Acceptance criteria

- [ ] Given a marker `Verifies: G-1,` with `Q-1` on the next line, when `nuc check` runs on
  v0.13.0, then it reports `[traceability/citations:split]`; on v0.12.3 it does not.
- [ ] Given a marker `Verifies: G-1 and Q-1`, when `nuc check` runs on v0.13.0, then both
  identifiers count as cited.
- [ ] Given `scripts/host/github/sensor-x.sh` without `test-sensor-x.sh` beside it, when `nuc check`
  runs on v0.13.1, then `traceability/sensor-tests` reports it; on v0.13.0 it does not.
- [ ] Given `scripts/host/github/check-x.sh` tracked with mode 100644, when `nuc check` runs on
  v0.13.1, then `shell/mode` reports it; a file under `scripts/host/github/fixtures/` is not held.
- [ ] Given `tests/parity/releases.tsv`, when `tests/releases.rs` runs, then each row's rule reads
  its releases, or its reason covers them.
- [ ] Given the copies of v0.13.2, when `tests/tables.rs` runs, then no case of these rules stays
  pending on this ticket.

## Read first

- Touches: `src/traceability.rs`, `src/rules/traceability_citations.rs`,
  `src/rules/traceability_sensor_tests.rs`, `src/rules/traceability_criteria.rs`,
  `src/rules/traceability_coverage.rs`, `src/rules/shell_mode.rs`, `src/rules/mod.rs`,
  `src/shell/mod.rs`, `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`,
  `tests/contract.rule-keys`, `tests/tables.cases`
- `docs/adr/NUC-decisions-cite-tests.md`: *Decision*, clauses 2 to 6, for the marker;
  `docs/adr/API-releases-decided-from-v0-11.md`: clause 6
- The template's `scripts/check-traceability.sh`, `scripts/check-shell.sh`, and
  `scripts/lib/host.sh` at v0.13.0, v0.13.1, and v0.13.2
- The seam: the rules' unit tests, `tests/tables.rs`, `tests/releases.rs`

## Blocked by

- docs/plan/nuc-v0-13/02-tables-of-v0-13-2.md
- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the marker reader is a
parser of repository content. The stop: where the reading of `and` changes what this repository's
own traceability check finds in its tests, the session lists the files here and hands off.
