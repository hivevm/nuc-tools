# Ticket: A template release names the figures its criteria ask for

## What to build

Three criteria that template-governance added ask each template release for something:

- Q-13: "each release names its figure", the words `nuc sense rule-load` counts;
- Q-14: "each release names both", the median review rounds and fresh tokens per hand-off across
  the derived projects, as `nuc sense work-measures` reads them;
- G-17: each open issue of the template-finding form in hivevm/nuc carries a plan or the reason
  for declining it at each release.

*Cutting a template release* in `CONTRIBUTING.md` asks for none of them. Its step 4 says the notes
"may quote" `nuc sense rule-load`. Step 3 runs only `nuc sense release-notes`. The notes of
v0.19.0 and v0.20.0 name the words of `rule-load`, but neither names a median of Q-14. No test
decides G-17, Q-13, or Q-14, and `nuc check` lists them as criteria without a test on every run.

Make the procedure ask for each:

- step 4 states the figure of `rule-load` at the last tag and on the release branch with *must*;
- a step gathers the medians of Q-14 from the derived projects the maintainer names, and the
  notes name both;
- a step before the cut lists each open issue of the form in hivevm/nuc and its plan or reason.

The human may instead have `nuc sense release-notes` print a figure. That changes a ported sensor,
and API-release-notes-sum-the-budget or a successor decides it.

## Acceptance criteria

- [ ] Given the procedure, when a session follows it for the next template release, then the
      notes name the figure of Q-13, the two medians of Q-14, and, for each open issue of the
      form, its plan or reason.
- [ ] Given the change, when `nuc gate` runs, then it passes, and `CONTRIBUTING.md` cites the
      `OPS-` clause each step follows.

## Read first

- Touches: `CONTRIBUTING.md` (*Cutting a template release*)
- `docs/SPECIFICATION.md`: G-17, Q-13, Q-14.
- ADRs: OPS-template-cuts-its-releases, OPS-template-rule-text-is-budgeted §5,
  OPS-template-findings-get-answered, API-release-notes-sum-the-budget.
- The notes of hivevm/nuc v0.19.0 and v0.20.0, their sections on the release sum.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human names the derived projects whose measures Q-14 reads, and chooses
between the procedure and the sensor.
