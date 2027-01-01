# API-adr-text-holds-accepted-text: A sensor of `nuc`'s own, `nuc sense adr-text`, reports each commit of a range that changes an accepted project ADR beyond its Status and Date lines, or adds a line that names another ADR by a status that moves, and fails under `--require`

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `adr-text` of `nuc sense` in `src/sense/` and its part in `src/shell/sense.rs`, its arguments, its report, its `--require`, its `decides`, and its explain text, and its tests

## Context

Outside a normalization, nobody may rewrite or delete an accepted project ADR. The flip of the
status changes the header line alone. NUC-decisions-are-proposed-then-accepted §5, §6 decide both.
No rule of `nuc` holds either. `docs/base-blobs`
holds the `NUC-` ADRs to the blobs of the release, but a project ADR has no blob to compare.

Issue #332 found two projects that wrote a check of their own for it:

- This repository's `scripts/check-adr-text.sh`, with its self-test and the fixture table
  `scripts/fixtures/check-adr-text.txt`. It has two parts.
  - The first fails a commit that changes a line of an accepted project ADR other than its
    Status and Date lines, or deletes it.
  - The second fails a commit that adds a line to a project ADR whose sentence names another ADR by
    a status that still moves, `proposed` or `accepted`. Once the ADR is accepted, that line can
    no longer change.
- hivevm/ocelli's `scripts/check-adr-text.sh`, with `scripts/lib/adr-text.sh`. It holds the first
  part in a form of its own.

Each reads a range of commits. A rule of `nuc check` reads the tree and takes no range
(ARCH-rules-hooks-plans-with-findings). A sensor reads a range, as `review-binding` and
`plain-rules` do, and `--require` is how a sensor enforces (API-command-line-explains-clauses).

API-sensors-join-by-own-adrs lets a sensor of `nuc`'s own join by an ADR of its own that names
it. This is such an ADR.

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`:

- the sensor ports this repository's check whole, both parts, so that this repository can delete
  the script;
- it fails nothing without `--require`;
- its cases are the fixture table of this repository's self-test;
- it takes no part of hivevm/ocelli's variant that this repository's check lacks, and the release
  notes say why.

## Decision

We will have `nuc sense adr-text` report each commit of a range that changes accepted project ADR
text or names another ADR's moving status, and fail under `--require`.

1. **The sensor.** `adr-text` is a sensor of `nuc`'s own, as API-sensors-join-by-own-adrs decides
   for one. It runs no bash and no script.
   - It reports on every tree `nuc` decides, from the floor on.
   - Its `decides` names NUC-decisions-are-proposed-then-accepted §5, §6, and this ADR.
   - `nuc explain adr-text` prints what it reads, what it reports, and what `--require` fails on.
2. **Arguments.** `nuc sense adr-text [--require] [base [head]]`.
   - `--require` stands before the base and the head, as for `plain-rules`.
   - The head defaults to `HEAD`.
   - The base defaults to the merge base of the head with `origin/main`, else with `main`. A base
     of zeros, which a push reports for a new branch, counts as none.
   - Where no base is given and neither `origin/main` nor `main` exists, the sensor reports that it
     has nothing to compare. It exits 0 then, `--require` or not.
   - A base or a head that names no commit exits 2 with the key `[sense/adr-text:ref]`.
   - It takes `--repo <path>`, and refuses `--root` and any other argument as a usage error.
3. **The range.** The sensor reads each commit of `git rev-list --reverse --no-merges
   <base>..<head>`, the oldest first.
   - It passes a commit whose message holds a line that reads `ADR map:` alone, for both parts.
     Such a commit is a normalization or a take-up.
   - It reads no merge commit and no working tree.
   - It reads each file a commit adds, changes, or deletes, against the commit's first parent,
     without renames.
4. **The ADRs held.** A held file is a file `docs/adr/<name>.md` directly under `docs/adr/`.
   - `README.md`, `template.md`, and each `NUC-` ADR are not held.
   - A binary file has no line to compare and gives no finding.
5. **The accepted text.** A held file is accepted at a commit where its first line that starts
   `- **Status:**` holds the word `accepted`.
   - The sensor holds a file that is accepted at the parent or at the commit.
   - A hunk of the commit's change to a held file is a finding `changed` where it changes another
     line than a line `- **Status:**` or `- **Date:**`.
   - The finding names the commit, the file, and the line of the hunk. That line is in the
     commit's file, or in the parent's where the hunk adds no line.
   - Where the commit deletes such a file, the finding is `deleted`.
   - An ADR that a commit adds as accepted fails as `changed`, since a flip changes its Status and
     Date lines alone. An ADR is submitted as proposed first.
6. **The moving status.** For each held file, accepted or not, the sensor reads the lines the
   commit adds or changes. It reads the file as the commit holds it, in sentences.
   - A paragraph ends at a blank line. A heading, a list item, a table row, and a fenced block each
     stand apart. The Status line and a fenced block are not read.
   - A sentence ends at `.`, `!`, or `?` before a space, after any closing `*`, `_`, `)`, `"`, or
     `` ` ``.
   - A sentence counts where it spans a line the commit adds or changes, and names another ADR.
   - A sentence names another ADR by an identifier whose category an ADR of the commit's tree or of
     the head carries. The file's own identifier is not another ADR.
   - A sentence names another ADR too by a phrase of three parts: the word `the`, a status word, and
     `ADR`, `ADRs`, or `project ADR`. Its first letter may be a capital.
   - A status word is `proposed` or `accepted`, capitalized or not. Each status word of such a
     sentence is a finding `named` at its line. A line gives one finding.
   - The word counts only as a word of its own, not inside an identifier.
   - These forms name no status that moves, and do not count:
     - an acceptance on a date, as `accepted on 2026-10-31`;
     - one in the past tense, after `was` or `were`;
     - an ADR in general, after `a`, `an`, `any`, `each`, `every`, `no`, or `two`, and before
       `ADR` or `project ADR`;
     - the ADR's own status, after `this ADR is`, `this ADR stays`, or `this ADR remains`.
   - `superseded` and `rejected` are final, and do not count.
7. **The report.** The sensor writes its report on the standard output.
   - Its headline counts the commits read and the changes of accepted ADRs.
   - Each finding stands on a line of its own below the headline. It names the commit by its short
     hash, the file, and the line. It ends in the key `[sense/adr-text:<reason>]`, where the reason
     is `changed`, `deleted`, or `named`.
   - Without a finding, the headline says that each change of an accepted ADR was a flip. It says
     too that no added line names the status of another ADR.
   - The wording of the headline and of a finding's message is `nuc`'s.
8. **`--require`.** Without it, the sensor exits 0 where it reported, whatever it found.
   - With it, the sensor exits 1 where the report holds a finding.
   - A failed `--require` writes the same report on the standard output and nothing on the
     standard error, as `plain-rules` does.
9. **Core.** The core of the sensor reads no file and runs no process. It takes the values the
   shell gathered, or asks the shell through a trait, as the item *Core* of
   API-sensors-join-by-own-adrs decides.
10. **The variant of hivevm/ocelli.** The sensor does not take these parts of it:
    - the merge commit read by its remerge diff. This repository's check reads no merge, and
      `review-binding` lists each merge of a range;
    - the base read from a variable, `ADR_TEXT_BASE`, on a push to `main`. `nuc sense` reads no
      variable for a choice of its own, and a workflow passes the base as an argument;
    - the check that step 5 of section 2 of the skill `normalize` names the line `ADR map:`. The
      skill is the template's, and a check of the template's text belongs in the template;
    - a superseded ADR held as an accepted one. A superseded ADR decides nothing, and this
      repository's check does not hold it;
    - the Status and Date lines allowed in the header alone, and a Status line allowed to change
      only to superseded. This repository's check allows both lines anywhere;
    - the list of the commits that pass by their line `ADR map:`. This repository's check lists
      none, and `git log` finds them.

**Out of scope:**

- the turning on of the sensor as a declared check, which each project decides in its
  `nuc.toml`;
- a `NUC-` ADR, which `docs/base-blobs` holds;
- the text of a proposed ADR that cites another by a status, which `docs/adr-refs` holds in the
  tree with the reason `status`;
- the wording of the headline and of the messages.

## Latitude

Whether the core takes values or asks through a trait is the implementer's, under the item *Core*
of API-sensors-join-by-own-adrs.

## Alternatives considered

- **A rule beside `docs/base-blobs`, as #332 suggests** — one command for the record. But a rule
  reads the tree, not a range of commits, and the text of an accepted ADR is held only against
  its commits.
- **Only the first part, the accepted text** — a smaller sensor. But this repository could then
  not delete its script, whose second part would stay in bash.
- **hivevm/ocelli's variant whole** — merges read too. But it needs git 2.36 for the remerge diff
  and a variable for the base. Its skill check reads the template's text, and its stricter header
  holds a form this repository's check allows.
- **Fail without `--require`** — as the script fails. But a sensor fails nothing until a decision
  makes it a check (NUC-checks-run-by-nuc §4), and `--require` is that decision.
- **The script's keys, `adr-text/accepted:changed` and the others** — a reader of the old check
  knows them. But every key of `nuc sense` has the form `[sense/<name>:<reason>]`, and `nuc
  explain` reads the reasons of that form.
- **A failed `--require` writes the findings on the standard error, as the script did** — what a
  CI log shows in red. But the report already names each finding, and `plain-rules` writes it once.

## Sources / Prior art

- Issue #332, check 3, and the survey of 2027-01-01.
- This repository's `scripts/check-adr-text.sh`, `scripts/test-check-adr-text.sh`, and
  `scripts/fixtures/check-adr-text.txt`, as the commit this ADR lands on holds them.
- hivevm/ocelli: `scripts/check-adr-text.sh` and `scripts/lib/adr-text.sh`, read on 2027-01-01
  through `gh api`.
- `src/sense/review_binding.rs` and `src/sense/plain_rules.rs`, the prior art of a sensor that
  reads a range and of one whose `--require` writes its report alone.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a project that declares `nuc sense adr-text --require` holds its accepted ADRs
  without bash, and this repository deletes its script once 0.16.15 is its gate.
- Positive: a tree of any release is decided as before. No release declares the sensor, and
  `nuc gate` runs no sensor of `nuc`'s own unless a table declares it (Q-6).
- Negative: a merge that rewrites an accepted ADR in its resolution passes. `review-binding` lists
  the merge, and review reads it.
- Negative: on a push to `main`, the default range is empty. A workflow that wants the sensor there
  passes the previous tip as the base.
- Negative: hivevm/ocelli keeps its script for the parts the sensor does not take, or drops them.
- Follow-ups: a remerge diff of a merge, should a project whose branches merge ask for it.

## Enforcement

The unit tests of the sensor's core and its contract tests in `tests/contract.rs` must carry the
marker `Verifies: API-adr-text-holds-accepted-text, NUC-decisions-are-proposed-then-accepted`.
The self-test they replace cites the second ADR too. They must check the following:

- Each case of `scripts/fixtures/check-adr-text.txt`, as the commit this ADR lands on holds it,
  with the key of item 7 in place of the script's.
- Each case of `scripts/test-check-adr-text.sh` outside the table, as that commit holds it:
  - a line of an accepted ADR changed, and an accepted ADR deleted, each fail;
  - a flip of the Status and Date lines alone, and a flip of an accepted ADR to superseded, pass;
  - a flip to accepted that rewords the ADR fails;
  - a commit with the line `ADR map:`, a `NUC-` ADR, and a proposed ADR left proposed pass;
  - each commit is read alone, so a rewording that a later commit takes back fails;
  - a line inside a hunk that reads as a diff's header is a line of the file;
  - a path beyond ASCII is named as it is;
  - a third positional argument is a usage error.
- A merge commit is not read.
- Without `--require`, a finding exits 0. With it, a finding exits 1, and a range without one
  exits 0.
- A base that names no commit exits 2 with `[sense/adr-text:ref]`.
- A tree without `main` and `origin/main`, and no base given, exits 0 with nothing to compare.
- `--root` exits 2.

The key list beside the contract test holds the sensor's reasons, and `nuc explain adr-text`
prints a text that names this ADR.
