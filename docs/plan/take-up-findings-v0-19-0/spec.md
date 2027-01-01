# Spec: answer the findings of the take-ups of v0.19.0, as nuc 0.16.14 and template v0.20.0

## Decisions

The maintainer decided these on 2027-01-01. Ticket 01 drafts the ADRs that decisions 1, 2, 5, 6,
7, and 8 call for. The other tickets read the decisions as given.

1. **The merge of a `both` file (hivevm/nuc#217).** nuc 0.16.14 names the ready `git merge-file`
   command in the judgment of a `both` file, with the old tag as its base. `nuc upgrade` merges
   nothing itself. The real three-way merge stays a later candidate.
2. **The commits of a take-up (hivevm/nuc#215).** The rule that a commit of ADR text changes
   nothing outside `docs/adr/` does not bind a take-up. That rule is the first bullet of
   NUC-decisions-are-proposed-then-accepted §4.
   - The exemption lives in this repository's successor of the review-binding ADR, and `nuc`
     enforces it. No `NUC-` ADR changes for it.
   - `nuc sense review-binding` passes a commit that carries an `ADR map:` line. It also passes a
     commit whose changed ADR texts are all files of the base. This is nuc 0.16.14.
   - Section 7 of the `normalize` skill, in v0.20.0, only describes what `nuc` does and points to
     that successor. A skill states no rule (NUC-procedures-are-skills §3).
3. **A new `nuc` in the running container (hivevm/nuc#225).** Section 7 of the `normalize` skill
   and the notes name one way, a rebuild of the Dev Container. A hand-off note for the next
   session comes before it. No new command of `nuc` is due.
4. **The versions and the order.** The template's next release is v0.20.0, a minor. nuc keeps its
   floor at v0.16.0, so it stays 0.16.x (OPS-nuc-minor-names-its-floor). The order is:
   - the cut of v0.20.0 lands on the template's `main` first;
   - nuc 0.16.14 then carries the knowledge of v0.20.0, and is released;
   - the template's `minimum` rises to 0.16.14, and the maintainer tags v0.20.0. Its notes point
     to 0.16.14.

   No nuc 0.16.15 is due. The take-up here and the template pin name 0.16.14.
5. **A map line without a home (hivevm/nuc#219).** `nuc remap` treats a map line whose new
   identifier has no file in the tree like `-`, in every file. It moves nothing, lists the
   citation as left, and exits 2. The notes of v0.20.0 name the form a project writes by hand.
6. **A citation qualified by its repository (hivevm/nuc#221).** `docs/adr-refs` accepts an
   identifier followed by `of hivevm/nuc-tools`, in every file it reads.
7. **The pin of the nuc Action (hivevm/nuc#213).** `nuc upgrade` lists, as a judgment, a reference
   to `hivevm/nuc-tools` whose version comment is older than the new minimum. No new check of the
   gate.
8. **Mentions of a removed path and a lint that goes (hivevm/nuc#222, #224, #214).**
   - One new judgment key, such as `upgrade/path:named`, for each line outside the template's
     files that names a path the release deletes. A move is a deletion here. The accepted ADRs
     are listed apart.
   - hivevm/nuc#214 gets a key of its own, such as `upgrade/file:unlinted`.
   - The stale comment above the dropped tables, the second part of hivevm/nuc#214, is hand work.
     The answer on the issue and the notes of v0.20.0 name it. No code changes for it.
9. **The rest.**
   - The note on hivevm/nuc#211 becomes a closing line of `nuc remap`, such as `moved N citations
     in M files` or `nothing to move`.
   - Both parts of hivevm/nuc#216 are in: `nuc remap` lists each citation of a section without a
     number of a moved ADR, such as its *Latitude*. A map line may mark such a section whose
     meaning changed, so that its citations stay and are listed.
   - hivevm/nuc#218, #204, and #220 go into template release v0.20.0.

## Problem

Derived projects took up template release v0.19.0 with nuc 0.16.12 and filed eleven findings in
hivevm/nuc (#213 to #222, #224, #225), and a note on #211. Two earlier findings wait for the next
template release. #204 concerns the skill `propose-adr`. #220 concerns a superseded home that the
base names. nuc 0.16.13 narrowed what `nuc remap` moves under `docs/adr/`. It answers none of the
findings in full.

What the projects met, from their side:

- `nuc remap` writes a link to an `OPS-` home that the tree lacks, outside `docs/adr/`, and exits
  0. Only the next `nuc check` fails (#219).
- `nuc remap` moves a citation of a *Latitude* whose meaning reversed, without a word (#216). It
  prints nothing where it moved nothing, which reads like a failure to notice (#211).
- Outside Markdown, no form of an `OPS-` home passes `docs/adr-refs`, so the notes' code span
  leaves only the drop (#221).
- `nuc sense review-binding` lists a take-up as a commit that mixes ADR text with other paths.
  Splitting it took hand work on the blob list (#215).
- `nuc upgrade` leaves the merge of a `both` file to the session (#217). It does not list an
  Action pin below the new minimum (#213). It does not list a kept library whose only lint it
  dropped (#214). It lists no line of the project that names a path the release deletes (#222,
  #224).
- The running container keeps the old `nuc` after a take-up, and each session installed the new
  one differently (#225).
- The template still ships a sentence of its own correction (#218). It names the superseded home
  of its reading clause (#220). It does not say when to accept an ADR whose list its review
  completes (#204).

## Solution

A derived project takes up v0.20.0 with one update of `nuc` to 0.16.14, one `nuc upgrade`, and the
judgments it lists. The judgments then name every mention of a deleted path, a lint that goes, an
Action pin to raise, and the command that merges a `both` file. `nuc remap` moves only into homes
the tree holds, and lists the rest. It lists the sections of a moved ADR to read, and says what it
moved. A citation `OPS-<slug> §n of hivevm/nuc-tools` passes in every file. A take-up commits in
one commit without a finding of `nuc sense review-binding`. The `normalize` skill names the
rebuild of the container. The template no longer ships the findings of #204, #218, and #220.

## Existing behaviour

- **`nuc remap`** (API-remap-moves-accepted-citations, now API-remap-lists-what-it-leaves). Under
  `docs/adr/`, a `NUC-` line moves only where the tree holds the file of each new identifier.
  Outside `docs/adr/`, a line moves whatever files the tree holds. Without `--check` it prints each
  changed file on stdout, and nothing where it changed none. It reads no section without a number.
  The contract tests of the remap suite pin this, with the cases of the template's `test-remap.sh`,
  which must stay.
- **`docs/adr-refs`** (API-adrs-moved-whole-stay-named, now API-adr-refs-reads-qualified-homes;
  NUC-adrs-are-named-by-category §6). It fails a reference to an ADR whose file is missing, with
  `unmatched`. It passes a mention of an ADR moved whole where the tree holds its `OPS-` home. Its
  tests in the check suite pin it. The copied tables hold each case of the bash, and those must stay
  (Q-2).
- **`nuc sense review-binding`**
  (API-review-binding-passes-adr-removal, now API-review-binding-passes-take-ups;
  API-sensors-ported-settings-read-inside, now API-sensors-ported-pass-take-ups). It lists each
  commit that changes ADR text with a path outside the record, but the template's correction. Its
  unit tests pin this, and every other line must keep its bytes.
- **`nuc upgrade`**
  (API-upgrade-drops-unchanged-template-tables, now API-upgrade-names-what-it-leaves). It knows
  three rules, `upgrade/citation`, `upgrade/notes`, and `upgrade/file` with ten reasons. A `both`
  judgment names the `git diff` between the two tags. It reads no workflow file, and no project line
  that names a path. The contract tests of `nuc upgrade` and its table tests pin it. The key list
  beside the contract test holds its keys.
- **The known releases.** `nuc` knows v0.16.0 to v0.19.0 and places a newer tree at v0.19.0
  (API-floor-at-v0-16-0). The test of the known releases and its table hold the list.
- **This repository** carries template release v0.19.0 and runs nuc 0.16.13.
- Every message of `nuc check`, of the hooks, and of `nuc gate`, on trees of v0.16.0 to v0.19.0,
  stays byte for byte, but for the pass of decision 6 (Q-6). That pass turns no green tree red.

## Goals served

- G-4: `nuc upgrade` lists each judgment a take-up of v0.20.0 needs, the paths and the pin among
  them.
- G-14: when the template cuts v0.20.0, nuc 0.16.14 already knows it.
- G-15: a twin of a derived project on v0.19.0 passes `nuc gate` after the listed judgments, and
  the notes name no step beyond them but the rebuild.
- G-17: each finding of this spec gets its plan on its issue before v0.20.0 is cut.
- Q-6: no green tree turns red. Each changed output is listed with the ADR that decides it.
- Q-12: `nuc remap` keeps reading inside, and Q-12 names its ADR in force.

## User stories

1. As a maintainer of a derived project, I want `nuc remap` to leave a citation whose home my tree
   lacks, so that it writes no broken link.
2. As a maintainer of a derived project, I want `nuc remap` to list the citations it leaves, so
   that I rewrite each by hand.
3. As a maintainer of a derived project, I want `nuc remap` to say what it moved, so that its
   silence never reads like a miss.
4. As a maintainer of a derived project, I want `nuc remap` to list each moved citation of a
   *Latitude*, so that I read what it claims.
5. As the template's maintainer, I want a map line to mark a section whose meaning changed, so that
   its citations stay for the hand.
6. As a maintainer of a derived project, I want to cite an `OPS-` home as
   `OPS-<slug> §n of hivevm/nuc-tools` in a script's comment, so that the citation passes.
7. As a maintainer of a derived project, I want a take-up in one commit to pass
   `nuc sense review-binding`, so that I do not split it by hand.
8. As a maintainer of a derived project, I want the `both` judgment to name the `git merge-file`
   command, so that I merge the file against the old tag.
9. As a maintainer of a derived project, I want `nuc upgrade` to list my Action pin below the new
   minimum, so that CI does not refuse my first push.
10. As a maintainer of a derived project, I want `nuc upgrade` to list a kept library it no longer
    lints, so that I lint it myself.
11. As a maintainer of a derived project, I want each own line that names a deleted path listed,
    so that I fix it before the review.
12. As a session that takes up a release, I want one named way to the new `nuc`, so that the
    container does not hold two.
13. As a maintainer of a derived project, I want a base without the template's own steps, and with
    the home in force of each moved clause.
14. As an author of an ADR whose list its review completes, I want to know when it is accepted,
    so that no successors pile up.
15. As the maintainer of nuc-tools, I want this repository on v0.20.0 with a green gate, so that
    nuc is tested on the release projects take up.

## Implementation decisions

- **Two deliverables.** nuc 0.16.14 carries every change of `nuc`. Template release v0.20.0 then
  carries every change of the template's files, its `minimum` at 0.16.14.
- **`nuc remap`**, one successor ADR (decisions 5 and 9).
  - A map line of an ADR identifier or clause whose new identifier has no file in the tree moves
    nothing, in any file. Its citations are listed as left, and the run exits 2, as for `-`.
  - A criterion has no file, so a line of a criterion moves as before.
  - A map line may name a section of an ADR without a number, with `-` as its successor. The form
    is a working choice of ticket 01, such as `NUC-hooks-run-nuc#latitude -`. Its citations stay
    and are listed as left.
  - Where a line moves a whole ADR, each citation of a section of it without a number is listed on
    the standard error, for the session to read. It still moves, and the exit does not change.
  - Without `--check`, a closing line on the standard error says how many citations moved in how
    many files, or that nothing moved. The paths on stdout keep their bytes.
  - These are further differences from the script, which the ADR lists.
- **`docs/adr-refs`**, one successor ADR (decision 6). A reference followed by ` of
  hivevm/nuc-tools` passes in every file the rule reads, with or without a clause. Every other
  reference decides as before. The explain text and `decides` name the successor.
- **`nuc sense review-binding`**, one successor ADR (decision 2). A commit passes the list of mixed
  commits where its message holds a line `ADR map:` alone. It also passes where each ADR text it
  changes is a file of the base, `docs/adr/NUC-*.md`. Every other line keeps its bytes.
- **`nuc upgrade`**, one successor ADR (decisions 1, 7, and 8).
  - The message of a `both` judgment names a `git merge-file` command that merges the project's
    file with the new release's, the old release's as its base. Ticket 01 names the command's form,
    and ticket 05 verifies it against the git of the Dev Container.
  - A reference `hivevm/nuc-tools@<sha> # v<version>` of a workflow whose version is below the
    `minimum` the plan leaves in `nuc.toml` is a judgment at its `file:line`. It is read only
    where the tree holds `.github/`, as the host adapter's part (NUC-host-is-an-adapter).
  - A file kept for an own script that sources it, where a check table the plan drops named it, is
    a judgment of a new reason, such as `unlinted`.
  - Each line of a file that neither release holds, which names a path the release deletes, is a
    judgment of a new rule, such as `upgrade/path:named`. A line of an accepted project ADR is
    listed apart and says that the ADR changes only by a successor. The base, the hooks the blob
    list pins, and the files the plan deletes are not read.
  - The new keys join the key list beside the contract test, and `nuc explain` explains them.
- **The known releases.** v0.20.0 joins them in 0.16.14, read from the template's `main` after the
  cut and before the tag. Its list stays v0.17.0's unless the cut changed a check, which ticket 09
  verifies.
- **Template release v0.20.0**, cut by pull requests against hivevm/nuc that the maintainer merges
  and tags (OPS-nuc-tools-governs-the-template, OPS-template-cuts-its-releases).
  - The skill `propose-adr` says when an ADR whose list its review completes is accepted (#204). It
    drops the sentence that `nuc remap` reads no file under `docs/adr/`, which
    API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves) names as a follow-up.
  - NUC-template-learns-from-projects names OPS-template-findings-get-answered as the home of its
    removed clause. That is the template's correction in place (OPS-template-corrects-in-place), in
    a commit of ADRs only, with its lines of the budget list (#220).
  - Section 7 of the `normalize` skill describes the pass of decision 2 and points to its ADR. It
    names the rebuild of decision 3, and `nuc remap` for the move of step 5.
  - `CONTRIBUTING.md` loses the step of the template's own correction (#218). This repository's
    `CONTRIBUTING.md` takes it at the take-up.
  - After the release of 0.16.14, a template pin pull request sets `minimum = "0.16.14"` in
    `nuc.toml` and locks the Feature at 0.16.14.
  - The notes name the Action pin in the step that updates `nuc`, and the form
    `OPS-<slug> §n of hivevm/nuc-tools` for a citation by hand. They name the stale comment of
    hivevm/nuc#214 as hand work. They carry the corrected map of
    v0.19.0 for a project that takes up both: the home of #220 and the marked *Latitude* of #216.
  - The maintainer is asked before the cut whether the pace resumes
    (OPS-template-pace-suspended-until-asked §3).
- **The take-up here.** After the tag, this repository takes up v0.20.0 by section 7 of the
  `normalize` skill, on nuc 0.16.14, which it pins since the release chain.
- **Branch and merges.** The plan lands through its own pull request first. Tickets 02 to 07 and
  09 gather one at a time on `feat/nuc-0-16-14`, one pull request, which the maintainer merges.
  Ticket 08 opens the cut against hivevm/nuc in between. Tickets 10 to 12 follow in their order.

## Testing decisions

- The seams are the existing ones. New cases copy their neighbours. The seams are:
  - the contract tests of `nuc remap` and of `nuc upgrade`, and the table tests of `nuc upgrade`;
  - the tests of `docs/adr-refs` in the check suite;
  - the unit tests of the review-binding sensor;
  - the key list beside the contract test, and the test of the known releases.
- Each changed case is a regression test that fails before its change. The cases that must stay,
  the cases of `test-remap.sh` among them, stay byte for byte.
- The copied tables gain no case, since no bash check changes. Where the pass of `docs/adr-refs`
  moves a case of them, the successor lists it (Q-2).
- Each finding gets the test its issue describes, on a fixture of its own: the link outside
  `docs/adr/` (#219), the reversed *Latitude* (#216), the script's comment (#221), the take-up
  commit (#215), the Action pin two patches below (#213), the kept library (#214), and the script
  header that names a deleted path (#222).
- A trial take-up proves the template's changes, as step 5 of *Cutting a template release* asks.
  It follows the draft notes with nuc 0.16.14, in a clone of a derived project on v0.19.0.

## Out of scope

- A three-way merge by `nuc upgrade` itself, and `upgrade/file:conflict`. They stay a later
  candidate (decision 1).
- A command of `nuc` that installs itself into the running container (decision 3).
- A gate check on the Action pin (decision 7).
- Code for the stale comment above the dropped tables of hivevm/nuc#214, hand work by decision 8.
- Writing a qualified citation by `nuc remap`, where the map names a home outside the tree. The
  hand writes it (decision 5).
- The row of OPS-nuc-tools-governs-the-template that names the superseded home of the reading
  clause. It moves at the next normalization of this record, with the other texts its ticket lists.
- The open tickets of the design revisions of 2026-12-29 to 2026-12-31.
- The design revision of this spec.

## ADR impact

Binding:

- API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves),
  API-upgrade-drops-unchanged-template-tables (now API-upgrade-names-what-it-leaves),
  API-adrs-moved-whole-stay-named (now API-adr-refs-reads-qualified-homes),
  API-review-binding-passes-adr-removal (now API-review-binding-passes-take-ups), and
  API-sensors-ported-settings-read-inside (now API-sensors-ported-pass-take-ups);
- API-command-line-explains-clauses, API-floor-at-v0-16-0, API-gate-runs-lists-per-release,
  API-tree-without-adapter-reports-nothing, ARCH-rules-hooks-plans-with-findings, and
  API-toml-minimum-rules-workflows;
- OPS-nuc-minor-names-its-floor, OPS-release-tag-on-pinned-commit,
  OPS-nuc-tools-governs-the-template, OPS-template-cuts-its-releases,
  OPS-template-corrects-in-place, OPS-template-pace-suspended-until-asked,
  OPS-template-rule-text-is-budgeted, and OPS-template-findings-get-answered;
- DEV-own-clauses-change-by-supersession, DEV-one-agent-one-ticket, and
  DEV-checks-change-here-against-copies;
- of the template's: NUC-decisions-are-proposed-then-accepted §4 and §6,
  NUC-adrs-are-named-by-category §6, NUC-base-is-fixed, NUC-host-is-an-adapter,
  NUC-procedures-are-skills §3, and NUC-releases-are-semver-tags §6.

A change of a clause of an ADR of this repository is a supersession that restates the old ADR
whole (DEV-own-clauses-change-by-supersession). Five successors are due, one per ADR, each
bundling all of its changes. Ticket 01 drafts them through `propose-adr`, under working titles:

- API-remap-lists-what-it-leaves supersedes API-remap-moves-accepted-citations. It changes
  these clauses:
  - clause 3, for the section line;
  - clause 4, for no move without a home, in every file;
  - clause 5, for the listed sections and the closing line;
  - clause 6, for the exit on a missing home;
  - clause 8, for the new differences from the script.
- API-adr-refs-reads-qualified-homes supersedes API-adrs-moved-whole-stay-named. It keeps the
  pass of an ADR moved whole and adds the pass of a qualified reference. So it changes clause 3,
  whose last bullet holds every other reference as before, and clause 5.
- API-review-binding-passes-take-ups supersedes API-review-binding-passes-adr-removal. It keeps
  the pass of a removal and adds the pass of a take-up. So it changes clause 4, the report, and its
  *Out of scope*. It sets aside no item of another ADR (DEV-own-clauses-change-by-supersession,
  the maintainer's ruling of 2026-12-31).
- API-sensors-ported-pass-take-ups supersedes API-sensors-ported-settings-read-inside. Its item
  *Standard output* names the report of `review-binding` for each commit the successor above
  passes. API-release-notes-sum-the-budget stands until the next normalization.
- API-upgrade-names-what-it-leaves supersedes API-upgrade-drops-unchanged-template-tables. It
  changes the items *Output* (the `both` message, the new reason, the two new rules), *Sourced
  files*, and its *Out of scope*. It adds an item on the Action pin.

The acceptance of the remap successor moves Q-12's citation of
API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves). The specification is the
human's, so ticket 07 drafts that commit for the human (NUC-documents-are-fixed §2). The template's
changes need no ADR of this repository. The sentence in NUC-template-learns-from-projects is the
template's correction in place.
