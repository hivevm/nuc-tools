# OPS-nuc-tools-governs-the-template: nuc-tools plans, paces, and budgets the template, and the template keeps only what a derived project carries

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the plans, the backlog, and the design revisions of this repository that concern the template, the pull requests its sessions open against hivevm/nuc, and the `OPS-` ADRs that hold the template's own clauses

## Context

The template hivevm/nuc ships its rules to every derived project. Some of its `NUC-` clauses bind
only the template's own repository: how it paces and cuts its releases, how it budgets its rule
text, how it reads the findings of projects, and how it corrects its own ADRs. Each derived project
still carries them, and every session there reads them. For its wider proposal, nuc-tools#300 counts
about 1,400 of the 10,800 words of the `NUC-` *Decision* and *Enforcement* sections at d7d9d3f. The
narrowed move below is smaller.

The maintainer decided on 2026-12-30, in nuc-tools#300:

1. nuc-tools governs the template: its backlog, its plans, its release pace, its rule-text budget,
   and the reading of findings. hivevm/nuc keeps only what a derived project carries.
2. Projects report to hivevm/nuc and know nothing of nuc-tools. The issue form for findings stays
   there, with the steps of clauses 1 to 4 and 6 of NUC-template-learns-from-projects.
3. The goals of the template live in the specification of nuc-tools.
4. The cut rides template release v0.19.0, together with the take-up of nuc 0.16.8.

On 2026-12-31 the maintainer narrowed what moves. Of NUC-releases-are-semver-tags, only the cut of a
release moves; the tags, the release line, its move, and the take-up stay. Of
NUC-decisions-are-proposed-then-accepted, only the two sentences on the template's correction in
place move. Of NUC-template-work-is-paced, only the pace of releases moves, and the pace of
normalizations stays. This ADR ends the maintainer's instruction of 2026-12-20 that this repository
does no work in the template. The plan is `docs/plan/template-governance/`.

The specification says under its Non-Goals that the template's ADRs stay the source of every rule.
The `OPS-` homes state rules for the template's repository, so this ADR is accepted only once the
maintainer has restated that Non-Goal.

## Decision

We will govern the evolution of the template from this repository. Each clause that binds only the
template's own repository moves into an `OPS-` ADR of this repository.

1. **What moves.** These clauses of the template move into the `OPS-` ADR named beside each:

   | `NUC-` clause | Bold title | `OPS-` home |
   |---|---|---|
   | NUC-rule-text-is-budgeted, clauses 1 to 5 | Ratchet, Baseline, Raising, Intent in prose, Release sum | `OPS-template-rule-text-is-budgeted` |
   | NUC-template-work-is-paced §1 | Release | `OPS-template-releases-keep-a-pace` |
   | NUC-template-learns-from-projects §5 | Reading | OPS-template-findings-are-read |
   | NUC-releases-are-semver-tags §2 | Cut | `OPS-template-cuts-its-releases` |
   | NUC-releases-are-semver-tags §3 | Version | `OPS-template-cuts-its-releases` |
   | NUC-releases-are-semver-tags §7 | Re-cut | `OPS-template-cuts-its-releases` |
   | NUC-releases-are-semver-tags §8 | the bold title of clause 8 | `OPS-template-cuts-its-releases` |
   | NUC-decisions-are-proposed-then-accepted §4, its third bullet | Implementation | `OPS-template-corrects-in-place` |
   | NUC-decisions-are-proposed-then-accepted §6, its sentence on the template | Immutability | `OPS-template-corrects-in-place` |
   | NUC-template-bash-moves-into-nuc, clauses 1 to 4 | Port, Interface, Removal, No new script | `OPS-template-bash-moves-into-nuc` |

   Every other clause of these six ADRs stays in the template.
2. **When.** A moved clause binds through its `NUC-` text until the template release that removes
   it. From that release on, it binds through its `OPS-` home. Each home restates its clauses
   without changing a duty, and names each change of wording and each addition in its Context.
   OPS-template-findings-are-read binds from its acceptance on, beside the `NUC-` clause, since it
   widens that clause and removes no duty.
3. **The template's repository.** hivevm/nuc keeps only what a derived project carries. Its changes
   arrive as pull requests that a plan of this repository names. A session of this repository opens
   each only on the maintainer's instruction (NUC-main-only-via-pr §2), and a maintainer of
   hivevm/nuc merges it.
4. **The projects.** A derived project reports its findings to hivevm/nuc, in the form of
   NUC-template-learns-from-projects §2. No file the template ships names this repository as the
   place a project reports to.
5. **The plans.** The template's backlog, its plans, and the design revision of its releases live in
   this repository. A backlog entry about the template lies under `docs/backlog/` here.
6. **The goals.** The goals of the template stand in `docs/SPECIFICATION.md` of this repository.

**Out of scope:**

- the text of each `OPS-` home, which its own ADR decides;
- how `nuc` cites a moved clause, which an ADR on the citations decides;
- the normalization that folds the remaining `NUC-` ADRs, which a later plan takes up.

## Latitude

None.

## Alternatives considered

- **The template governs itself, as before.** Every derived project then keeps reading the
  template's own procedures. The maintainer chose the move in nuc-tools#300.
- **One `OPS-` ADR for every moved clause.** It would hold several decisions in one record. The
  maintainer chose one `OPS-` ADR per moved decision on 2026-12-31.
- **Move whole ADRs only, as nuc-tools#300 listed.** Projects would lose the tags, the release line,
  the take-up, and the pace of their own normalizations, which their checks and skills rely on. The
  maintainer kept those clauses in the template on 2026-12-31.
- **A second repository for the governance.** nuc-tools already takes up each template release into
  `nuc` before a project takes it up. A third repository would add a hand-over without a gain.

## Sources / Prior art

- nuc-tools#300, the maintainer's decisions of 2026-12-30.
- The template's six ADRs at d7d9d3f, read for their bold titles.
- The backlog entry `normalization-folds-nuc-adrs` of the template, which finds that
  NUC-template-learns-from-projects is a procedure of the template's repository.

## Consequences

- Positive: a session of a derived project reads less `NUC-` rule text once the cut lands, a little
  under the 13 % nuc-tools#300 counts for its wider proposal.
- Positive: the template's procedures change in one repository, under one plan and one budget.
- Negative / trade-offs: a change of the template now takes a plan here and a pull request there.
- Negative / trade-offs: the template's maintainer reads two repositories to see every rule that
  binds the template.
- Follow-ups: the rules of `nuc` that cite a moved clause cite its home on a tree that no longer
  holds it; the budget of a derived project; the take-up of the template release that holds the cut.

## Enforcement

**Not mechanically decidable:** no check reads where a plan lives or who opens a pull request in
another repository. No check reads the template's tree for a name of this repository either. The
review of each plan of this repository holds it, and the citations of the moved clauses are held by
the ADR on the citations.
