# API-budget-counts-and-lowers: The budget rules count a `NUC-` ADR only while it is in force, and `nuc budget --lower` lowers or deletes each line of `docs/budget.txt` whose item fell, never raises or adds one, and names each rise as a finding

- **Status:** ⚪ superseded by API-budget-silent-on-derived-trees
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rules `budget/list` and `budget/size` on a tree held to the list `nuc` carries, what they count as an item of the rule text, their reasons and `nuc explain` texts, the cases of `tests/tables.cases` they move, the `nuc budget` command and its option `--lower`, its source in the shell and in the core, its arguments, output, and exit codes, the keys `budget/run:<reason>` of its refusals, and the bytes it writes to `docs/budget.txt`

## Context

NUC-rule-text-is-budgeted makes the budget a ratchet. Its clause 1 holds each item of the
template's rule text to the count its line in `docs/budget.txt` records. Its clause 3 has a change
that lowers a count lower its line in the same change. Its clause 2 makes the list the template's.

The list holds one line `<count> <item>` per item of the template's rule text: `AGENTS.md`, each
skill, and the Decision and Enforcement of each `NUC-` ADR. In the template, where
`TEMPLATE-SETUP.md` is a file, `budget/list` asks a line of each item and fails a line that names
none. `budget/size` holds each line to the count of words of its item. It fails a count above its
line with `over` and one below it with `under`.

Template release v0.16.0 supersedes the template's ADR that kept the checks in bash, the bash ADR,
by NUC-checks-run-by-nuc. Its line in `docs/budget.txt` was then a citation of a superseded ADR,
which `docs/adr-refs` fails with `inactive`. A comment beside the line that names the successor is
refused as malformed. The template marked the file `linguist-generated` as a way out, though no
tool writes it (nuc-tools#229, point 2). Template release v0.17.0 deletes the file of the bash ADR.

A superseded ADR is no rule
([NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md)), and a session does not
read it as one. So it costs no budget. A change of what a check decides is this repository's to
make (DEV-checks-change-here-against-copies §2).

Issue #236, point 1, counts the cost of the list. Of 258 commits of the template since the rule
landed, 70 changed the list, 36 of them to lower a line. At least three commits were red on their
own, where the text and its line landed in different commits. A cut decides nothing a human has to
decide, but a session wrote its line by hand. The issue asks for a way for `nuc` to write the
lowered lines itself, such as `nuc budget --lower`, that touches no line that would rise. It needs
no ADR of the template first: the ratchet keeps each cut, as clause 1 of the base asks.

API-blob-lists-written-and-pinned is the precedent of a command that writes a file of the tree. It
writes through no symbolic link, into a file beside the list, and renames it over the list. It
writes nothing when it refuses.

API-command-line-explains-clauses is the contract of the command line. Its clause 3 puts each
finding on the standard output and nothing else there. Its clause 7 holds every command to the exit
codes 0, 1, and 2. The maintainer chose on 2026-12-28 an ADR of its own for the command, under that
contract, as for `nuc blobs`.

## Decision

We will have the budget rules count a `NUC-` ADR only while in force, and `nuc budget --lower`
lower lines, never raise them.

1. **The rules.** The rules are `budget/list` and `budget/size`. Clauses 1 to 6 decide on every
   tree `nuc` decides.
2. **The item.** A `NUC-` ADR is an item while its status line reads neither superseded nor
   rejected. `AGENTS.md` and the skills stay items as before.
3. **`budget/list`.** In the template, the list needs no line of an ADR that is no item. A line
   that names one fails with `gone`, as a line of a deleted file does. A derived project's line of
   such an ADR passes, as a line of an item the project lacks does.
4. **`budget/size`.** A line that names an ADR that is no item is not counted.
5. **The texts.** Each rule's `nuc explain` text says that a superseded or rejected ADR is no item.
6. **The copied cases.** Each case of `tests/tables.cases` that the change of clauses 2 to 4 moves
   is listed as decided by this ADR, with its cause.
7. **The arguments.** `nuc budget` takes `--lower` once and no other argument and no option. It
   works on the repository of the current directory, as `nuc blobs` does.
8. **The tree.** `nuc budget --lower` reads the README and `nuc.toml` as `nuc check` reads them,
   and refuses where `nuc check` refuses.
   - A tree the floor refuses is refused with `[budget/run:floor]` (API-floor-at-v0-16-0 §1).
   - A tree whose README places it nowhere is refused as API-floor-at-v0-16-0 §5 decides, with
     `[budget/run:release]`.
   - A refusal of `nuc.toml` ends in its key `[config/toml:<reason>]`.
   - The command does not ask whether `nuc.toml` turns `budget/size` on.
9. **The template alone.** A tree without `TEMPLATE-SETUP.md` is a derived project. The command
   must refuse it with `[budget/run:template]`. The list is the template's
   (NUC-rule-text-is-budgeted §2).
10. **The count.** The command must count each item exactly as `budget/size` counts it. It reads an
    item as `budget/list` and `budget/size` read it, and counts a `NUC-` ADR only while its status
    reads neither superseded nor rejected (clause 2).
11. **A cut.** A line whose item counts fewer words than the line records falls to the new count.
    The command writes the count in decimal.
12. **A gone line.** A line of an item that is gone is deleted, as a cut to 0.
    - An item is gone where its file or directory is deleted.
    - It is gone where its `NUC-` ADR is superseded or rejected.
    - These are the lines `budget/list` fails with `gone`.
13. **A rise.** The command must never raise a line.
    - A line whose item counts more words than the line records stays as it is.
    - The command prints a finding for it on the standard output. The finding has the form and the
      key `[budget/size:over]` that `budget/size` gives it.
    - An item without a line is a rise as well. The command must not add its line. It prints the
      finding `budget/list` gives it, with the key `[budget/list:missing]`.
14. **Lines left as they are.** The command must leave these lines byte for byte:
    - a line that is no `<count> <item>`, which `budget/list` fails as malformed;
    - each line of an item that two or more lines name;
    - a line whose count has a leading zero, which the bash read as octal.

    The command reports no finding for such a line, and the line does not move its exit code.
    `nuc check` reports it as before. Every other byte of the list stays too: comments, blank lines,
    the order, and the line ends.
15. **The write.** The command writes the list whole, or not at all.
    - It writes into a file beside the list and renames that file over the list, as `nuc blobs`
      does.
    - It writes through no symbolic link: it refuses a list, or a directory above it, that is one.
    - Where the list is already right, it writes nothing.
    - It spawns git alone and executes no content of the repository
      (SEC-gate-jobs-split-declared-checks §1).
16. **Output and exit codes.** The standard output carries the findings of clause 13 and nothing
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
- the ratchet itself, its items, and its rises, which NUC-rule-text-is-budgeted decides;
- a sum of the rises for the hand-off, which #236 leaves to the template;
- a derived project's list, which the command refuses;
- a fix of a malformed or a duplicate line, which stays the author's.

## Latitude

None.

## Alternatives considered

- **Name the bash ADR by its identifier** — what an earlier ADR did. It did not stand: v0.17.0
  deletes that ADR's file, and from then on `docs/adr-refs` fails each mention of its identifier as
  `unmatched`.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But this ADR names the bash ADR as what `nuc` reads, and the moved text would say what
  `nuc` does not do.
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **`docs/adr-refs` leaves `docs/budget.txt` unread** — the other form #229 asked. The line of a
  superseded ADR would stay and pass, but the budget would go on counting text no session reads as
  a rule, and a rule would read one file of the tree less than every other.
- **A comment on the line that names the successor** — it keeps the line, but `docs/adr-refs` reads
  a comment as prose too, and the list's format would widen for one case.
- **`linguist-generated` on the list**, the template's way out. It works, but it says a tool writes
  a file that no tool writes, and every rule that honours the attribute leaves the list out.
- **A fix mode of `budget/size`, such as `nuc check --fix`** — the other form #236 names. But
  `nuc check` writes nothing, and a fix mode of one rule would open fix modes for every rule.
- **Write every line to its count, rises included** — one command for every change. But a rise is
  the human's to accept (NUC-rule-text-is-budgeted §3), and a written rise passes unseen in a diff
  of counts.
- **Add the line of a new item** — the list would pass `budget/list` at once. But a new item is a
  rise from 0, which the human accepts.
- **Leave a gone line, and lower only lines of items the tree has** — the command would touch fewer
  lines. But `budget/list` fails the gone line, so a session would still delete it by hand.
- **Run in a derived project too** — the rules hold the base there. But the list there is the
  template's, which a take-up replaces (NUC-rule-text-is-budgeted §2).
- **Rewrite a malformed or a duplicate line** — the list would heal. But the command cannot tell
  which of two lines the author meant, and `nuc check` still reports each malformed line and each
  duplicate whose count is off.
- **Rewrite a count with a leading zero in decimal** — the line would read as the author meant.
  But `budget/size` reads it as the bash's arithmetic does, and the command cannot know which count
  the author meant.
- **The command in the contract of the command line** — one contract for every command. But that
  ADR, now API-command-line-explains-clauses, would be copied whole for one command. The maintainer
  chose an ADR of its own, as for `nuc blobs`.

## Sources / Prior art

- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- nuc-tools#229, point 2.
- hivevm/nuc-tools#236, point 1, with its counts over hivevm/nuc `main` at 6e47a52.
- The maintainer's answers of 2026-12-28 on the ADRs of 0.16.2.
- `src/budget.rs`, `src/rules/budget_size.rs`, and `src/rules/budget_list.rs` as they stand on
  2026-12-28: how the list is read and an item counted.
- `src/shell/blobs.rs` as it stands on 2026-12-28: the write through a file beside the list.
- Baseline files of static analysers, which a tool rewrites after the debt falls.

## Consequences

- Positive: the template drops the line of a superseded ADR and the `linguist-generated` line, and
  `docs/adr-refs` fails nothing in the list.
- Positive: a cut lowers its line by one command, in the commit of the cut, and no session counts
  words by hand.
- Positive: the ratchet stays: a rise is never written, and the command names it for the hand-off.
- Negative: a template tree of v0.16.0 that keeps the line of the bash ADR turns red under
  0.15.0, with `gone`. The release notes of 0.15.0 name the rules.
- Negative: `nuc` gains another command that writes the tree, which the tests hold to Q-7 and Q-8.
- Negative: a session can run the command over an unseen cut. Only the review of the list's diff
  sees which text fell.
- Follow-ups: whether the contract of the command line takes up `nuc budget`.

## Enforcement

The unit tests of the rules cite this ADR with `Verifies: API-budget-counts-and-lowers`:

- a template tree whose superseded `NUC-` ADR has no line: `budget/list` passes;
- the same tree with that line: `budget/list` fails with `gone`;
- a derived tree with that line: `budget/list` passes, and `budget/size` does not count it;
- an ADR in force without its line in the template: `budget/list` fails as before.

`tests/contract.rs` must cite this ADR with `Verifies: API-budget-counts-and-lowers`. Its tests
check:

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

The core's writer has unit tests on bytes as values. `tests/functional_core.rs` lists the shell
function that writes in `tests/functional_core.writers`.
