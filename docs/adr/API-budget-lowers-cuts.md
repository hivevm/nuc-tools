# API-budget-lowers-cuts: `nuc budget --lower` lowers each line of `docs/budget.txt` whose item now counts fewer words, deletes each line of an item that is gone, never raises or adds a line, and names each rise as a finding

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc budget` command and its option `--lower`, its source in the shell and in the core, its arguments, output, and exit codes, the keys `budget/run:<reason>` of its refusals, and the bytes it writes to `docs/budget.txt`

## Context

NUC-rule-text-is-budgeted makes the budget a ratchet. Its clause 1 holds each item of the
template's rule text to the count its line in `docs/budget.txt` records. Its clause 3 has a change
that lowers a count lower its line in the same change. Its clause 2 makes the list the template's.
The rules `budget/list` and `budget/size` of `nuc` hold the list. `budget/size` fails a count
above its line with `over` and one below it with `under`.

Issue #236, point 1, counts the cost. Since the rule landed, 70 of 258 commits of the template
changed the list, 36 of them to lower a line. At least three commits were red on their own, where
the text and its line landed in different commits. A cut decides nothing a human has to decide,
but a session writes its line by hand. The issue asks for a way for `nuc` to write the lowered
lines itself, such as `nuc budget --lower`, that touches no line that would rise. It needs no ADR
of the template first: the ratchet keeps each cut, as clause 1 asks.

API-budget-counts-adrs-in-force decides what counts as an item. A `NUC-` ADR that is superseded or
rejected is no item. `budget/list` fails its line in the template with `gone`, as it fails the line
of a deleted file.

API-nuc-blobs-writes-lists is the precedent of a command that writes a file of the tree. It writes
through no symbolic link, into a file beside the list, and renames it over the list. It writes
nothing when it refuses.

API-command-line-explains-clauses is the contract of the command line. Its clause 3 puts each
finding on the standard output and nothing else there. Its clause 7 holds every command to the exit
codes 0, 1, and 2. The maintainer chose on 2026-12-28 a new ADR for the command, under that
contract, as for `nuc blobs`. The contract takes the command up at the next normalization.

## Decision

We will have `nuc budget --lower` lower each line of `docs/budget.txt` whose item counts fewer
words than its line records, and never raise a line.

1. **The arguments.** `nuc budget` takes `--lower` once and no other argument and no option. It
   works on the repository of the current directory, as `nuc blobs` does.
2. **The tree.** `nuc budget --lower` reads the README and `nuc.toml` as `nuc check` reads them,
   and refuses where `nuc check` refuses.
   - A tree the floor refuses is refused with `[budget/run:floor]` (API-floor-at-v0-16-0 §1).
   - A tree whose README places it nowhere is refused as API-floor-at-v0-16-0 §5 decides, with
     `[budget/run:release]`.
   - A refusal of `nuc.toml` ends in its key `[config/toml:<reason>]`.
   - The command does not ask whether `nuc.toml` turns `budget/size` on.
3. **The template alone.** A tree without `TEMPLATE-SETUP.md` is a derived project. The command
   must refuse it with `[budget/run:template]`. The list is the template's
   (NUC-rule-text-is-budgeted §2).
4. **The count.** The command must count each item exactly as `budget/size` counts it. It reads an
   item as `budget/list` and `budget/size` read it, and counts a `NUC-` ADR only while its status
   reads neither superseded nor rejected (API-budget-counts-adrs-in-force §2).
5. **A cut.** A line whose item counts fewer words than the line records falls to the new count.
   The command writes the count in decimal.
6. **A gone line.** A line of an item that is gone is deleted, as a cut to 0.
   - An item is gone where its file or directory is deleted.
   - It is gone where its `NUC-` ADR is superseded or rejected.
   - These are the lines `budget/list` fails with `gone`.
7. **A rise.** The command must never raise a line.
   - A line whose item counts more words than the line records stays as it is.
   - The command prints a finding for it on the standard output. The finding has the form and the
     key `[budget/size:over]` that `budget/size` gives it.
   - An item without a line is a rise as well. The command must not add its line. It prints the
     finding `budget/list` gives it, with the key `[budget/list:missing]`.
8. **Lines left as they are.** The command must leave these lines byte for byte:
   - a line that is no `<count> <item>`, which `budget/list` fails as malformed;
   - each line of an item that two or more lines name;
   - a line whose count has a leading zero, which the bash read as octal.

   The command reports no finding for such a line, and the line does not move its exit code.
   `nuc check` reports it as before. Every other byte of the list stays too: comments, blank lines,
   the order, and the line ends.
9. **The write.** The command writes the list whole, or not at all.
   - It writes into a file beside the list and renames that file over the list, as `nuc blobs`
     does.
   - It writes through no symbolic link: it refuses a list, or a directory above it, that is one.
   - Where the list is already right, it writes nothing.
   - It spawns git alone and executes no content of the repository
     (SEC-gate-jobs-split-declared-checks §1).
10. **Output and exit codes.** The standard output carries the findings of clause 7 and nothing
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

- the ratchet itself, its items, and its rises, which NUC-rule-text-is-budgeted decides;
- what counts as an item, which API-budget-counts-adrs-in-force decides;
- a sum of the rises for the hand-off, which #236 leaves to the template;
- a derived project's list, which the command refuses;
- a fix of a malformed or a duplicate line, which stays the author's.

## Latitude

None.

## Alternatives considered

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
- **A successor of API-command-line-and-claim-exits with the command in it** — one contract for
  every command. But its clauses would all be copied for one command. The maintainer left it to the
  next normalization, as for `nuc blobs`.

## Sources / Prior art

- hivevm/nuc-tools#236, point 1, with its counts over hivevm/nuc `main` at 6e47a52.
- The maintainer's answers of 2026-12-28 on the ADRs of 0.16.2.
- `src/budget.rs`, `src/rules/budget_size.rs`, and `src/rules/budget_list.rs` as they stand on
  2026-12-28: how the list is read and an item counted.
- `src/shell/blobs.rs` as it stands on 2026-12-28: the write through a file beside the list.
- Baseline files of static analysers, which a tool rewrites after the debt falls.

## Consequences

- Positive: a cut lowers its line by one command, in the commit of the cut, and no session counts
  words by hand.
- Positive: the ratchet stays: a rise is never written, and the command names it for the hand-off.
- Negative: `nuc` gains another command that writes the tree, which the tests hold to Q-7 and Q-8.
- Negative: a session can run the command over an unseen cut. Only the review of the list's diff
  sees which text fell.
- Follow-ups: the contract of the command line taking up `nuc budget` at the next normalization.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-budget-lowers-cuts`. Its tests check:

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
