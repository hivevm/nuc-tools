# API-budget-silent-on-derived-trees: The budget rules report nothing on a derived tree and count a `NUC-` ADR only while it is in force, and `nuc budget --lower` lowers or deletes each line of the template's `docs/budget.txt` whose item fell, never raises or adds one, and names each rise as a finding

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the rules `budget/list` and `budget/size` in `src/rules/budget_list.rs` and `src/rules/budget_size.rs` on a tree held to the list `nuc` carries, the template's and a derived project's, what they count as an item of the rule text, the shell's reading of the list and its items for them in `src/shell/tree.rs` and `src/shell/mod.rs`, their reasons and `nuc explain` texts, the cases of `tests/tables.cases` they move, the `nuc budget` command and its option `--lower`, its source in the shell and in the core, `src/shell/budget.rs` and `src/budget.rs`, its arguments, output, and exit codes, the keys `budget/run:<reason>` of its refusals, and the bytes it writes to `docs/budget.txt`
- **Supersedes:** [API-budget-counts-and-lowers](API-budget-counts-and-lowers.md)

## Context

API-budget-counts-and-lowers decides the budget rules and `nuc budget --lower`. Its clauses 1 to 6
decide on every tree `nuc` decides. A superseded or rejected `NUC-` ADR is no item there. Its
clauses 7 to 16 decide the command, which refuses a derived project. This ADR restates all
sixteen clauses, its Out of scope, and its Enforcement. It changes what a derived tree gets, and
names the home of the ratchet. It adds the texts on both kinds of tree and the moved copied case.

That ADR had two causes. The template's ADR that kept the checks in bash, the bash ADR, was
superseded in v0.16.0 and deleted in v0.17.0. Its line in the list was then a citation that
`docs/adr-refs` fails (nuc-tools#229, point 2). So a superseded or rejected ADR is no item. And
sessions wrote each lowered line by hand, at least three commits red on their own
(hivevm/nuc-tools#236, point 1). So `nuc budget --lower` writes the cuts, and never a rise.

The rules hold a ratchet on the template's rule text. OPS-template-rule-text-is-budgeted takes up
that ratchet from NUC-rule-text-is-budgeted, in five clauses. Its clause 2 keeps the list on the
template's tree. Its Out of scope leaves the derived tree to an ADR of this repository. This is
that ADR.

On a tree without `TEMPLATE-SETUP.md`, a derived project, the rules decide today:

- `budget/list` fails a missing list with `absent`, and a line that is no `<count> <item>` with
  `malformed`;
- `budget/size` counts `AGENTS.md` and each `NUC-` ADR in force that a line names
  (API-check-lists-hold-every-gate §4). It fails a count above its line with `over`.

The list there is the template's, which a take-up replaces. The project does not edit the text it
counts. The governance of the template moves to this repository
(OPS-nuc-tools-governs-the-template). A derived project's sessions then read none of the ratchet.
A finding of the budget rules asks them to keep counts of text they do not own.

The maintainer decided on 2026-12-31 that a derived tree gets no budget finding at all. That holds
for a missing list and for a malformed line too. The template's tree keeps every finding. Growth
of a derived project's rule text is measured by Q-13, through `nuc sense rule-load`. The list
itself is to leave derived projects with the take-up of v0.19.0, which ticket 09 plans.

On a derived tree this departs from NUC-rule-text-is-budgeted §1 as the tree reads it. This ADR wins
for `nuc` (DEV-checks-change-here-against-copies §3). The cut of ticket 09 moves that clause to its
`OPS-` home.

The change turns findings into passes and refusals into passes, never the reverse. A green tree
stays green (Q-6). It decides otherwise than the last bash, so it needs an ADR of this repository
first and names the cases it moves (DEV-checks-change-here-against-copies §2). The copied tables
record the bash (Q-2), and `tests/tables.cases` lists each case that disagrees
(TEST-copied-tables-record-the-bash §4). Two cases of the copy `check-budget` hold a derived tree:

- `a project's own skill and ADR are not counted, and a removed skill's line passes` passes under
  the bash and passes here. It stays as it is;
- `a listed item that grew fails in a project too` fails under the bash with `budget/size:over`.
  It passes here, and so moves.

`nuc budget --lower` refuses a derived tree with `[budget/run:template]`. On that tree nothing is
counted, so the command has no count to lower a line to. It keeps refusing, with the same key.

API-check-lists-hold-every-gate §4, bullets 1 to 3, decides the derived tree too:

- the findings and their keys stay;
- `scripts/budget.txt` alone gives `budget/list` with `absent`;
- `budget/size` counts only the base, and `budget/list` holds the form of the list.

Its Enforcement asks a unit test that a skill's line is skipped there and a base line counts. This
ADR decides otherwise for both rules. API-check-lists-hold-all-gates restates that clause without
the derived tree. The two ADRs are accepted together.

The plan is `docs/plan/template-governance/`, ticket 06.

## Decision

We will have the budget rules report nothing on a derived tree, and count a `NUC-` ADR only while in
force. `nuc budget --lower` lowers lines, never raising them.

1. **The rules.** The rules are `budget/list` and `budget/size`. Clauses 2 to 8 decide on every
   tree `nuc` decides. Clauses 4 and 7 decide from `nuc` 0.16.10 on.
2. **The item.** A `NUC-` ADR is an item while its status line reads neither superseded nor
   rejected. `AGENTS.md` and the skills stay items as before.
3. **The template's tree.** A tree with `TEMPLATE-SETUP.md` is the template's. There both rules
   keep every finding, its key, and its bytes as before. They decide NUC-rule-text-is-budgeted §1
   and its home OPS-template-rule-text-is-budgeted §1 there. Their messages cite the ADR as
   API-citations-follow-the-clause-home §6 decides. A project in its setup still has the file, and
   both rules read it as the template's tree until the setup removes it.
4. **A derived tree.** A tree without `TEMPLATE-SETUP.md` is a derived project.
   - `budget/list` reports no finding there: no `absent`, no `malformed`, no `gone`, no `missing`.
   - `budget/size` counts no item there, and reports no finding.
   - The shell reads neither the list nor an item for the two rules there. So neither rule refuses
     a derived tree, one whose list holds a NUL byte or whose item links outside the repository
     among them.
   - A refusal of another rule that reads the same file stays as that rule decides.
5. **`budget/list`.** On the template's tree, the list needs no line of an ADR that is no item. A
   line that names one fails with `gone`, as a line of a deleted file does.
6. **`budget/size`.** On the template's tree, a line that names an ADR that is no item is not
   counted.
7. **The texts.** Each rule's `nuc explain` text says that a superseded or rejected ADR is no item.
   It says what the rule decides on each kind of tree: every finding on the template's, none on a
   derived project's.
8. **The copied cases.** Each case of `tests/tables.cases` that clauses 2 to 6 move is listed as
   decided by this ADR, with its cause.
   - The case `a listed item that grew fails in a project too` of `check-budget` moves from a
     failure with `budget/size:over` to a pass. Its entry names the rule `budget/size`. Its cause
     is that a derived tree counts no item.
   - The case `a project's own skill and ADR are not counted, and a removed skill's line passes`
     passes as before and keeps its entry.
   - No other case of the copies moves.
9. **The arguments.** `nuc budget` takes `--lower` once and no other argument and no option. It
   works on the repository of the current directory, as `nuc blobs` does.
10. **The tree.** `nuc budget --lower` reads the README and `nuc.toml` as `nuc check` reads them,
    and refuses where `nuc check` refuses.
    - A tree the floor refuses is refused with `[budget/run:floor]` (API-floor-at-v0-16-0 §1).
    - A tree whose README places it nowhere is refused as API-floor-at-v0-16-0 §5 decides, with
      `[budget/run:release]`.
    - A refusal of `nuc.toml` ends in its key `[config/toml:<reason>]`.
    - The command does not ask whether `nuc.toml` turns `budget/size` on.
11. **The template alone.** The command must refuse a derived tree with `[budget/run:template]`.
    The rules count nothing there (clause 4), so no count exists to lower a line to. The list is
    the template's, which a take-up replaces (OPS-template-rule-text-is-budgeted §2).
12. **The count.** The command must count each item exactly as `budget/size` counts it on the
    template's tree. It reads an item as the two rules read it there. It counts a `NUC-` ADR only
    while its status reads neither superseded nor rejected (clause 2).
13. **A cut.** A line whose item counts fewer words than the line records falls to the new count.
    The command writes the count in decimal.
14. **A gone line.** A line of an item that is gone is deleted, as a cut to 0.
    - An item is gone where its file or directory is deleted.
    - It is gone where its `NUC-` ADR is superseded or rejected.
    - These are the lines `budget/list` fails with `gone`.
15. **A rise.** The command must never raise a line.
    - A line whose item counts more words than the line records stays as it is.
    - The command prints a finding for it on the standard output. The finding has the form and the
      key `[budget/size:over]` that `budget/size` gives it.
    - An item without a line is a rise as well. The command must not add its line. It prints the
      finding `budget/list` gives it, with the key `[budget/list:missing]`.
16. **Lines left as they are.** The command must leave these lines byte for byte:
    - a line that is no `<count> <item>`, which `budget/list` fails as malformed;
    - each line of an item that two or more lines name;
    - a line whose count has a leading zero, which the bash read as octal.

    The command reports no finding for such a line, and the line does not move its exit code.
    `nuc check` reports it as before. Every other byte of the list stays too: comments, blank lines,
    the order, and the line ends.
17. **The write.** The command writes the list whole, or not at all.
    - It writes into a file beside the list and renames that file over the list, as `nuc blobs`
      does.
    - It writes through no symbolic link: it refuses a list, or a directory above it, that is one.
    - Where the list is already right, it writes nothing.
    - It spawns git alone and executes no content of the repository
      (SEC-gate-jobs-split-declared-checks §1).
18. **Output and exit codes.** The standard output carries the findings of clause 15 and nothing
    else.
    - On the standard error the command names the list, the lines it lowered and deleted, and
      whether the list changed.
    - It exits 0 when no rise is left, whether it wrote the list or not.
    - It exits 1 when a rise is left. It writes the cuts all the same.
    - It exits 2 when it cannot decide, and then writes nothing. Each refusal of its own ends in
      `[budget/run:<reason>]`:
      - `usage`: no argument, another argument, or `--lower` twice;
      - `floor`: a tree the floor refuses;
      - `release`: a tree without a README, or whose README names no release;
      - `template`: a tree without `TEMPLATE-SETUP.md`;
      - `missing`: no `docs/budget.txt`, or one that is no file of its own, a symbolic link among
        them;
      - `unreadable`: a list or an item that cannot be read, or a list with a NUL byte;
      - `unwritable`: a write or a rename that fails.
    - A reason of `budget/run` is as stable as the reason of a finding
      (API-command-line-explains-clauses §6).

**Out of scope:**

- what `docs/adr-refs` reads, which stays as it is;
- the budget's limits and the counting of words, which stay as they are;
- the ratchet itself, its items, and its rises, which OPS-template-rule-text-is-budgeted decides;
- a sum of the rises, for the hand-off or for the release notes, which
  OPS-template-rule-text-is-budgeted §3 and §5 ask;
- a derived project's list, which the command refuses;
- the list itself, which is to leave derived projects with the take-up of v0.19.0, which ticket 09
  plans;
- the growth of a derived project's rule text, which Q-13 measures through `nuc sense rule-load`;
- the review-binding sensor's reading of the list, which stays as it is;
- a fix of a malformed or a duplicate line, which stays the author's.

## Latitude

None.

## Alternatives considered

- **Keep `absent` on a derived tree** — a project without a list is told it lacks one. But the
  list is the template's, and v0.19.0 takes it from derived projects. The finding would then fail
  every such tree.
- **Keep `malformed` on a derived tree** — the form of a list a project carries stays checked. But
  the project does not edit the list, and a line nobody counts holds no budget. The maintainer chose
  silence for every finding.
- **Count only the base on a derived tree**, as API-check-lists-hold-every-gate §4 does. The base is
  the template's in every project. But the project does not own that text, and a take-up asks it to
  keep counts it does not cut.
- **Lower lines on a derived tree too** — one command on every tree. But no item is counted there,
  so a cut has no count to fall to.
- **Leave the budget rules out of a derived project's `nuc.toml`** — no change in `nuc`. But each
  project has to edit its configuration. A tree whose `AGENTS.md` or listed ADR grew stays red until
  it does.
- **Name the bash ADR by its identifier** — what an earlier ADR did. It did not stand: v0.17.0
  deletes that ADR's file, and from then on `docs/adr-refs` fails each mention of its identifier as
  `unmatched`.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But API-budget-counts-and-lowers named the bash ADR as what `nuc` reads. The moved text
  would say what `nuc` does not do.
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **`docs/adr-refs` leaves `docs/budget.txt` unread** — the other form #229 asked. The line of a
  superseded ADR would stay and pass. But the budget would go on counting text no session reads as a
  rule. And a rule would read one file of the tree less than every other.
- **A comment on the line that names the successor** — it keeps the line. But `docs/adr-refs` reads
  a comment as prose too, and the list's format would widen for one case.
- **`linguist-generated` on the list**, the template's way out. It works, but it says a tool writes
  a file that no tool writes, and every rule that honours the attribute leaves the list out.
- **A fix mode of `budget/size`, such as `nuc check --fix`** — the other form #236 names. But
  `nuc check` writes nothing, and a fix mode of one rule would open fix modes for every rule.
- **Write every line to its count, rises included** — one command for every change. But a rise is
  the human's to accept (OPS-template-rule-text-is-budgeted §3). A written rise passes unseen in a
  diff of counts.
- **Add the line of a new item** — the list would pass `budget/list` at once. But a new item is a
  rise from 0, which the human accepts.
- **Leave a gone line, and lower only lines of items the tree has** — the command would touch fewer
  lines. But `budget/list` fails the gone line, so a session would still delete it by hand.
- **Rewrite a malformed or a duplicate line** — the list would heal. But the command cannot tell
  which of two lines the author meant. And `nuc check` still reports each malformed line and each
  duplicate whose count is off.
- **Rewrite a count with a leading zero in decimal** — the line would read as the author meant.
  But `budget/size` reads it as the bash's arithmetic does, and the command cannot know which count
  the author meant.
- **The command in the contract of the command line** — one contract for every command. But that
  ADR, now API-command-line-explains-clauses, would be copied whole for one command. The maintainer
  chose an ADR of its own, as for `nuc blobs`.

## Sources / Prior art

- The maintainer's answers of 2026-12-31 on ticket 06 of `docs/plan/template-governance/`.
- hivevm/nuc-tools#300, the table of what is self-management.
- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- nuc-tools#229, point 2.
- hivevm/nuc-tools#236, point 1, with its counts over hivevm/nuc `main` at 6e47a52.
- The maintainer's answers of 2026-12-28 on the ADRs of 0.16.2.
- `src/budget.rs`, `src/rules/budget_size.rs`, `src/rules/budget_list.rs`, `src/shell/budget.rs`,
  and `src/shell/tree.rs` as they stand on 2026-12-31: how the list is read and an item counted.
- `tests/tables/check-budget.txt` as it stands on 2026-12-31: its two cases of a derived tree.
- `src/shell/blobs.rs` as it stands on 2026-12-28: the write through a file beside the list.
- Baseline files of static analysers, which a tool rewrites after the debt falls.

## Consequences

- Positive: a derived project's sessions get no finding on text they do not own. Its tree passes the
  budget rules with or without a list.
- Positive: the take-up of v0.19.0 drops the list from derived projects, and no finding follows.
- Positive: the template's tree keeps every finding, so the ratchet still holds where text grows.
- Positive: a cut lowers its line by one command, in the commit of the cut, and no session counts
  words by hand.
- Positive: the ratchet stays: a rise is never written, and the command names it for the hand-off.
- Negative / trade-offs: a derived project that changed a skill or a `NUC-` ADR of the template
  is no longer told so by the budget. Only `nuc sense rule-load` shows the growth.
- Negative / trade-offs: a malformed list on a derived tree passes unseen.
- Negative / trade-offs: `nuc` keeps a command that writes the tree, which the tests hold to Q-7
  and Q-8.
- Negative / trade-offs: a session can run the command over an unseen cut. Only the review of the
  list's diff sees which text fell.
- Follow-ups: whether the contract of the command line takes up `nuc budget`. The budget clause of
  the check-lists ADR is restated without the derived tree by API-check-lists-hold-all-gates. The
  two ADRs are accepted together.

## Enforcement

The unit tests of the rules cite this ADR with `Verifies: API-budget-silent-on-derived-trees`:

- a template tree whose superseded `NUC-` ADR has no line: `budget/list` passes;
- the same tree with that line: `budget/list` fails with `gone`;
- an ADR in force without its line in the template: `budget/list` fails as before;
- a derived tree without a list, and one with a malformed line: `budget/list` reports nothing. The
  derived halves of `the_template_names_each_item_and_each_line_an_item` and
  `a_moved_list_is_read_and_named_at_docs_budget_txt` in `src/rules/budget_list.rs` change so;
- a derived tree whose listed item rose, or fell: `budget/size` reports nothing. The derived half of
  `a_line_of_an_adr_that_is_no_item_is_not_counted` in `src/rules/budget_size.rs` changes so.
  `a_project_held_to_the_list_counts_only_the_base` is renamed or split for its derived half;
- a project in its setup is read as the template's tree. The pins
  `a_project_in_its_setup_counts_every_line` and `a_project_in_its_setup_is_read_as_the_template`
  stay as they are.

`tests/check.rs` must cite this ADR with `Verifies: API-budget-silent-on-derived-trees`. Its tests
check:

- that `nuc explain budget/list` and `nuc explain budget/size` each name both kinds of tree;
- that a derived tree without a list, with a malformed line, and with a line that rose exits 0,
  with nothing on the standard output;
- that `a_tree_of_v0_15_0_without_the_runner_reads_what_takes_the_scripts_place` pins the read at
  `docs/budget.txt` on the template's tree, since its derived tree now passes;
- that the tests of the counting on a derived tree, `budget-bytes`, `budget-skill`, and
  `budget-linked-skill`, pin their counts and refusals on the template's tree. On the derived tree
  each exits 0;
- that `budget_reports_a_line_that_names_no_item_in_the_template_alone` passes as before.

`tests/tables.rs` runs the copy `check-budget`. It fails until `tests/tables.cases` lists the moved
case of clause 8 as decided by this ADR, since that case no longer agrees.

`tests/contract.rs` must cite this ADR with `Verifies: API-budget-silent-on-derived-trees`. Its
tests check:

- that after a cut of a `NUC-` ADR the command exits 0, its line falls to the new count, and
  `budget/size` passes;
- that with a rise and a cut, only the cut's line moves. The rise is a finding
  `[budget/size:over]` on the standard output, and the command exits 1;
- that an item without a line gets no line, and is a finding `[budget/list:missing]`;
- that the line of a deleted item and of a superseded `NUC-` ADR is deleted;
- that a malformed line, a duplicate line, and a count with a leading zero stay byte for byte, and
  so do comments and blank lines;
- that each refusal exits 2 with its key and leaves the list as it was. A tree without
  `TEMPLATE-SETUP.md` and a list that is a symbolic link are among them.

At the acceptance, each marker `Verifies: API-budget-counts-and-lowers` moves to this ADR.

The core's writer has unit tests on bytes as values. `tests/functional_core.rs` lists the shell
function that writes in `tests/functional_core.writers`.

The release notes of `nuc` 0.16.10 name this ADR and the rules `budget/list` and `budget/size`
(DEV-checks-change-here-against-copies §4). The review holds them.
