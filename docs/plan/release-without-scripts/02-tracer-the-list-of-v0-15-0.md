# Ticket: tracer — `nuc gate` runs the list of v0.15.0 on the pinned tree

## What to build

`nuc` knows template release v0.15.0 as a release with a list, and the binary carries that list.
The list is cut from the runner of the template's `main` at the pinned commit, the last runner.
On the pinned tree without `scripts/`, `nuc gate` runs every entry in-process and starts no bash.
Entries that fail there for a script the tree no longer ships are the work of later tickets, and
this ticket names each.

## Acceptance criteria

- [ ] Given the template's `main` at the pinned commit, when the corpus pins it, then it pins the
  tree with `scripts/` and the tree without them, as the release will remove them.
- [ ] Given the list, when its test runs, then each rule `nuc check` runs at v0.15.0 stands in
  exactly one entry, but those clause 13 exempts; each sensor and the fixups check have an entry;
  `shell/mode` has one of its own; the GitHub adapter's entries stand in it; and each label but that
  of `shell/mode` is the last runner's.
- [ ] Given the pinned tree without `scripts/` and no bash on the `PATH`, when `nuc gate` runs, then
  it runs every entry and starts no process but git; each entry that fails is named in the
  hand-off with the ticket that fixes it.
- [ ] Given the pinned tree with `scripts/`, when the parity harness compares the list with the
  runner, then every entry agrees but those named above.
- [ ] Given a tree of v0.14.2 to v0.14.5, when the tests and the parity harness run, then every
  verdict is the same as before.
- [ ] Given the list's blobs, when the pinned commit moves, then a test fails and names the blob.

## Read first

- Touches: `src/gate/lists.rs`, `src/gate.rs`, `src/placement.rs`, `src/catalogue.rs`,
  `src/gate.blobs`, `tests/releases.rs`, `tests/tables.blobs`, `tests/passes.blobs`,
  `tests/parity/corpus.toml`, `tests/contract.rs`, `src/runner/tests.rs`
- API-gate-runs-runner-lists clause 13; API-releases-nuc-knows; TEST-parity-corpus-pinned;
  TEST-template-tables-copied
- The golden path: the fixture list of the core's unit tests in `src/gate/tests.rs`
- The seam: the core's unit tests, then a contract test on the binary

## Blocked by

- None (can start immediately)

## Mode

with the human: the pinned commit is the maintainer's, and DEV-one-agent-one-ticket allows no
unattended work. The stop: where the template's `main` has moved past the pinned commit, the
session asks before it pins again.
