# OPS-template-rule-text-is-budgeted: The template's rule text changes size only with its recorded baseline, a small rise needs no stop of its own, a release names its rises, and a clause a check decides states only its intent

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the rule text of hivevm/nuc, which is its AGENTS.md, its skills, and the Decision and Enforcement of its NUC- ADRs, its budget list, every clause a check decides there, and the notes of each template release

## Context

NUC-rule-text-is-budgeted holds the size of the template's rule text with a ratchet. At template
release v0.18.0 it has four clauses: 1 *Ratchet*, 2 *Baseline*, 3 *Raising*, and 4 *Intent in
prose*. The template's main at d7d9d3f rewrote clause 3 with a tolerance of 20 words. It added
clause 5, *Release sum*. The growth it holds happens in the template's own repository.

OPS-nuc-tools-governs-the-template moves all five clauses here. Clause 5 and the rewritten clause 3
stand only at d7d9d3f, so this ADR takes the text of d7d9d3f. That commit is the text the cut
removes. Each clause binds through its `NUC-` text until the template release that removes it. From
that release on, it binds through this ADR.

The wording changes against d7d9d3f:

- clause 1 says "the tests of this repository" where the template says "the tests of `nuc-tools`";
- the title adds that a release names its rises;
- clause 2 adds that the template's tree keeps the list. Ticket 06 of the plan,
  `docs/plan/template-governance/06-budget-on-a-derived-tree.md`, decides the derived tree;
- the lead names the release sum, which the template's lead left out;
- the first bullet of the Out of scope is an addition, the derived tree;
- the Enforcement reviews that the template's tree keeps the list, where the template's reviews that
  a project keeps the file of its release.

Paths are those of the tree of hivevm/nuc.

The plan is `docs/plan/template-governance/`.

## Decision

We will hold the template's rule text with a ratchet, sum its rises per release, and leave a
checked rule's cases to its tests. This restates clauses 1 to 5 of
NUC-rule-text-is-budgeted as of d7d9d3f.

1. **Ratchet.** The words of `AGENTS.md`, of each skill, and of each `NUC-` ADR's Decision and
   Enforcement must keep the counts that `docs/budget.txt` records. The rules `budget/list` and
   `budget/size` of `nuc` hold this. The tests of this repository hold their cases, a derived
   project's among them.
2. **Baseline.** `docs/budget.txt` belongs to the template, and a take-up replaces it. The
   template's tree keeps it.
3. **Raising.** The rises of a change sum over its pull request into `main`. Each line counts by
   how far it rose over the merge base, and a line that fell does not reduce the sum.
   - Where the sum is at most 20 words and the line of `AGENTS.md` did not rise, the merge of the
     pull request accepts the rises.
   - Otherwise the agent must ask the human to accept them before the hand-off.

   The hand-off must name each raised line and the sum, and, above the tolerance, that the human
   accepted them.

   A change that lowers a count lowers its line in the same change.
4. **Intent in prose.** Where a check decides a clause of a `NUC-` ADR or a rule of `AGENTS.md`,
   the clause states the intent and names the rule and its key. The tests of the rule hold the
   cases, and no prose restates them. New and corrected clauses follow this at once. Other clauses
   follow it when a normalization restates them.
5. **Release sum.** The notes of each template release must name each line of `docs/budget.txt`
   that rose or entered since the previous release, with its rise.

**Out of scope:**

- whether the tree of a derived project carries a budget list, and what the budget rules count
  there. An ADR of this repository on the budget of a derived tree decides both;
- the size of a derived project's own ADRs, skills, and conventions;
- the length of a sentence, which the plain-rules sensor bounds;
- the Context, Alternatives, and Consequences of an ADR, which a session reads only when it
  questions the decision.

## Latitude

None.

## Alternatives considered

- **Keep the clauses in the template.** Every derived project would keep reading a ratchet on text
  it may not edit. The maintainer moved them in nuc-tools#300.
- **Take the text of v0.18.0.** It lacks the release sum and the tolerance that the template's main
  already holds. The cut removes the text of d7d9d3f, so that text is the one that moves.
- **Fixed caps, a sensor that only reports, or counting tokens.** NUC-rule-text-is-budgeted weighs
  these and the other alternatives. Moving the clauses changes none of those reasons.

## Sources / Prior art

- NUC-rule-text-is-budgeted at template release v0.18.0 and at d7d9d3f of hivevm/nuc.
- nuc-tools#300, the table of what is self-management.

## Consequences

- Positive: the ratchet binds the template's repository, which alone grows the counted text.
- Negative / trade-offs: the template's maintainer reads the budget's rules in this repository.
- Follow-ups: the release sum printed by a sensor of `nuc`; the budget of a derived tree; the
  citation of this ADR by the budget rules once the template no longer holds the clauses.

## Enforcement

The rules `budget/list` and `budget/size` of `nuc` decide clause 1. They run in the hooks and in
CI (NUC-checks-run-by-nuc §3). The ticket on the budget rules of `docs/plan/template-governance/`
adds this ADR to their `decides`.

**Not mechanically decidable:** the review holds the other clauses:

- clause 2, that the template's tree keeps the list;
- clause 3, that a hand-off names each raised line, the sum, and the human's acceptance above the
  tolerance;
- clause 4, since no script tells an intent from a restated case;
- clause 5 on the release notes.
