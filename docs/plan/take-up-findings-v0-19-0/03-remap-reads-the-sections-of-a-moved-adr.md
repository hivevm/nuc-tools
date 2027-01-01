# Ticket: `nuc remap` reads the sections of a moved ADR

## What to build

Both parts of hivevm/nuc#216, in the form the remap successor of ticket 01 decides:

- **The list.** A map line may move a whole ADR. Each citation of a section of it without a
  number, such as its *Latitude*, is then listed on stderr under a heading of its own. The citation
  still moves, and the exit does not change. The session reads each, as step 5 of section 7 of the
  `normalize` skill asks.
- **The mark.** A map line such as `NUC-hooks-run-nuc#latitude -` keeps each citation of that
  section. It is listed as left, and the run exits 2. The rest of the ADR moves by its own line.

The map format keeps every line it read before. A map without a section line prints what it
printed before, but the listed sections.

## Acceptance criteria

- [ ] Given an accepted project ADR that links `NUC-hooks-run-nuc.md#latitude`, and the map line
      `NUC-hooks-run-nuc NUC-hooks-and-index-run-nuc`:
      - when `nuc remap` runs on a tree that holds the new file, then the citation moves;
      - stderr lists it under the heading of sections.
- [ ] Given the same tree and the extra line `NUC-hooks-run-nuc#latitude -`, when it runs, then the
      citation of the *Latitude* keeps its bytes and is listed as left. A citation of a clause
      moves, and the exit is 2.
- [ ] Given a section line whose identifier no other line moves, when the map is read, then a test
      pins what the successor decides.
- [ ] Given each case of `test-remap.sh` of v0.17.0, when its contract test runs, then it passes
      as after ticket 02.

## Read first

- Touches: `src/remap.rs`, `tests/remap.rs`
- The remap successor of ticket 01, its clauses 3 to 6.
- Seam: the contract tests of `tests/remap.rs`, and the unit tests of the map reader in
  `src/remap.rs`.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/02-tracer-remap-leaves-a-missing-home.md

## Mode

with the human: it widens the map format the notes of every release use, and
DEV-one-agent-one-ticket allows no unattended work.
