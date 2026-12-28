# Ticket: Superseded identifiers of the own record inside code spans

## What to build

[NUC-adrs-are-named-by-category §6](../../adr/NUC-adrs-are-named-by-category.md) decides that an
identifier in a Markdown code span is an example or a plan, not a citation, and `docs/adr-refs`
skips code spans by it. So an identifier of this repository's record that is superseded or gone
escapes the rule there:

- The review of ticket 07 of nuc-0-16-0 found two old identifiers of the command line in code spans
  of the plan, which the rule had passed (39af9194).
- The accepted TEST-copies-keep-foreign-identifiers still names the template's deleted bash ADR in a
  code span, as an example (hand-off of #258, b4d02ad4, *Review*).

Each was found by a reader, not a check. The rule stays as the `NUC-` ADR decides it; reading a
code span as a citation is a change of the template, drafted as a finding about it. On this
project's side, decide between:

- a sensor that lists each code span holding an identifier of the own record's form
  (`<CAT>-<slug>` with a category of `docs/adr/README.md`) that names a superseded ADR or no file,
  for the reader to judge, which fails nothing; or
- leaving it as it is, the review finding such a span.

## Acceptance criteria

- [ ] Given the human's choice, when the work lands, then it names the sensor or says why none.
- [ ] Given a plan line with a superseded identifier of this record in a code span, when the
      sensor runs, then it lists the line, and the gate stays green.

## Read first

- Touches: `src/sense.rs`, `src/adr.rs`, `nuc.toml`
- ADRs: NUC-adrs-are-named-by-category §6, TEST-copies-keep-foreign-identifiers.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human chooses between the sensor and leaving it as it is.
