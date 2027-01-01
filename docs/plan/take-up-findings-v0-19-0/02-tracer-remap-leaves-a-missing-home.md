# Ticket: Tracer: `nuc remap` leaves a citation whose home the tree lacks

## What to build

The tracer bullet of 0.16.14, through the core and the shell of `nuc remap`. A derived project
runs the map of v0.19.0 on its tree, which holds no `OPS-` file. Outside `docs/adr/`, a citation
of a moved clause now stays as it is. It is listed under `remap: references left to rewrite by
hand:`, and the run exits 2, as for a line `-` (hivevm/nuc#219). Under `docs/adr/` nothing
changes, since such a line already moves nothing there.

Without `--check`, `nuc remap` ends with the closing line that the successor of ticket 01 words,
such as `remap: moved 3 citations in 2 files` or `remap: nothing to move` (hivevm/nuc#211). It
stands on stderr, and the paths on stdout keep their bytes.

## Acceptance criteria

- [ ] Given a tree without the file of `OPS-template-cuts-its-releases`, and a document under
      `docs/` that links `NUC-releases-are-semver-tags §3`:
      - when `nuc remap` runs the map of v0.19.0, then the document keeps its bytes;
      - the citation is listed as left, and the exit is 2.
- [ ] Given the same tree, when `nuc remap --check` runs, then it prints no move for that citation,
      lists it as left, and exits 2.
- [ ] Given a map line of a criterion, when it runs, then the criterion moves as before.
- [ ] Given a tree that holds the home's file, when it runs, then the citation moves as before.
- [ ] Given a map that moves nothing, when `nuc remap` runs, then stderr ends in its closing line.
      Stdout is empty, and the exit is 0.
- [ ] Given each case of `test-remap.sh` of v0.17.0, when its contract test runs, then stdout and
      the exit are as before. Any change of stderr is the closing line alone.

## Read first

- Touches: `src/remap.rs`, `src/shell/` (the runner of `nuc remap`), `tests/remap.rs`,
  `docs/ARCHITECTURE.md` (where it names what `nuc remap` moves)
- The remap successor of ticket 01, its clauses 4 to 6 and 8.
- Golden path: the move of 0.16.13 (a249076d) and its tests.
- Seam: the contract tests of `tests/remap.rs`.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/01-the-adrs-of-0-16-14.md

## Mode

with the human: it changes the output of a command every take-up runs, and DEV-one-agent-one-ticket
allows no unattended work.
