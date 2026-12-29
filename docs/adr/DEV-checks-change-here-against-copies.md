# DEV-checks-change-here-against-copies: An ADR of this repository decides each change of a check, measured against the copied tables of the last bash

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** every change of a rule, a sensor, a hook, or an entry of a list `nuc` carries that decides a template release which ships no bash, the copied cases such a change moves and their lines in `tests/tables.cases`, and how a change of this repository's checks reaches the template's `NUC-` texts

## Context

Up to template release v0.15.0, the template's bash was the reference of every check `nuc` ports.
The bash of a release decided, and `nuc` followed it byte for byte (G-1, G-9, Q-2). A change of a
check started in the template, as a change of a script and of its `NUC-` clause, and `nuc` took it
up.

No template release from v0.16.0 on ships `scripts/` (issue #203), and `nuc` refuses a tree of an
earlier one (API-floor-at-v0-16-0). So no bash exists to follow.
API-gate-runs-lists-per-release holds the list of each release to the last runner. It says
nothing about a later change of a check. Two places could decide one:

- this repository, where the only code of the check lives;
- the template, by a `NUC-` clause that `nuc` follows.

The maintainer decided on 2026-12-23 that this repository decides. The specification moved with it
on the same day. Its non-goal *No rules in the tool* and Q-2 name an ADR of this repository as the
place where a check changes. G-1 and G-9 hold each release as Q-2 says.

The copies of the fixture tables of the last runner of v0.15.0 are the record of the bash
(TEST-copied-tables-record-the-bash). So the reference is the copies, and a change names the copied
cases it moves. `tests/tables.rs` holds each decided case to an ADR of this repository in force.

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6).

## Decision

We will decide each change of a check that a template release without bash carries in an ADR of
this repository.

1. **The last bash is the reference.** A check that decides a release without bash must decide as
   the last release with bash does. Such a check is a rule, a sensor, a hook, or an entry of a
   list. The copies of that release's fixture tables hold it there, as
   TEST-copied-tables-record-the-bash decides.
2. **A change needs an ADR.** A change may make a check decide otherwise than the last bash, at a
   release without bash. Such a change must stand in an ADR of this repository before it is
   implemented.
   - The ADR names the rule IDs or sensor names it changes, and the first release it decides.
   - It names each case of the copies that it moves away from the bash, with the cause, or that
     none moves. Each such case is listed in `tests/tables.cases` as decided by that ADR.
   - A fix that makes a check decide as the last bash does needs no ADR.
3. **The template names the duty.** A `NUC-` clause of the template states the duty and names the
   key of the rule that holds it. It does not state how the rule decides. Where a `NUC-` clause and
   an ADR of this repository disagree on what a rule decides, the ADR of this repository wins for
   `nuc`. The maintainer must raise the disagreement in the template.
4. **The release names the change.** The release notes of `nuc` that carry such a change must name
   the ADR and the rule IDs.

**Out of scope:**

- the template's own text, which the template's maintainer writes;
- the releases with bash, which their bash decided; they lie below the floor, and `nuc` refuses
  them (API-floor-at-v0-16-0);
- how a change is tested, which TEST-copied-tables-record-the-bash decides.

## Latitude

None.

## Alternatives considered

- **Hold each check to the last bash by the parity harness** — what
  an earlier ADR decided. A change named each row of the harness
  it moved. But from `nuc` 0.16.0 the harness has no bash left to run, and the copies record it
  already.
- **The template's `NUC-` clauses decide, and `nuc` follows them** — the template stays the one
  source of rules, as before. But a clause written in prose decides no edge case, and the bash that
  did is gone. Every change would cross two repositories, with no code in the one that decides.
- **No owner: the list of the last bash release is frozen** — simple, but no check could ever
  change again without a template release that ships bash.
- **A shared specification of each rule, outside both repositories** — one text for both, but a
  third place to keep, and no project of this size keeps one.

## Sources / Prior art

- Issue #203 and its question "Who decides a rule's text after the cut".
- The maintainer's answers of 2026-12-23, recorded in the plan release-without-scripts.
- ShellCheck and Clippy: the tool's repository decides each check, and the user's configuration
  turns it on or off. The project that uses them states the duty, not the mechanics.

## Consequences

- Positive: one place decides each check, the place that holds its code and its tests (Q-2).
- Positive: the template lost its bash without losing a reference: the copies of the last bash
  release stay the reference until an ADR here moves away from them.
- Negative: the template's `NUC-` texts can drift from what `nuc` decides. Clause 3 resolves a
  disagreement for `nuc`, and the maintainer must close it in the template.
- Negative: a change of a check costs an ADR here, where it cost a change of a script there.
- Follow-ups: how the template's `NUC-` texts cite a rule of `nuc` by its key, decided in the
  template.

## Enforcement

`tests/tables.rs` must cite this ADR with `Verifies: DEV-checks-change-here-against-copies`. It must
read each line of `tests/tables.cases` that lists a case as decided. Each such line must name an ADR
of this repository that is in force.

**Not mechanically decidable:** whether a change makes a check decide otherwise than the last bash.
The reviewer of the change decides it against the copies, and the maintainer who merges it
confirms.
