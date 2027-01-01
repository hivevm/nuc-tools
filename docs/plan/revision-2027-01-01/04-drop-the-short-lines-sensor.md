# Ticket: Drop the short-lines sensor

## What to build

The design revision of 2026-12-29 added `scripts/sensor-short-lines.sh`, its self-test, and their
tables in `nuc.toml` (OPS-short-lines-sensor-in-toml, ticket 03 of revision-2026-12-29). It is a
rule added since the last design revision, so it names the mistake it prevents or goes
(NUC-design-is-revised §7).

Since then it prevented nothing that could be found:

- On the branch of nuc 0.16.14 (#324) it named 500 added lines. Its hand-off called them prose
  wraps "for the session to judge", and no commit rewrapped one.
- On the take-up of v0.20.0 (#329) it named 11 lines, all in skills copied from the tag, which
  the project must not rewrap.
- The uneven lines that a rename left in nuc 0.16.12 were found by the review, not through the
  sensor (a0db2194).

Drop the sensor, its self-test, its fixture, and its two tables, by an ADR that supersedes
OPS-short-lines-sensor-in-toml. A check an ADR cites stays (NUC-design-is-revised §7,
NUC-decisions-cite-tests §2). This one qualifies all the same: the only ADR that cites it is its
own, which the drop supersedes, and no criterion cites it. The human may instead narrow it, for
example to a line of one or two words left in the middle of a paragraph, the case the review of
0.16.12 met. The ADR records that choice.

## Acceptance criteria

- [ ] Given the change, when `nuc gate` runs from the repository root, then no check names short
      lines, and it passes.
- [ ] Given the change, when it lands, then an accepted ADR decides the drop or the narrowing, and
      `docs/ARCHITECTURE.md` no longer names a script that is gone.

## Read first

- Touches: `scripts/sensor-short-lines.sh`, `scripts/test-sensor-short-lines.sh`,
  `scripts/fixtures/sensor-short-lines.txt`, `nuc.toml`, `docs/ARCHITECTURE.md`
- ADRs: OPS-short-lines-sensor-in-toml, NUC-design-is-revised, NUC-checks-run-by-nuc.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human decides what to drop (NUC-design-is-revised §7), and the ADR is theirs
to accept.
