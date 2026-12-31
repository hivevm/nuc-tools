# OPS-template-findings-get-answered: This repository reads the open findings in hivevm/nuc and answers each there

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the plans and the design revisions of this repository that concern the template, and the issues of the template-finding form in hivevm/nuc
- **Supersedes:** [OPS-template-findings-are-read](OPS-template-findings-are-read.md)

## Context

A derived project sends its findings about the template as issues in hivevm/nuc, in the form of
NUC-template-learns-from-projects §2. Only a human sends one, by its clause 4.

OPS-template-findings-are-read decided how this repository reads those issues and answers them.
Its header carries the field `Extends:`, naming clause 5 of the template's ADR on learning from
projects. That clause, *Reading*, made the open issues of that form an input of the template's
design revision.

OPS-nuc-tools-governs-the-template §1 names OPS-template-findings-are-read as the home of that
clause. Template release v0.19.0 removed the clause from the template, and its number stays unused.
From that release on, the clause binds through its home alone,
by OPS-nuc-tools-governs-the-template §2.

So the field names a clause the template no longer has, and the clause it named is this decision
itself. An ADR cannot extend its own clause. After this repository takes up v0.19.0, the check of
the supersessions fails on the field. The text of OPS-template-findings-are-read is fixed since its
acceptance. Only a superseding ADR or a normalization changes such text
(NUC-decisions-are-proposed-then-accepted §6).

This ADR restates OPS-template-findings-are-read whole, with the same clauses under the same
numbers. It drops the `Extends:` field and changes no duty. Its only other changes of wording name
the removed clause as history, not as a rule in force.

The maintainer decided in nuc-tools#300 that projects report to hivevm/nuc and know nothing of
nuc-tools. So the issues stay where they are, and this repository reads them, answers them, and
closes them there. Clause 1 says "the maintainer" where the template's clause said "the human".
Here the human is the template's maintainer. The plan is `docs/plan/template-governance/`.

## Decision

We will read the open findings in hivevm/nuc as an input of this repository's plans and design
revisions. Each gets the plan that takes it up or the reason it is declined.

1. **Reading.** The open issues of that form are an input of each design revision and each plan of
   this repository that concerns the template. This is the home of the template's former clause on
   reading. It widens that clause from the design revision to each plan.
   - The maintainer must bring them in: by handing them over, or by instructing the session to read
     them with `gh` (NUC-main-only-via-pr §2).
   - The revision or the plan must list each one as a candidate for a ticket.
   - The maintainer must decide which candidate becomes a ticket.
   - The maintainer must close each issue the revision or the plan listed, with a link to its ticket
     or the reason it was declined.
2. **The answer.** The answer to an issue stands on that issue in hivevm/nuc. A session may draft it
   under `.scratch/`. It posts it only on the maintainer's instruction (NUC-main-only-via-pr §2).
3. **No second channel.** This repository opens no issue form of its own for findings about the
   template. A finding about the template that a session of this repository meets goes to its
   backlog, as NUC-large-work-is-planned §6 says.

**Out of scope:**

- the source, form, draft, and sending of a finding, and the setup of a derived project. Clauses 1
  to 4 and 6 of NUC-template-learns-from-projects keep them in the template;
- the labels, milestones, and triage of hivevm/nuc beyond clause 1.

## Latitude

None.

## Alternatives considered

- **Keep the field and change the rule in `nuc`.** The check would accept an `Extends:` field that
  names a removed clause. The field would then claim a base clause that no longer exists, and every
  project could do the same.
- **Correct the header of the old ADR in place.** Its text is fixed since its acceptance. Only a
  superseding ADR or a normalization changes such text
  (NUC-decisions-are-proposed-then-accepted §6).
- **Turn the field into `Narrows:`.** The clause is gone from the template, so there is nothing left
  to narrow. The field would fail the same check.
- **Projects report to nuc-tools.** Every derived project would then carry the name of a second
  repository. The maintainer decided in nuc-tools#300 that projects know nothing of nuc-tools.
- **Move the issues into nuc-tools by transfer.** A project's human would lose the issue they sent.
  The answer stays where the question stands.
- **Read them only at the template's design revision, as before.** A plan of a release would then
  miss a finding that came in after the last revision.

## Sources / Prior art

- OPS-template-findings-are-read, whose clauses this ADR restates.
- The template's ADR on learning from projects at d7d9d3f, clause 5, the text this home took over.
- Template release v0.19.0, which removed that clause and left its number unused.
- OPS-nuc-tools-governs-the-template, clauses 1 and 2.
- nuc-tools#300, decision 2 and step 3; the maintainer's choice of this successor on 2026-12-31.

## Consequences

- Positive: a project's finding gets its answer where it was sent.
- Positive: the record passes the check of the supersessions after the take-up of v0.19.0.
- Negative / trade-offs: each plan of the template reads one more repository, through `gh`.
- Follow-ups: whether a sensor of `nuc` lists the open findings, which today only `gh` does.

## Enforcement

**Not mechanically decidable:** whether a plan read the open issues is a judgment of its review.
Reading them takes the network and the maintainer's instruction, which no check of `nuc` has.
