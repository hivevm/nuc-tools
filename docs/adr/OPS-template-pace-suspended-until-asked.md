# OPS-template-pace-suspended-until-asked: The template's pace of two weeks per minor is suspended until the maintainer resumes it, and its record normalizes only after `nuc` has taken up its latest minor

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the tags of the template repository hivevm/nuc, the patches cut between its minors, the hand-off and the notes of each template release, and each normalization of its record
- **Supersedes:** [OPS-template-releases-keep-a-pace](OPS-template-releases-keep-a-pace.md)
- **Extends:** NUC-template-work-is-paced §3

## Context

The maintainer suspended the pace of template releases on 2026-12-31, on nuc-tools#300: the bound of
at most one minor or major in 14 days holds no longer for now. At each template release the human is
asked whether it resumes. OPS-template-releases-keep-a-pace states that bound, and its text cannot
change. So this ADR restates it in full and adds the suspension as clause 3.

NUC-template-work-is-paced §1 binds only the maintainer's own cuts, and its text stays unchanged.
Until the cut of v0.19.0, the maintainer suspends it as an exception and names it in each hand-off
and in the notes, as v0.18.0 named its one-off exception. From that cut on, clause 3 binds through
this home. Clause 3 is the maintainer's exception, which OPS-nuc-tools-governs-the-template §2
leaves to the maintainer; it does not change the duty that clause 1 restates. nuc-tools#300 asks for
no change in hivevm/nuc: the cut of v0.19.0 removes that text anyway.

The rest restates OPS-template-releases-keep-a-pace without a change.

NUC-template-work-is-paced paces the template's releases, the take-ups, the normalizations, and the
revisions. Its clause 1, *Release*, binds only the template's own repository: it sets how often the
maintainer cuts a minor or a major, and when a patch comes. Its clauses 2 to 4 bind derived projects
too.

OPS-nuc-tools-governs-the-template moves clause 1 here. It binds through its `NUC-` text until the
template release that removes it. From that release on, it binds through this ADR. The text is the
same at template release v0.18.0 and at d7d9d3f of hivevm/nuc. Clause 1 below keeps its words, and
adds a last sentence that names what it restates.

Clause 3 of that ADR, *Normalization*, stays in the template. Both its sentences bind derived
projects, and the `normalize` skill names it as its precondition. The maintainer decided on
2026-12-31 that this ADR adds only the pace of the template's own normalization.

Clause 3 lets a repository normalize once per minor. A derived project waits for the take-up of that
minor. The template takes up no release, but `nuc` takes up each of its releases, and a
normalization of the `NUC-` ADRs re-cuts them. So clause 2 below is an addition. It ties the
template's normalization to the take-up of the template's latest minor into `nuc`, and restates
nothing of clause 3. Paths are those of the tree of hivevm/nuc. It binds from the same release as
clause 1. Until that cut, clause 3 of NUC-template-work-is-paced holds the template's normalization
alone. The normalization that folds the `NUC-` ADRs comes only after the cut, so nothing waits for
the addition before it. The plan is `docs/plan/template-governance/`.

## Decision

We will suspend the template's two-week pace per minor until the maintainer resumes it, and keep its
normalization behind `nuc`'s take-up.

1. **Release.** The maintainer cuts a minor or a major at most once in 14 days after the last one.
   Between them, changes collect on `main`. A patch comes only when it fixes a check or a hook that
   refuses correct work, or a security defect. This restates NUC-template-work-is-paced §1.
2. **The template's normalization.** The template's repository normalizes its record only after a
   release of `nuc` has taken up the template's latest minor. This extends
   NUC-template-work-is-paced §3 for the template's side.
3. **Suspension.** The bound of clause 1, at most one minor or major in 14 days, is suspended from
   2026-12-31. The rest of clause 1 still binds.
   - Before each cut of a template release, the session asks the maintainer whether the pace
     resumes.
   - The hand-off of the release records the answer, and its notes name the suspension while it
     lasts.
   - Once the maintainer resumes the pace, the hand-off of that release records it. Clause 1 then
     binds whole from the next release, and a successor drops this clause.

**Out of scope:**

- how often a repository normalizes, and when a derived project does, which clause 3 of
  NUC-template-work-is-paced keeps in the template;
- the take-up of a patch and the number of changes before a revision, which its clauses 2 and 4 keep
  in the template;
- how a release is cut, which OPS-template-cuts-its-releases decides.

## Latitude

None.

## Alternatives considered

- **Name the suspension only in the hand-off and the notes, as v0.18.0 did.** The question would
  hang on the memory of each session. The maintainer chose a successor on 2026-12-31.
- **Drop clause 1.** A pace the maintainer may resume would have no text to resume.
- **Correct NUC-template-work-is-paced §1 in place in hivevm/nuc.** It would cost a commit of ADRs,
  budget, and an acceptance for text the cut of v0.19.0 removes.
- **Move clause 3 with clause 1, as nuc-tools#300 proposed.** Both its sentences bind derived
  projects, and the `normalize` skill names it. The maintainer kept it in the template.
- **No pace of the template's own normalization.** A normalization of the `NUC-` ADRs could then
  land before `nuc` carries the minor it follows. Its map would move citations that no released
  `nuc` knows.
- **A pace of its own for the template's normalization, such as once a month.** It would restate
  what clause 3 already bounds per minor.

## Sources / Prior art

- NUC-template-work-is-paced at template release v0.18.0 and at d7d9d3f of hivevm/nuc.
- nuc-tools#300, the table of what is self-management, and the maintainer's comment of 2026-12-31 on
  the suspended pace.

## Consequences

- Positive: a derived project keeps the pace of its take-ups and normalizations in its base.
- Positive: `nuc` carries each minor before the template restates the record that minor holds.
- Negative / trade-offs: a normalization of the template waits for a release of `nuc`.
- Negative / trade-offs: while the pace is suspended, a derived project can meet two minors within
  14 days, and Q-15 is suspended with it.
- Follow-ups: the table of OPS-nuc-tools-governs-the-template §1 names
  OPS-template-releases-keep-a-pace as the home of the pace; the home moves here through the
  supersession. The step before each cut that asks whether the pace resumes goes into the release
  procedure that moves with *Cutting a release*, in ticket 09 of `docs/plan/template-governance/`. A
  check of `nuc` might read the dates of the template's tags. The cut of ticket 09 of
  `docs/plan/template-governance/` decides whether NUC-template-work-is-paced renumbers its
  remaining clauses. If it does, the map of v0.19.0 moves the references here.

## Enforcement

**Not mechanically decidable:** the three clauses bind acts of the maintainer and of the session.
They are a cut, an instruction to normalize, and the question before a cut. No check of `nuc` sees
their reason. Nor does one see which minor a release of `nuc` carries at the time of the
instruction.
