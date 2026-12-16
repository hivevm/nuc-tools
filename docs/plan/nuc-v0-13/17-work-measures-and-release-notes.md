# Ticket: `nuc sense` ports the work-measures and release-notes sensors from v0.13.1

## What to build

From v0.13.1 on, the two sensors read git alone, so `nuc sense` ports them, as
API-sensors-ported-while-git-only decides:

- **`nuc sense work-measures`**. For each of the ten newest merges on the first-parent line of
  `main`, it reports the branch, the whole hours from the branch's first commit to its merge, and
  the rounds of review of the Measures line of the branch's hand-off commit. `main` is
  `origin/main` where it exists, else `main`. At v0.13.2 it also reads `repeats <n>` and words
  `repeats unknown`.
- **`nuc sense release-notes [--since <tag>]`**. For each merge on the first-parent line since the
  last release tag, the oldest first, it prints the field `A derived project acts on` and where it
  came from: the hand-off commit, or without one the merge message.

This ticket adds v0.13.2 to `rules::RELEASES`, since work measures reads `repeats` from that
release on. Rule load (ticket 18) needs it as well.

Both find the hand-off commit with the finder of ticket 09, and name a merge with its
`merge_name`. Before v0.13.1 both exit 2 with `[sense/<name>:release]`, since their bash asks the
host there. `nuc sense` reports byte for byte as the bash of v0.13.1 and v0.13.2.

The port brings the rows `sense/work-measures` (v0.13.1, v0.13.2) and `sense/release-notes`
(v0.13.1) of `tests/parity/releases.tsv`, the sensor scenarios with merges, hand-off commits, and
tags, and the names in `nuc sense`'s list. The gate's table names both in ticket 21.

## Acceptance criteria

- [ ] Given `rules::RELEASES`, when this ticket lands, then it names v0.13.2, which the
  work-measures sensor reads first. A tree that says `unreleased` is then placed at v0.13.2 by
  `nuc sense`, as the gate places it after ticket 21, and the blob-list test of ticket 03 still
  passes, v0.13.2 being on its list of releases ahead of the blob list.

- [ ] Given a history with merges whose branches carry hand-off commits with Measures lines, when
  `nuc sense work-measures` runs on v0.13.1 and on v0.13.2, then its report equals the bash's of
  that release, byte for byte.
- [ ] Given a Measures line with two repeats fields, or as many repeats as rounds, when the sensor
  runs on v0.13.2, then it says `repeats unknown`, as the bash does.
- [ ] Given merges since a tag, with a field in a hand-off commit, in a merge message only, and in
  neither, when `nuc sense release-notes` runs on v0.13.1, then its report equals the bash's.
- [ ] Given `--since` a name that is no tag, when `nuc sense release-notes` runs, then it exits 2.
- [ ] Given a tree of v0.13.0, when either sensor runs, then it exits 2 with
  `[sense/<name>:release]`.
- [ ] Given the sensor scenarios on the pinned trees of v0.13.1 and v0.13.2, when the parity
  harness runs, then `nuc` and the bash agree byte for byte.

## Read first

- Touches: `src/sense/work_measures.rs` (new), `src/sense/release_notes.rs` (new), `src/sense.rs`,
  `src/rules/mod.rs`, `src/shell/sense.rs`, `tests/contract.rs`, `tests/parity/releases.tsv`,
  `tests/parity/sensors.tsv`, `tests/parity/sensor-exits.tsv`, `scripts/lib/sensor-parity.sh`
- `docs/adr/API-sensors-ported-while-git-only.md`: *Decision* and *Enforcement*
- The template's `scripts/sensor-work-measures.sh`, `scripts/sensor-release-notes.sh`,
  `scripts/lib/git.sh`, and their self-tests at v0.13.1 and v0.13.2
- The golden path: ticket 09's finder of the hand-off commit, and the port of the backlog sensor
- The seam: the sensors' unit tests, the contract tests, the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/09-review-binding-reads-the-hand-off-commit.md
- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the sensors parse commit
messages. The stop: where the hours of work-measures depend on a time zone or a date git prints
otherwise than the port reads it, the session writes the case here and hands off.
