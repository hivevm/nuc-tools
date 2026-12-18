# Ticket: A variant moves the release line while a NUC- ADR is proposed

## What to build

The rule `docs/template-release` fails a change that moves the version of the README's `Template
release` line against its merge base with `main` while a `NUC-` ADR is proposed. No case compares
that finding with the bash:

- the cases of the template's fixture table on it name v0.1.0, v0.2.0, or v0.8.1, so `nuc` refuses
  their trees, and `tests/tables.cases` lists them as decided;
- no variant of `tests/parity/variants.tsv` moves the line;
- only the unit tests of `src/rules/docs_template_release.rs` hold it, such as
  `a_moved_line_fails_at_each_proposed_nuc_adr`, written from nuc's own reading.

The session adds a case to the parity harness that moves the line on a tree of v0.12.0 while a
`NUC-` ADR is proposed. The harness compares it as it compares a variant.

A second case moves the line while every `NUC-` ADR is accepted, so that the bash and `nuc` both
pass. A variant cannot hold it: the header of `tests/parity/variants.tsv` says that a variant on
which the bash reports no finding of its rule fails the harness. The session holds the second case
in a form that can, such as a gate scenario, or a variant whose edit brings another finding of the
rule. Where none fits, it asks the human before it builds a new form.

A variant edits, deletes, or writes one path. Moving the line and proposing an ADR are two. The
session first looks for a tree of the corpus on which one path is enough. Where none is, it names
the change the harness needs and asks the human before building it.

Evidence: the first whole-branch review of #146, finding 18.

## Acceptance criteria

- [ ] Given a tree of v0.12.0 whose change moves the release line while a `NUC-` ADR is proposed,
  when the parity harness runs, then the bash and `nuc` report the same findings and exit.
- [ ] Given the same move while every `NUC-` ADR is accepted, held in a form the harness can
  hold, when the harness runs, then it finds that the bash and `nuc` agree that the move passes.
- [ ] Given a `nuc` whose `moved` reports nothing, when the harness runs the first case, then it
  reports a difference, and the hand-off names that mutant.

## Read first

- Touches: `tests/parity/variants.tsv`, `scripts/check-parity.sh` only where the human agrees,
  `scripts/test-check-parity.sh` for a new form of variant, `tests/parity/normalize.tsv`
- API-releases-decided-new-hooks-off, TEST-parity-corpus-from-v0-11, TEST-template-tables-alone,
  NUC-releases-are-semver-tags
- `docs/ARCHITECTURE.md`, *Parity harness*: how a variant is written and compared as a pull
  request into `main`

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: the session changes
the form of a variant, or builds a new form for the passing case, only after the human agrees to
it.
