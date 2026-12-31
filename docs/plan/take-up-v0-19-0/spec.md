# Spec: take up template release v0.19.0, as nuc 0.16.11

## Decisions

The maintainer took each recommended answer below on 2026-12-31. Ticket 01 drafts the ADRs that
the answers to 1 to 4 call for. The other tickets read the answers as decisions.

1. **The mentions of the removed `NUC-` ADRs in this repository's own accepted ADRs.** The take-up
   deletes NUC-rule-text-is-budgeted, NUC-template-bash-moves-into-nuc, and the old ADR of the
   hooks from `docs/adr/` (`NUC-hooks-run-nuc`, superseded by NUC-hooks-and-index-run-nuc).
   A dry run on a clone of `main`, with the three files deleted, fails
   `docs/adr-refs:unmatched` on 34 lines of 8 accepted ADRs:
   - API-citations-follow-the-clause-home (now API-citations-name-the-clause-home);
   - OPS-template-bash-moves-into-nuc;
   - OPS-template-rule-text-is-budgeted;
   - ARCH-rules-ported-gh-for-settings;
   - API-sensors-ported-settings-read-inside;
   - API-budget-silent-on-derived-trees;
   - OPS-nuc-tools-governs-the-template;
   - API-setup-close-names-side-effects (now API-setup-close-removes-budget-list).

   It also fails 4 lines of the sources and 9 lines of the tests. Most of the ADR lines are not
   citations a map can move. They are the restatements of the `OPS-` homes ("This restates clauses
   1 to 5 of …"), the rows of the table of moved clauses, and history. The map would turn them into
   self-citations. NUC-decisions-are-proposed-then-accepted §6 allows a take-up to move citations
   only.
   - (a) Supersede each of the 8 ADRs with a successor that names the removed ADR by topic. That
     is the precedent of the take-up of v0.17.0. It means 8 successors and 8 acceptances.
   - (b) Normalize this repository's record with the take-up. The pending ticket
     `revision-2026-12-29/08-the-next-normalization` would join. This is the largest option.
   - (c) **Recommended:** one `API-` ADR that narrows what `docs/adr-refs` reads. A mention of a
     `NUC-` ADR that nuc's list of ADRs moved whole (API-citations-name-the-clause-home §4) names
     passes where the tree holds that ADR's `OPS-` home. The list widens to every ADR that
     OPS-nuc-tools-governs-the-template §1 moves whole, the bash ADR among them.
     - Only this repository holds an `OPS-` home, so no derived tree changes (Q-6).
     - The sources and tests then need no spelling in two parts for these two identifiers.
     - The one line on the old ADR of the hooks moves by the map to NUC-hooks-and-index-run-nuc.
       Its hand-off lists the line for the next normalization, as the take-up of v0.18.0 did.
2. **The contract of `decides` once the `NUC-` halves are gone.** Clause 11 of
   API-citations-follow-the-clause-home (now API-citations-name-the-clause-home) holds each clause
   in `decides` to a clause of an accepted ADR of the tree. Its *Out of scope* hands the `NUC-`
   halves to this spec. After the take-up, `NUC-rule-text-is-budgeted §1` names no file, and
   `NUC-releases-are-semver-tags §8` names a clause the file lacks. The halves must stay, so that
   trees of v0.16.0 to v0.18.0 keep their citations and `nuc explain`. **Recommended:** the ADR of
   question 1 narrows that clause as well. A `NUC-` half passes where the table of moved clauses
   holds its row and the test copy of v0.18.0 holds the clause under the row's title. The two
   copies that the explain unit test reads from `docs/adr/` today move under the tests, as
   TEST-copies-keep-foreign-identifiers §5 says.

   **Decided on 2026-12-31 for questions 1 and 2:** a change of a clause of an ADR in force here is
   a supersession. API-citations-name-the-clause-home supersedes
   API-citations-follow-the-clause-home (now API-citations-name-the-clause-home) and changes its
   clauses 4, 6, and 11. A superseded ADR is no longer read, so its line on the old ADR of the
   hooks no longer fails.
   API-adrs-moved-whole-stay-named keeps only the pass of `docs/adr-refs`, and narrows
   NUC-adrs-are-named-by-category §6. Both are accepted in one commit.
3. **`docs/budget.txt` leaves derived projects. What applies.** Ticket 09 of template-governance
   names two ways: `nuc setup --close` removes the list, and the take-up deletes it in projects
   already set up. API-budget-silent-on-derived-trees leaves "the list itself" to this take-up.
   But OPS-template-rule-text-is-budgeted §2 says that "a take-up replaces it". As it stands,
   `nuc upgrade` writes the template's list into every project that kept it unchanged. A project
   that deleted it gets a judgment. **Decided on 2026-12-31:** two `API-` ADRs that supersede, since
   a change of a clause of an ADR in force here is a supersession:
   - `nuc setup --close` removes `docs/budget.txt` as part of the core, where the tree holds no
     `docs/adr/NUC-rule-text-is-budgeted.md`
     (API-setup-close-removes-budget-list supersedes API-setup-close-names-side-effects);
   - on a tree without `TEMPLATE-SETUP.md`, `nuc upgrade` deletes `docs/budget.txt` whatever it
     holds, writes no list there, and lists no judgment for it, where the new release holds no
     `docs/adr/NUC-rule-text-is-budgeted.md`
     (API-upgrade-deletes-the-budget-list, now API-upgrade-drops-unchanged-template-tables,
     supersedes `API-upgrade-merges-rules-and-setup`). A take-up to v0.17.0 or v0.18.0 still
     replaces the list;
   - OPS-template-rule-text-is-budgeted binds the template's tree alone, by its *Applies to* and
     its Out of scope, so it changes no word.

   `nuc setup --open` lists nothing new. This repository deletes its own list at its take-up. The
   budget rules are silent on its tree since 0.16.10, and the sensors read a list only where one
   exists.
4. **The finding of `nuc sense review-binding` on a removed ADR** (ticket 09 doubts). The sensor
   lists bd21c2a and de10b75 of the cut, since a deleted `NUC-` ADR is not "accepted after the
   commit". **Recommended:** fix it in 0.16.11 with an ADR that narrows
   API-sensors-ported-settings-read-inside for this sensor. A `NUC-` ADR that is accepted before the
   commit and deleted by it, with its budget line deleted too, counts as corrected. The ADR reads
   OPS-template-corrects-in-place §1 as covering a removal. The maintainer accepted the six
   corrections of the cut, removals included, on 2026-12-31. The other way is to keep the report
   and name it in each hand-off. The sensor fails nothing, but the folding of the `NUC-` ADRs that
   the backlog plans would meet the report again.
5. **`nuc budget --lower` cites the removed ADR.** **Recommended:** no new ADR. Its findings go
   through `cited`, as the findings of `nuc check` do. API-budget-silent-on-derived-trees §15
   already asks for "the form … that `budget/size` gives it". On the template's tree at v0.19.0,
   that form is `(OPS-template-rule-text-is-budgeted)`, by API-citations-name-the-clause-home §6.
   So this is a bug fix with a regression test. If the human wants it decided explicitly, ticket 01
   drafts a short narrowing ADR instead.
6. **Where the template's release procedure lives.** Template v0.19.0 removes *Cutting a release*
   from its `CONTRIBUTING.md`. This repository's `CONTRIBUTING.md` carries a copy of that section,
   word for word, which describes the template's cut and not nuc's. **Recommended:** at the
   take-up, that section becomes *Cutting a template release*, this repository's own text. It
   holds the seven steps of the cut's hand-off, each citing its `OPS-` home:
   OPS-template-cuts-its-releases, OPS-template-pace-suspended-until-asked (the step that asks
   whether the pace resumes), and OPS-template-rule-text-is-budgeted §5.
   - No new ADR is due, since those ADRs hold the rules and the section holds only steps.
   - No skill either: NUC-procedures-are-skills §1 covers the procedures of the rule file.
   - The steps of nuc's own release chain are not written down in 0.16.11. Writing them is a
     backlog candidate.
7. **The order: two steps.** CI runs the pinned, released nuc (clauses 3 and 5 of
   SEC-gates-run-a-released-nuc), and the narrowed `docs/adr-refs` ships only in 0.16.11. A
   take-up in the same pull request would fail CI on every mention of the deleted ADRs. So the
   maintainer decided on 2026-12-31:
   - **Step 1.** Tickets 01 to 05 and 08 land on `feat/nuc-0-16-11` in one pull request. Then nuc
     0.16.11 is released and pinned (ticket 07).
   - **Step 2.** Ticket 06, the take-up of v0.19.0, comes after that pin, in its own pull request on
     its own branch. It also needs the tag v0.19.0, since `nuc upgrade` reads
     `refs/template/v0.19.0`.
   - Where step 2 needs a change of nuc, a patch 0.16.12 follows.
8. **nuc knows v0.19.0 in 0.16.11.** **Recommended:** yes, as 0.16.5 did for v0.18.0. It is a
   patch, and the floor stays v0.16.0. v0.19.0 is checked by v0.17.0's list unless the template
   changed a check, which ticket 05 verifies.
9. **The specification cites a moved clause.** Q-15 cites NUC-template-work-is-paced §1, whose home
   is OPS-template-pace-suspended-until-asked §1. **Recommended:** ticket 06 drafts the move as a
   commit of its own, and the human lands it (NUC-documents-are-fixed §2).
10. **The notes of v0.19.0 on `docs/budget.txt`.** The prepared notes say: "take up docs/budget.txt,
    or delete it". **Recommended:** correct step 3 before the tag to "delete `docs/budget.txt`". The
    reason: nuc 0.16.10 needs no list on a derived tree, and from 0.16.11 on, `nuc upgrade` deletes
    it. The text is the maintainer's to cut, not a ticket of this plan.
11. **The five cases of the deleted self-tests.** The template's setup self-tests leave with the
    scripts, and five of their template-level cases are held by nothing since. The maintainer
    decided on 2026-12-31 that `nuc` holds them, as tests of this repository on a fixture of
    v0.19.0, not as rules of `nuc check`. So no new rule and no ADR is due, the list of v0.19.0
    stays v0.17.0's (decision 8), and trees of v0.16.0 to v0.18.0 keep their findings byte for
    byte (Q-6). Ticket 08 writes them.

## Problem

Template release v0.19.0 is about to be cut from the pull requests of template-governance tickets 09
and 10. Its tag does not exist yet. The release moves the clauses that bind only the template's
repository to `OPS-` ADRs of nuc-tools. It removes NUC-rule-text-is-budgeted,
NUC-template-bash-moves-into-nuc, and the old ADR of the hooks that NUC-hooks-and-index-run-nuc
superseded. It splits four `NUC-` ADRs and takes up
`nuc setup` and `nuc sense repo-settings`. Its minimum is nuc 0.16.10.

nuc 0.16.10 cites each moved clause at its home and is silent about the budget on a derived tree.
Four things remain:

- `nuc` places a tree of v0.19.0 at v0.18.0.
- `nuc budget --lower` still prints `(NUC-rule-text-is-budgeted)` on the template's tree once that
  ADR is gone.
- `nuc sense review-binding` lists the template's removal of an ADR as a mixed commit.
- Every derived project keeps the template's budget list, though no rule there reads it.
  `nuc upgrade` even writes the list into a project that kept it unchanged.

This repository itself carries v0.18.0. Its own record, sources, and tests name the three ADRs
that v0.19.0 deletes, and its tests read two template copies from its own `docs/adr/`. A plain
take-up would turn its gate red.

## Solution

nuc 0.16.11 knows v0.19.0. On a derived project, `nuc setup --close` and `nuc upgrade` remove the
template's budget list. `nuc budget --lower` cites the budget at its home in force, and
`nuc sense review-binding` passes the template's removal of a `NUC-` ADR. This repository carries
v0.19.0 with a green gate:

- its record names the moved ADRs as the questions above decide;
- its own budget list is gone;
- its `CONTRIBUTING.md` holds the procedure of a template release.

A derived project takes up v0.19.0 with one update of `nuc`, one `nuc upgrade`, the judgments it
lists, and the citations its notes ask it to move by hand.

## Existing behaviour

- `nuc` knows v0.16.0, v0.17.0, and v0.18.0. It places a newer tree at v0.18.0
  (API-floor-at-v0-16-0). The test of the known releases and its table of releases hold the list.
- `nuc setup --close` removes what
  API-setup-close-names-side-effects §6 (now API-setup-close-removes-budget-list) lists, which does
  not include the budget list. The functional-core and isolation tests and the setup contract tests
  pin it.
- `nuc upgrade` decides the budget list as every other path. It writes the new release's entry
  where the project's equals the old release's, and lists a judgment otherwise
  (`API-upgrade-merges-rules-and-setup`, now
  API-upgrade-deletes-the-budget-list, now API-upgrade-drops-unchanged-template-tables). The
  contract tests of `nuc upgrade` pin the three-way rule.
- `nuc budget --lower` prints the leftover rises in the form of `budget/size` with its own constant
  citation. It does not pass them through `cited`. Its contract tests pin the bytes on trees that
  hold NUC-rule-text-is-budgeted, and those must stay.
- `nuc sense review-binding` passes a correction only where each `NUC-` ADR is accepted before and
  after the commit. Its unit tests on the template's correction pin the cases that must stay.
- The explain unit test reads this repository's copies of NUC-rule-text-is-budgeted and
  NUC-releases-are-semver-tags as copies of v0.18.0. The contract test of `decides` holds each
  clause to an accepted ADR of `docs/adr/`. The contract test of the two homes holds both halves.
- `docs/adr-refs` fails a mention, outside a code span, of an ADR whose file is missing. Superseded
  and rejected ADRs are not read.
- Every message on trees of v0.16.0 to v0.18.0 stays byte for byte (Q-6).

## Goals served

- G-14: when the template cuts v0.19.0, nuc carries its placement, its list, and its take-up.
- G-15: `nuc upgrade` on a twin of a derived project on v0.18.0 leaves a tree that passes
  `nuc gate` once the listed judgments are done. The budget list is no longer one of them.
- G-16: the take-up confirms on this repository that the base of v0.19.0 holds no clause that binds
  only the template's repository.
- G-6: a finding of `nuc budget --lower` names the ADR the tree holds.
- Q-6: no green tree turns red. Every changed case is listed with the ADR that decides it.

## User stories

1. As a maintainer of a derived project, I want `nuc` to read my tree of v0.19.0 as v0.19.0, so that
   its checks and its take-up match the release I carry.
2. As a maintainer of a derived project, I want `nuc upgrade` to delete the template's budget list,
   so that I keep no counts of text I may not edit.
3. As a new project, I want `nuc setup --close` to remove the budget list, so that the closed setup
   leaves no file of the template's ratchet behind.
4. As the template's maintainer, I want `nuc budget --lower` to cite the budget's home, so that its
   output and `nuc check`'s agree on the tree of v0.19.0.
5. As the template's maintainer, I want `nuc sense review-binding` to pass a correction that removes
   a `NUC-` ADR with its budget line, so that a cut is not listed as a mixed commit.
6. As the maintainer of nuc-tools, I want this repository on v0.19.0 with a green gate, so that nuc
   is tested on the release the projects take up.
7. As the maintainer of nuc-tools, I want the steps of a template release in this repository, so
   that the next cut does not depend on a hand-off note.
8. As a maintainer of a derived project, I want a release of nuc that does all this, so that a
   Dependabot update brings it.

## Implementation decisions

- **Release.** nuc 0.16.11, a patch, on floor v0.16.0 (OPS-nuc-minor-names-its-floor). Every tree
  from v0.16.0 to v0.19.0 is decided. The maintainer decided this on 2026-12-31.
- **The pace.** The pace of template releases stays suspended
  (OPS-template-pace-suspended-until-asked). This plan cuts no template release.
- **Placement.** v0.19.0 joins the known releases. Its list is v0.17.0's unless a check of the
  template changed between v0.18.0 and the cut. The new ADRs of 0.16.11 change no check that the
  lists hold.
- **The budget list on a derived tree.** As question 3 decides: the close removes the list, and the
  take-up deletes it on a derived tree. The template's tree keeps its list and its ratchet. A
  project in its setup still has `TEMPLATE-SETUP.md`, so it keeps the list until the close.
- **`nuc budget --lower`.** Its standard-output findings pass through the same citation step as
  `nuc check`'s, as question 5 decides. On a tree that holds NUC-rule-text-is-budgeted, every
  byte stays.
- **`nuc sense review-binding`.** As question 4 decides. Every other case of a correction stays.
- **This repository's record.** As questions 1 and 2 decide. The citations of moved clauses that
  this repository's own files make move by the map of v0.19.0, through `nuc remap`. Unlike in a
  derived project, the `OPS-` homes exist here, so `docs/adr-refs` passes the result. The map
  leaves these as they stand:
  - the restatements in the `OPS-` homes;
  - the tables of moved clauses and of successors, in the sources and in the ADRs;
  - the copies (TEST-copies-keep-foreign-identifiers).
- **The take-up.** It follows `normalize` section 7 and the notes of v0.19.0:
  - `nuc upgrade v0.19.0` from `refs/template/v0.19.0`;
  - the `NUC-` files, `AGENTS.md`, and the blob list, with the three removed ADRs deleted;
  - `CONTRIBUTING.md`, merged by hand, and the skills `design-revision` and `normalize`;
  - this repository's own `docs/budget.txt` deleted;
  - the citations moved;
  - the README's `Template release` line at v0.19.0.
- **The template's release procedure** goes into this repository's `CONTRIBUTING.md`, as question 6
  decides.
- **Branch and merges.** The plan lands through its own pull request first. Then, in the two steps
  of decision 7:
  - tickets 01 to 05 and 08 gather one at a time on `feat/nuc-0-16-11`, one pull request, which the
    maintainer merges;
  - the release pull request, the Features pull request, and the pin pull request of 0.16.11 follow
    under the standing approval of the release chain (ticket 07);
  - ticket 06 then takes up v0.19.0 on a branch and pull request of its own.

## Testing decisions

- The seams are the existing contract tests of `nuc setup`, `nuc upgrade`, `nuc budget`, and
  `nuc check`, the unit tests of the review-binding sensor and of the explain module, and the test
  of the known releases. New cases copy their neighbours.
- Each changed case is a regression test that fails before its change. The cases on trees that
  hold the removed ADRs stay byte for byte, as pins.
- The functional-core and isolation tables gain the close's new removal, as they hold every write
  of the close.
- The take-up of v0.19.0 is proved twice:
  - by `nuc gate` on this repository and by CI;
  - by `nuc upgrade` on a twin of a derived project on v0.18.0, which passes `nuc gate` after the
    listed judgments and keeps no budget list.
- The five cases of the deleted self-tests (decision 11) are tests on a fixture of v0.19.0, at the
  seam of the contract tests of `nuc setup`, `tests/contract/setup.rs`.
- The dry run of question 1, a clone with the three `NUC-` files deleted, is the demo of ticket 04.

## Out of scope

- The cut itself, its pull requests against hivevm/nuc, the release notes of v0.19.0, and the tag.
  These are template-governance tickets 09 and 10 and the maintainer's.
- Any change in hivevm/nuc after the cut. One example is a later minimum of 0.16.11 in the
  template, which waits for the maintainer.
- The normalization of this repository's record, and the texts the pending normalization ticket
  lists.
- The written steps of nuc's own release chain.
- A change of the specification beyond the draft of question 9.
- The design revision of template-governance and of this spec.
- Two doubts of the cut's hand-off, handed to the design revision of template-governance:
  - the template's correction is handled in three ways: dropped from section 3 of `AGENTS.md`,
    kept with its `OPS-` home cited elsewhere, and dropped from one *Out of scope*;
  - step 6 of the `design-revision` skill keeps "In the template's own repository, such a cause is
    a candidate for a ticket of step 7", which is no moved clause.

## ADR impact

Binding:

- API-floor-at-v0-16-0, API-gate-runs-lists-per-release, OPS-nuc-minor-names-its-floor, and
  OPS-release-tag-on-pinned-commit;
- API-citations-name-the-clause-home, API-budget-silent-on-derived-trees,
  API-setup-close-names-side-effects (now API-setup-close-removes-budget-list),
  `API-upgrade-merges-rules-and-setup` (now
  API-upgrade-deletes-the-budget-list, now API-upgrade-drops-unchanged-template-tables),
  API-sensors-ported-settings-read-inside, and API-release-notes-sum-the-budget;
- OPS-nuc-tools-governs-the-template and the `OPS-` homes of the moved clauses, among them
  OPS-template-rule-text-is-budgeted and OPS-template-corrects-in-place;
- TEST-copies-keep-foreign-identifiers, DEV-checks-change-here-against-copies, and
  DEV-one-agent-one-ticket;
- of the template's: NUC-releases-are-semver-tags §6, NUC-base-is-fixed,
  NUC-decisions-are-proposed-then-accepted §6, and NUC-adrs-are-named-by-category §6.

New ADRs are due before their tickets' code, drafted by ticket 01 through `propose-adr`:

- the budget list leaves a derived tree (question 3):
  API-setup-close-removes-budget-list supersedes API-setup-close-names-side-effects, and
  API-upgrade-deletes-the-budget-list, now API-upgrade-drops-unchanged-template-tables,
  supersedes `API-upgrade-merges-rules-and-setup`;
- review-binding passes a correction that removes a `NUC-` ADR (question 4):
  API-review-binding-passes-adr-removal narrows API-sensors-ported-settings-read-inside for that
  sensor, as API-release-notes-sum-the-budget did;
- this repository's record names the ADRs moved whole (questions 1 and 2):
  API-citations-name-the-clause-home supersedes API-citations-follow-the-clause-home, and
  API-adrs-moved-whole-stay-named narrows what `docs/adr-refs` reads
  (NUC-adrs-are-named-by-category §6);
- none for `nuc budget --lower`, a bug fix under decision 5.

A change of a clause of an ADR in force here is a supersession (decided on 2026-12-31). The five
cases of the deleted self-tests need none, since they become tests and no rule (decision 11).
