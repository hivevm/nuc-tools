# Spec: nuc-tools governs the template

## Problem

The template ships its own self-management to every derived project (hivevm/nuc-tools#300). At
d7d9d3f of hivevm/nuc, about 1,400 of the 10,800 words of the `NUC-` Decision and Enforcement
sections bind only the template's own repository. Every session in every derived project reads
them all the same:

- how the template cuts a release, picks its version, and re-cuts its record;
- how fast it releases and normalizes;
- the ratchet of its rule-text budget, and the list of counts each project carries;
- how its design revision reads the findings that projects send;
- the template's right to correct its own `NUC-` ADRs in place;
- the port of the template's bash into `nuc`, which ends with the take-up of `nuc` 0.16.8.

The template's maintainer decided on 2026-12-30 that nuc-tools governs the template. Its backlog,
plans, pace, budget, and reading of findings move to nuc-tools. Projects keep reporting to
hivevm/nuc and know nothing of nuc-tools. The cut rides template release v0.19.0, no earlier than
2027-01-11.

Without this spec, `nuc` would cite clauses the template deletes. A derived project would then
read citations of ADRs it no longer holds, and the budget rules would fail its tree.

## Solution

A derived project of template release v0.19.0 carries only the rules a project needs. It takes up
v0.19.0 with one update of `nuc` and one `nuc upgrade`, as before. The clauses that left the
template live on as `OPS-` ADRs of nuc-tools, which binds the template's repository.

From `nuc` 0.16.10 on, every rule that decides a moved clause names both homes. On a tree that
still holds the clause, its findings cite the `NUC-` clause byte for byte as today. On a tree
without it, they cite the `OPS-` home. `nuc explain` answers for both. The budget rules pass a
derived project's tree without a list, and count nothing there. `nuc sense release-notes` prints
the release sum of the budget for the template's maintainer.

The governance ADR ends the rule of 2026-12-20 that nuc-tools does no work in the template. From
then on, nuc-tools' sessions open the template's changes as pull requests against hivevm/nuc, and
its maintainer merges them.

## Existing behaviour

- `budget/list` and `budget/size` decide NUC-rule-text-is-budgeted §1. Their messages cite the ADR
  without a clause. On every tree, `budget/list` fails a missing list with `absent`. On a tree
  without the setup file, `budget/size` counts `AGENTS.md` and the `NUC-` ADRs.
  API-budget-counts-and-lowers, superseded by API-budget-silent-on-derived-trees, decided both.
  The derived-project cases of the copied budget table, the unit tests of `budget/size`, and the
  budget tests of the `nuc check` suite pin them.
- `docs/template-release` decides NUC-releases-are-semver-tags §4 and §8. Clause 4 stays and clause
  8 moves.
- `nuc sense review-binding` cites NUC-decisions-are-proposed-then-accepted §4. Its test for the
  template's correction decides the third bullet of that clause, which moves. The clause keeps its
  number and title, so its citation stays.
- `docs/opens-no-issue`, `github/opens-no-issue`, and `github/template-identity` cite
  NUC-template-learns-from-projects §4 and §6. Both clauses stay, so these rules do not change.
  This shrinks the list of step 5 of #300.
- The table of successors in the explain module moves a citation to a successor that keeps the
  clause numbers (API-citations-name-the-clause-home §1, now API-citations-name-homes-in-force).
  Before ticket 04 it knew no clause that moves to an ADR of another record.
- One contract test holds each rule that a `NUC-` ADR names to name that ADR in its `decides`.
  A unit test of the explain module holds each entry of `decides` to one ADR with at most one
  clause. A second contract test holds each clause in `decides` to a clause of an accepted ADR.
- `nuc sense release-notes` reads git alone and prints the field "A derived project acts on" of
  each merge since the last release tag. It prints nothing of the budget.
- Every message on trees of template releases v0.16.0 to v0.18.0 must stay byte for byte (Q-6). The
  contract fixtures and the copied tables hold this, but for the cases an accepted ADR lists.

## Goals served

The goals below marked *candidate* are drafts that ticket 03 hands to the human. They are pending
until the human lands them in the specification (NUC-documents-are-fixed §2).

- G-6: a finding names a rule and its reason, and `nuc explain` names both homes of a moved clause.
- Q-2 and Q-6: no green tree turns red, and every case the change moves is listed with the ADR that
  decides it.
- G-14 (*candidate*, #300's G-13): when the template cuts a release, `nuc` already carries its
  list, its migrations, and its take-up.
- G-15 (*candidate*, #300's G-14): `nuc upgrade` on a twin of a derived project leaves a tree that
  passes `nuc gate` once the listed judgments are done.
- G-16 (*candidate*, #300's G-15): at a template release, no file and no `NUC-` clause binds only
  the template's own repository.
- G-17 (*candidate*, #300's G-16): every open template finding in hivevm/nuc carries a plan or a
  reason for declining it at each template release.
- Q-13 (*candidate*): the rule text a derived session starts from does not grow between template
  releases but by an accepted rise.
- Q-14 (*candidate*): the median review rounds and fresh tokens per hand-off do not rise between
  template releases.
- Q-15 (*candidate*): a derived project needs at most one take-up of a minor in 14 days.

## User stories

1. As a maintainer of a derived project, I want the base to hold only rules for projects, so that
   my sessions read fewer words before they work.
2. As a maintainer of a derived project, I want to keep reporting findings to hivevm/nuc, so that I
   need to know nothing of nuc-tools.
3. As a maintainer of a derived project on template v0.18.0, I want `nuc` 0.16.10 to print the same
   findings as 0.16.9, so that the update turns nothing red.
4. As a maintainer of a derived project on template v0.19.0, I want each finding to cite where the
   moved clause lives now, so that I find the reason.
5. As a reader of a finding, I want `nuc explain` to answer for the `NUC-` clause and its `OPS-`
   home alike, so that either citation leads me to the rule.
6. As a maintainer of a derived project, I want no budget list and no budget finding, so that a
   take-up does not ask me to keep counts of text I may not edit.
7. As the template's maintainer, I want the release notes to name each line of the budget that rose
   since the last tag, so that I accept each rise on purpose.
8. As the template's maintainer, I want the template's changes to arrive as pull requests planned
   by nuc-tools, so that I review and merge them.
9. As the maintainer of nuc-tools, I want each moved clause in an `OPS-` ADR of its own, so that it
   binds the template's repository and is superseded on its own.
10. As the maintainer of nuc-tools, I want the open template findings of hivevm/nuc read as an input
    of planning and of the design revision, so that each gets a plan or a reason.
11. As the maintainer of nuc-tools, I want the goals of the template in this specification, so that
    an ADR about the template weighs them.

## Implementation decisions

- **The moves.** The human decided on 2026-12-31 what moves. Each moved part gets its own `OPS-`
  ADR of nuc-tools:
  - NUC-rule-text-is-budgeted moves whole. At v0.18.0 it holds clauses 1 to 4. The release sum,
    clause 5, exists only on the template's main at d7d9d3f, and its home takes it too.
  - NUC-template-work-is-paced: clause 1 moves. Clauses 2 to 4 stay. Both sentences of clause 3
    bind derived projects, and the `normalize` skill names it as its precondition. The `OPS-` home
    adds only the pace of the template's own normalization (human, 2026-12-31).
  - NUC-template-learns-from-projects: clause 5, the reading of the findings, moves. Clauses 1 to 4
    and 6 stay.
  - NUC-releases-are-semver-tags: clauses 2, 3, 7, and 8 move, the cut of a release. Clauses 1, 4,
    5, and 6 stay, the tag form, the release line, and the take-up.
  - NUC-decisions-are-proposed-then-accepted: only the third bullet of clause 4 and the sentence of
    clause 6 on the template's correction in place move.
  - NUC-template-bash-moves-into-nuc moves. Its home goes once v0.19.0 carries the take-up of
    `nuc` 0.16.8.
- **Deviations from #300.** #300 moves clauses 1 to 4 of the releases ADR, all of clauses 4 and 6
  of the decisions ADR, and clause 3 of the pace ADR. Its list of step 5 names three rules whose
  clauses stay. Its goals G-13 to G-16 are G-14 to G-17 here, since G-13 is taken.
  Ticket 09 comments each deviation on #300.
- **The governance.** One `OPS-` ADR decides that nuc-tools governs the template: backlog, plans,
  pace, budget, and the reading of findings. It names how its sessions open pull requests against
  hivevm/nuc on the human's instruction (NUC-main-only-via-pr §2). The backlog entry on folding the
  `NUC-` ADRs moves into nuc-tools' backlog.
- **Acceptance waits for the Non-Goal.** The Non-Goal "No rules in the tool" calls the template's
  ADRs the source of every rule. The `OPS-` homes contradict it until its restatement lands. So
  the human accepts the ADRs of tickets 01 and 02 only after landing ticket 03. Their drafting
  starts at once (human, 2026-12-31).
- **Two homes in `decides`.** A rule that decides a moved clause names the `NUC-` clause and its
  `OPS-` home. `nuc explain` lists the rule under either. Each entry keeps one ADR with at most one
  clause, so a rule gains a second entry.
- **The citation.** The explain module holds a table of moved clauses: the `NUC-` ADR, the clause
  number, its bold title, and the `OPS-` home. A finding cites the `NUC-` clause where the tree
  holds that ADR and its Decision holds that clause under that title. Otherwise it cites the
  `OPS-` home. The tracer ticket proposes this as an ADR,
  `API-citations-follow-the-clause-home` (now `API-citations-name-the-clause-home`, now
  API-citations-name-homes-in-force). It supersedes the ADR on the successors, since it widens
  that ADR's table.
- **A moved bullet.** Only the third bullet of NUC-decisions-are-proposed-then-accepted §4 moves,
  and the clause keeps its number and title. So `nuc sense review-binding` keeps citing the clause
  byte for byte. It only adds the `OPS-` home
  to `decides`, and `nuc explain` names it there.
- **The budget on a derived tree.** A tree without the setup file is a derived project. There,
  `budget/list` reports no missing list, and `budget/size` counts nothing. Growth on derived
  projects is measured by Q-13 through `nuc sense rule-load`. API-budget-silent-on-derived-trees
  decides this. The template's tree keeps its list and the ratchet.
- **The release sum.** `nuc sense release-notes` prints each line of the budget that rose or entered
  since the last release tag. It names the rise of each. It reads the list at both commits
  through git, as the budget rules parse it. An ADR decides the output, since it changes a ported
  sensor.
- **The order.** Ticket 01, then 02, then 04, then 05 and 06. Ticket 07 runs after 02, beside 04.
  Then 08. Five ADR acceptances fall before 2027-01-11: tickets 01, 02, 04, 06, and 07. The slack
  is ten days from 2026-12-31. Ticket 03 lands before the acceptances of 01 and 02.
- **The release.** Tickets 04 to 07 ship as `nuc` 0.16.10, a patch on floor v0.16.0
  (OPS-nuc-minor-names-its-floor), before 2027-01-11. Every change is additive (Q-6).
- **The cut.** nuc-tools' session opens the cut against hivevm/nuc as pull requests for v0.19.0.
  Their minimum names `nuc` 0.16.10. The template's maintainer merges them, no earlier than
  2027-01-11 (NUC-template-work-is-paced §1). The notes of v0.19.0 carry the map of every moved
  clause.

## Testing decisions

- The contract tests of `nuc check` and `nuc explain` are the seam. A fixture tree of v0.18.0 keeps
  each message byte for byte. A twin without the moved clause cites the `OPS-` home.
- The contract test of `decides` grows a check that each rule of a moved clause names both homes.
- The derived-project cases of the copied budget table that change are listed as decided by the
  successor, API-budget-silent-on-derived-trees (Q-2). The template's cases stay.
- The release sum is tested on fixture repositories with real git and two tags, as the contract
  tests of `nuc sense release-notes` do today.
- Prior art: the successor table and its tests, and the move of 0.15.0 for the template's bash ADR.

## Out of scope

- The take-up of template v0.19.0 into `nuc`: its list, its migrations, and `nuc upgrade`. Its
  content depends on what v0.19.0 carries beyond this cut. Examples are the removal of the hooks
  ADR that NUC-hooks-and-index-run-nuc superseded, and the take-up of 0.16.8. Each take-up has had
  a spec of its own. It starts once the cut's pull requests merge on the template's main, before
  the tag, so that `nuc` carries v0.19.0 when it is cut (G-14).
- Deleting the budget list from a derived project's tree. A project made from v0.19.0 carries the
  list until `nuc setup --close` removes it. The take-up spec of v0.19.0 adds that removal
  (`API-setup-close-names-side-effects`, now `API-setup-close-removes-budget-list`, now
  API-close-always-removes-budget-list) and the deletion in
  projects already set up. This repository keeps its own list and its budget rules until then.
- The contract test that holds each clause in `decides` to a clause of an accepted ADR. Once this
  repository takes up v0.19.0, the `NUC-` halves of the two-home entries fail it. The take-up spec
  of v0.19.0 handles that.
- The normalization that folds the remaining `NUC-` ADRs, which a later plan of nuc-tools takes.
- The landing of the goals in the specification, which is the human's.
- The issue template of findings and the step of the design revision that drafts a finding. Both
  stay in hivevm/nuc.

## ADR impact

Bound by API-citations-name-homes-in-force, API-budget-silent-on-derived-trees,
API-command-line-explains-clauses, API-sensors-revision-due-departs, API-floor-at-v0-19-0,
OPS-nuc-minor-names-its-floor, OPS-release-tag-on-pinned-commit, and DEV-one-agent-one-ticket.
Of the template's: the six ADRs whose clauses move, NUC-main-only-via-pr, NUC-base-is-fixed, and
NUC-documents-are-fixed.

New ADRs are due before the work starts:

- the governance ADR, and the `OPS-` home of each moved decision (tickets 01 and 02);
- the citation of a moved clause, which supersedes the ADR on the successors, since it widens its
  table: `API-citations-follow-the-clause-home` (now `API-citations-name-the-clause-home`, now
  API-citations-name-homes-in-force) (ticket 04);
- the budget on a derived tree, API-budget-silent-on-derived-trees (ticket 06);
- the release sum in `nuc sense release-notes` (ticket 07). API-sensors-revision-due-departs
  holds each sensor's standard output byte for byte to the bash's. The new ADR narrows that clause
  for `release-notes` in an ADR of its own, as the index's mechanics allow, and supersedes nothing.
