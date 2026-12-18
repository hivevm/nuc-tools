# Ticket: A port names its first release once

## What to build

The release from which `nuc` ports a check or a sensor stands in two places, and only tests keep
them in step:

- the table `gate::PORTED` (`src/gate.rs`) gives each check's rules a first release, as
  `rules::HOST_ADAPTERS` or `rules::CHECK_TABLES`, and each sensor a `first` in `Port::Sensor`;
- each rule tests the same constant itself, as `github_check_lists`, `github_template_identity`,
  `github_opens_no_issue`, and `docs_check_tables` do, and each sensor names it in its
  `Sensor::since`, as `work_measures::GIT_ONLY`, `release_notes::GIT_ONLY`, and `rule_load::SINCE`.

The gate takes each sensor's first release from `sense::ALL` by its name, and each rule's from the
rule, through one field of `rules::Rule` that names the release a rule reports from. `PORTED`
keeps only what the gate alone knows: the last release at which a moved file stands at its path,
and the fixups pass. A test that held the two copies to each other goes, with that reason. A rule
that reports from v0.11.0 names `rules::EARLIEST`.

Evidence, from the reviews of `nuc-v0-13`:

- ticket 17, review 1, a nit: `sense::EARLIEST` was a fourth name for `RELEASES[0]`;
- ticket 18, review 1, S1: a test excused the key `:blob` only while the blob list lacked v0.13.2,
  a test that would break at the next release;
- ticket 03, review 1, the must: the gate's table test exempted each row first changed at a
  release ahead of the blob list, so it no longer required two rules; the fix listed them by hand
  in a list `COMING`, which the finish of ticket 21 emptied and removed.

## Acceptance criteria

- [ ] Given `gate::PORTED` after the change, when a reader reads an entry of a sensor, then it
  names no first release, and the gate asks `sense::find` for it.
- [ ] Given a rule of `rules::ALL`, when the gate decides whether its check runs in-process at a
  release, then it reads that rule's first release from the rule, and a unit test shows it for a
  rule of v0.13.1 on a tree of v0.13.0.
- [ ] Given the release constants of `src/rules/mod.rs` and of the sensors, when the change lands,
  then each first release stands once, and `tests/releases.rs` still holds every rule and sensor
  to its row of `tests/parity/releases.tsv`.
- [ ] Given each test this ticket removes, when the hand-off is written, then it names the test
  and the reason.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/gate.rs`, `src/rules/mod.rs`, the rule modules under `src/rules/` that test a
  first release, `src/sense.rs`, `src/sense/work_measures.rs`, `src/sense/release_notes.rs`,
  `src/sense/rule_load.rs`, `tests/releases.rs`, `docs/ARCHITECTURE.md` (*Gate*)
- API-gate-reads-closed-runner-forms, API-sensors-ported-while-git-only,
  API-releases-decided-new-hooks-off, ARCH-rules-hooks-plans-with-findings
- The golden path of `docs/ARCHITECTURE.md`: a new rule names its first release in one place.

## Blocked by

- docs/plan/revision-2026-12-17/01-one-placement-of-the-release-a-tree-carries.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a rule or a sensor
whose first release in `PORTED` differs from the one it tests itself. The session names both and
asks the human which holds before it removes either.
