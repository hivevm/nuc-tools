# Ticket: One git adapter for the sensors

## What to build

`src/shell/sense.rs` wraps git four times for the sensors' cores, each adapter written by another
ticket of `nuc-v0-13`:

- `RevisionHistory`, for `revision-due` (ticket 07);
- `PlainHistory`, for `plain-rules` (ticket 06);
- `ReviewRepo`, for `review-binding` (tickets 08 and 09);
- `MergeRepo`, for `work-measures` and `release-notes` (ticket 17).

Each wraps `git::run_bytes` or `git::status_and_output` with its own helpers, such as `git`,
`status`, `lines`, `written`, and `mapped`. Each writes its own `is_ancestor`, `rev_list`, or
`log`. Three name their sensor in the code, where `MergeRepo` takes it as a field.

One shell adapter takes their place. It holds the repository's root and the name of the sensor it
refuses for, and it implements each core's trait: `revision_due::History`, `plain_rules::History`,
`review_binding::Repo`, `change::Merges`, `change::Log`, `work_measures::History`, and
`release_notes::History`. Where two sensors read git's exit status differently, as the bash of
each does, the adapter keeps one helper for each reading, named by what it reads, not one per
sensor. A core's trait does not change.

Evidence: the review of the whole branch `feat/nuc-v0-13` after its rebuild, finding 6. The reviews
of the single tickets saw one adapter each and could not see them side by side; the design revision
filed none of this.

## Acceptance criteria

- [ ] Given `src/shell/sense.rs` after the change, when a reader searches it for a type that wraps
  git for a sensor's core, then one type stands there, and it implements each trait listed above.
- [ ] Given each git command a sensor runs, when the adapter runs it, then the sensor's refusal
  names that sensor, and the contract tests of the sensors pass unchanged.
- [ ] Given two sensors that read git's status differently, when the change lands, then each
  reading stands in one helper, and a unit test or a contract test shows each.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/shell/sense.rs`, `src/shell/git.rs`, `docs/ARCHITECTURE.md` (*Sensors*)
- API-sensors-ported-while-git-only, ARCH-rules-hooks-plans-with-findings
- The traits of the cores in `src/sense/revision_due.rs`, `src/sense/plain_rules.rs`,
  `src/sense/review_binding.rs`, `src/sense/change.rs`, `src/sense/work_measures.rs`, and
  `src/sense/release_notes.rs`

## Blocked by

- docs/plan/revision-2026-12-17/03-the-gate-module-splits-by-concept.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a sensor whose
reading of git's status or output would change under the shared adapter. The session names it and
asks before it changes what the sensor reports.
