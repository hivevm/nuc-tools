# Ticket: Drop the convention that a skill points at the runner's sensor line

## What to build

`docs/CONVENTIONS.md` holds "A skill points at the runner's sensor line", taken up with v0.13.3. It
prevented nothing since the revision of 2026-12-22: no commit of `release-without-scripts` and no
review finding named it. From v0.15.0 the template ships no runner, so once this repository takes
up v0.15.0 there is no sensor line of `scripts/check-all.sh --verbose` to point at. The skills
then read a sensor from `nuc gate --verbose` or `nuc sense`.

Drop the entry with the take-up of v0.15.0, or restate it for the gate if a skill still needs it
then. No ADR or criterion cites it.

## Acceptance criteria

- [ ] Given the take-up of v0.15.0, when the convention is dropped or restated, then no skill or
      document names `scripts/check-all.sh --verbose` as the place to read a sensor.

## Read first

- Touches: `docs/CONVENTIONS.md`, `.agents/skills/*/SKILL.md`
- Convention: A rule changes everywhere it is stated.

## Blocked by

- None (can start with the take-up of v0.15.0)

## Mode

with the human: they decide whether to drop the entry (NUC-design-is-revised §7).
