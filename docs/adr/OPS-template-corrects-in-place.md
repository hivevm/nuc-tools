# OPS-template-corrects-in-place: The template corrects its own `NUC-` ADRs in place, with the text that cites them and their budget lines, and a release ships the correction

- **Status:** 🟢 accepted
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** each commit of hivevm/nuc that corrects one of its NUC- ADRs, and the template release that ships it

## Context

NUC-decisions-are-proposed-then-accepted decides how an ADR is written, implemented, and kept.
Two of its sentences bind only the template's own repository:

- the third bullet of clause 4, *Implementation*: the template's correction of its own `NUC-` ADRs
  may carry the corrected ADRs with the text that cites them and their lines of `docs/budget.txt`;
- the sentence of clause 6, *Immutability*, that the template corrects its own `NUC-` ADRs in place,
  and a release ships the correction.

OPS-nuc-tools-governs-the-template moves these two sentences here. Each binds through its `NUC-`
text until the template release that removes it. From that release on, it binds through this ADR.
The rest of clauses 4 and 6 stays in the template, so both clauses keep their numbers and titles.

The text is the same at template release v0.18.0 and at d7d9d3f of hivevm/nuc. Both sentences
below keep their words. Each clause adds a title of its own and a last sentence that names what it
restates.

The plan is `docs/plan/template-governance/`.

## Decision

We will let the template's repository correct its own `NUC-` ADRs in place and ship each
correction in a release.

1. **With what cites them.** The template repository's correction of its own `NUC-` ADRs may carry
   the corrected ADRs together with the text that cites them and their lines of `docs/budget.txt`.
   This restates the third bullet of NUC-decisions-are-proposed-then-accepted §4.
2. **In place.** The template repository corrects its own `NUC-` ADRs in place, and a release
   ships the correction. This restates the sentence of NUC-decisions-are-proposed-then-accepted §6
   on the template.

**Out of scope:**

- the rest of clauses 4 and 6 of NUC-decisions-are-proposed-then-accepted, which stays in the
  template;
- whether a correction is a major, a minor, or a patch, which OPS-template-cuts-its-releases
  decides.

## Latitude

None.

## Alternatives considered

- **Move clauses 4 and 6 whole, as nuc-tools#300 proposed.** Both hold duties of every project. The
  sensor `review-binding` holds clause 4, and clause 6 lets a take-up move a citation. The
  maintainer moved only the two sentences.
- **Keep the sentences in the template.** Every derived project would keep reading a permission it
  can never use, since it never edits a `NUC-` file (NUC-base-is-fixed §1).

## Sources / Prior art

- NUC-decisions-are-proposed-then-accepted at template release v0.18.0 and at d7d9d3f of
  hivevm/nuc.
- nuc-tools#300, the table of what is self-management.

## Consequences

- Positive: the template's correction in place is stated where the template is governed.
- Negative / trade-offs: clauses 4 and 6 of the template read as before, but without the two
  sentences a reader of the template finds the correction here.
- Follow-ups: the entry of this ADR in the `decides` of `review-binding`.

## Enforcement

`nuc sense review-binding` passes over the template's correction of accepted ADRs with their lines
of `docs/budget.txt` (clause 1). It fails nothing. The ticket on the other citers of
`docs/plan/template-governance/` adds this ADR to its `decides`.

**Not mechanically decidable:** clause 2. The review of the template's release holds whether it
ships each correction.
