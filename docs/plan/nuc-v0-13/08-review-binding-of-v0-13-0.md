# Ticket: The review-binding sensor reports as v0.13.0: a fold keeps the review

## What to build

`nuc sense review-binding --hand-off <file>` reports on a tree of v0.13.0 as the bash sensor of
that release does, byte for byte:

- A fold that keeps the base and the reviewed tree keeps the review. The hand-off names it on an
  item `- Folded from: <head>, tree <tree>, base <base>`.
- `Reviewed at:` binds only as an item of a list.
- A field counts only on a line of its own.
- The report lists each heading and field of the pull request template that the hand-off lacks.
- One cutter of HTML comments serves the template and the hand-off. It leaves a `<!--` in inline
  code alone.

The row `sense/review-binding` of `tests/parity/releases.tsv` names v0.13.0, ahead of the corpus
until ticket 11. The sensor scenarios gain rows for a fold, a `Reviewed at:` outside a list, and a
commented field. Ticket 09 then ports the redesign of v0.13.1.

## Acceptance criteria

- [ ] Given a branch folded after its review, whose hand-off names the fold on a `Folded from:`
  item with the reviewed tree and base, when the sensor runs on v0.13.0, then the review binds at
  the new head, as the bash reports.
- [ ] Given a `Reviewed at:` line that is no list item, when the sensor runs on v0.13.0, then it
  binds nothing; on v0.12.3 as before.
- [ ] Given a hand-off that lacks a heading of the pull request template, when the sensor runs on
  v0.13.0, then the report lists it.
- [ ] Given a field inside an HTML comment, and a `<!--` in inline code, when the sensor runs, then
  the first counts as absent and the second cuts nothing, as the bash's cutter decides.
- [ ] Given each new question the core asks, when its unit tests run against the fake `Repo`, then
  they hold the order of the questions.

## Read first

- Touches: `src/sense/review_binding.rs`, `src/sense/review_binding/tests.rs`,
  `src/shell/sense.rs`, `tests/parity/releases.tsv`, `tests/parity/sensors.tsv`,
  `tests/parity/sensor-exits.tsv`, `tests/contract.rs`
- `docs/adr/API-sensors-ported-while-git-only.md`: *Decision*, *Core*;
  `docs/adr/API-reads-outside-without-repo-links.md`: the hand-off file
- The template's `scripts/sensor-review-binding.sh` and its self-test at v0.12.3 and v0.13.0
- The golden path: the trait `review_binding::Repo` and its fake
- The seam: the sensor's unit tests and the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the sensor parses a
hand-off and the pull request template. The stop: after two attempts at a case whose report
differs from the bash's, the session writes the case here and hands off.
