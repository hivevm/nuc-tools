# Ticket: The parity harness forgets the forms of releases before v0.11.0

## What to build

The parity corpus starts at template release v0.11.0 (TEST-parity-corpus-from-v0-11), but the
harness still reads forms that only earlier releases print. No tree of the corpus prints them, so
the code behind them is dead, and a reader takes it for behaviour still to keep:

- `compare` of `scripts/check-parity.sh` cuts nuc's file to an ADR's key for the numbered names
  `docs/adr/NNNN-*` and the drafts `docs/adr/draft-*`. The header of `tests/parity/normalize.tsv`
  no longer describes them. `scripts/test-check-parity.sh` still runs cases on `ADR-0001` and
  `ADR-draft-a-b`, a draft slug with capitals among them.
- The hook scenario `push-drafts` of `tests/parity/hook-scenarios.sh` names no case. It was there
  for the draft notice of `pre-push` before v0.9.0, whose row of `tests/parity/hooks.tsv` is gone.
  On v0.11.0 or later both sides print nothing.
- Comments of `tests/parity/normalize.tsv` and `scripts/check-parity.sh` describe the forms by
  releases before the floor, such as "every release from v0.5.0 on" and "the numbered ADR 4 of the
  template before v0.9.0". The doc comment of `cat_id` in `src/testing.rs` does the same: it calls
  the identifier `<CAT>-<slug>` that "of a record from template release v0.9.0 on".

The session removes each form no tree of the corpus prints, with its self-test cases, and words the
comments by the releases the corpus pins. It keeps the cut by category, `docs/adr/<CAT>-<slug>`.
It keeps `push-drafts` only with a comment that says it guards that no draft notice comes back, or
drops it; the hand-off says which and why.

Evidence: the second whole-branch review of #146, should-fix 1 and lesser findings 4 and 5. The
branch named them under *Doubts* and left them for the design revision. The review of the design
revision that filed this ticket, in its pull request, found the comment of `cat_id` among the
modules #146 touched.

## Acceptance criteria

- [ ] Given the cases of `scripts/test-check-parity.sh` that read an ADR's finding, when the
  self-test runs, then each names an ADR by category, the cases of a draft are gone, and those of
  both scripts' outputs read as one and of a finding at another ADR still pass.
- [ ] Given a finding of nuc at `docs/adr/0001-a.md` beside the bash's finding of `ADR-0001`, when
  the harness compares them, then it reports a difference.
- [ ] Given the corpus trees, when the session searches the bash output of each for a form it
  removes, then none prints it, and the hand-off names the search.
- [ ] Given the change, when `scripts/check-parity.sh` runs in full, then every tree and variant
  compares as before, with the same count of variants and scenarios, `push-drafts` aside.

## Read first

- Touches: `scripts/check-parity.sh` (`compare`, the header), `scripts/test-check-parity.sh`,
  `tests/parity/normalize.tsv`, `tests/parity/hook-scenarios.sh`, `src/testing.rs` (`cat_id`),
  `docs/ARCHITECTURE.md` (*Parity harness*) where it names a removed form
- TEST-parity-corpus-from-v0-11, TEST-hook-scenarios-on-bash-hooks,
  TEST-copies-keep-old-identifiers, NUC-checks-are-bash

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where a corpus tree
prints a form this ticket would remove, the session keeps it, names the tree, and asks the human.
