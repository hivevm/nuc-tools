# Ticket: `rule-load` runs, and `red-commits` is ported, without the scripts

## What to build

On the pinned tree without `scripts/`, `nuc sense rule-load` reports as the ADR of ticket 01
decides, in place of exit 2 for a missing blob. `nuc sense red-commits` runs the list of the
release each commit carries, in-process, on the newest merges of `main`, and reports each commit
that is red alone, as the template's sensor-red-commits.sh does at v0.14.5. It runs no declared
check and no file of the repository.

## Acceptance criteria

- [ ] Given the pinned tree without `scripts/`, when `nuc sense rule-load` runs, then it exits 0 and
  prints the report its ADR decides; on a tree of v0.14.5, its report is the same as before.
- [ ] Given a repository whose merges carry a commit that fails the list alone, when
  `nuc sense red-commits` runs, then it names that commit as red alone, and a commit it could not
  run as not run.
- [ ] Given a commit of a release that ships a runner, when `red-commits` reaches it, then it runs
  the runner's list in-process and starts no bash; a check the runner runs that has no port is
  named as not run.
- [ ] Given bad arguments, no repository, or no main branch, when it runs, then it exits 2 and
  names the cause, as the bash does.
- [ ] Given a commit whose `nuc.toml` declares a check, when `red-commits` runs, then it runs no
  declared check and says so.
- [ ] Given the parity corpus, when the harness runs the two sensors on a tree with scripts, then
  they agree with the bash but where the ADR lists a difference with its cause.

## Read first

- Touches: `src/sense/`, `src/shell/sense.rs`, `src/catalogue.rs`, `src/gate.rs`,
  `tests/contract.rs`
- The ADR of ticket 01 on the sensors; API-sensors-ported-by-git; Q-7, Q-8, Q-12
- The bash: sensor-red-commits.sh of the template at v0.14.5
- The golden path: a sensor with a range, such as `tests-kept`
- The seam: the sensor's contract tests and its parity scenario

## Blocked by

- docs/plan/release-without-scripts/01-the-adrs-of-the-cut.md
- docs/plan/release-without-scripts/02-tracer-the-list-of-v0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the port
needs a worktree or a write outside the repository's git directory, the session hands off.
