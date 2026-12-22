# Ticket: The releases nuc knows stand in one place

## What to build

Which template releases `nuc` knows, and at which of them it compares a tree, is written in many
places: `rules::RELEASES` and `EARLIEST`, the release lines of `src/gate.blobs` that
`tests/releases.rs` and `scripts/check-parity.sh` read as the list, the rows of
`tests/parity/{corpus.toml,releases.tsv,gates.tsv,sensors.tsv,variants.tsv}`, `tests/tables.blobs`,
`tests/passes.blobs`, `src/gate.host.blobs`, and the `since` of `sense::ALL`. The question "at
which release does nuc compare this tree" has three answers: `placement::Checked` for `nuc check`,
the catalogue's lookup for the gate and rule-load, and `lists::ships_runner` beside
`lists::source` for the hooks and the carried lists.

One list of the releases, in the core, answers every one of these questions, and the test and
harness data derive from it or are checked against it; one function answers the compared release.

Evidence:

- the hand-off of #189 (e6db45c9), *Disagreed*: `nuc check` compared a tree of v0.14.3 at the
  newest release it knew, `nuc gate` and rule-load did not; f0ab63b5 then restated the rule in 11
  files;
- the same hand-off, *Unsure*: `gate-parity.sh` and `tests/releases.rs` need a line of
  `src/gate.blobs` for each pinned release, which API-gate-runs-without-runner §4 does not ask;
- each port of a release touched 33 or 34 files (64bbce43, 7b4e128e), 51 for two (559ade19), and
  each needed a follow-up for its measured cost (59e287d7, f2c9072b) and its take-up row (1fcb15ed,
  6d976a94).

## Acceptance criteria

- [ ] Given the source after the change, when a reader asks which releases `nuc` knows, then one
  constant of the core answers, and every other list is derived from it or a test fails where it
  differs.
- [ ] Given a tree of a release newer than the newest known, when `nuc check`, `nuc gate`,
  `nuc sense rule-load`, and a hook place it, then all four call one function for the compared
  release.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/rules/mod.rs`, `src/placement.rs`, `src/catalogue.rs`, `src/gate/lists.rs`,
  `src/sense/rule_load.rs`, `src/shell/sense.rs`, `tests/releases.rs`, `scripts/check-parity.sh`,
  `scripts/lib/gate-parity.sh`, `tests/parity/`
- API-releases-from-v0-14-2, API-sensors-at-latest-known-release, API-gate-runs-without-runner §4,
  TEST-parity-corpus-v0-14-2

## Blocked by

- None (can start immediately). Ticket 06 was to decide the shape in one ADR first; the human
  sent that consolidation to the next normalization (ticket 07), so this change moves no decision
  and keeps `Input::Release`, `on_every_release`, and `Checked::OnEveryRelease`.

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a change of what a
release decides, or a decision no accepted ADR covers.
