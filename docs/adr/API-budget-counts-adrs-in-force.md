# API-budget-counts-adrs-in-force: From template release v0.15.0, the budget rules count a `NUC-` ADR as an item of the rule text only while it is in force

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rules `budget/list` and `budget/size` on a tree held to the list `nuc` carries, what they count as an item of the rule text, their reasons and `nuc explain` texts, and the cases of `tests/tables.cases` they move
- **Supersedes:** [API-budget-holds-adrs-in-force](API-budget-holds-adrs-in-force.md)

## Context

This ADR carries the decision of API-budget-holds-adrs-in-force over word for word, with one change.
It names the template's ADR that kept the checks in bash by topic, as *the bash ADR*, and not by its
identifier. Template release v0.16.0 superseded that ADR by `NUC-checks-run-by-nuc`, and v0.17.0
deletes its file. From then on, `docs/adr-refs` fails each mention of its identifier as `unmatched`,
and `docs/links` each link to its file. Neither reads a superseded ADR.

API-budget-holds-adrs-in-force names the bash ADR as what `nuc` reads or writes, not as a rule it
relies on. A move of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would make its
sentences false. The clauses keep their numbers, so a citation of a clause of
API-budget-holds-adrs-in-force moves to the same clause here.

The maintainer decided on 2026-12-28 that the ADRs of this repository that name the bash ADR so are
superseded, not reworded in place (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-budget-holds-adrs-in-force, as it stood, but for the
bash ADR named by topic.

The list `docs/budget.txt` holds one line `<count> <item>` per item of the template's rule text:
`AGENTS.md`, each skill, and the Decision and Enforcement of each `NUC-` ADR. In the template, where
`TEMPLATE-SETUP.md` is a file, `budget/list` asks a line of each item and fails a line that names
none. `budget/size` holds each line to the count of words of its item. Each `NUC-` file counts as an
item, a superseded ADR included.

Template release v0.16.0 supersedes the bash ADR. Its line in `docs/budget.txt` is then a
citation of a superseded ADR, which `docs/adr-refs` fails with `inactive`. A comment beside the line
that names the successor is refused as malformed. The template marked the file `linguist-generated`
as a way out, though no tool writes it (nuc-tools#229, point 2).

A superseded ADR is no rule
([NUC-adrs-are-named-by-category §4](NUC-adrs-are-named-by-category.md)), and a session does not
read it as one. So it costs no budget. From v0.15.0, the template ships no
bash, and a change of what a check decides there is this repository's to make
(DEV-checks-change-here-after-bash §2).

## Decision

We will have the budget rules count a `NUC-` ADR as an item of the rule text only while its status
is neither superseded nor rejected.

1. **The rules and the first release.** The rules are `budget/list` and `budget/size`. The change
   decides from template release v0.15.0 on, on every tree `nuc` decides.
2. **The item.** A `NUC-` ADR is an item while its status line reads neither superseded nor
   rejected. `AGENTS.md` and the skills stay items as before.
3. **`budget/list`.** In the template, the list needs no line of an ADR that is no item. A line
   that names one fails with `gone`, as a line of a deleted file does. A derived project's line of
   such an ADR passes, as a line of an item the project lacks does.
4. **`budget/size`.** A line that names an ADR that is no item is not counted.
5. **The texts.** Each rule's `nuc explain` text says that a superseded or rejected ADR is no item.
6. **Parity.** The change moves no row of the parity harness: the tree of the last runner of
   v0.15.0 has no superseded `NUC-` ADR. Each case of `tests/tables.cases` that the change moves is
   listed as decided by this ADR, with its cause.

**Out of scope:**

- what `docs/adr-refs` reads, which stays as it is;
- the budget's limits and the counting of words, which stay as they are.

## Latitude

None.

## Alternatives considered

- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But API-budget-holds-adrs-in-force names the bash ADR as what `nuc` reads, and the moved
  text would say what `nuc` does not do.
- **Reword API-budget-holds-adrs-in-force in place** — no new identifier, and no marker moves. But a
  decision in force of this repository changes only by a supersession
  (NUC-decisions-are-proposed-then-accepted §6).
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **`docs/adr-refs` leaves `docs/budget.txt` unread** — the other form #229 asked. The line of a
  superseded ADR would stay and pass, but the budget would go on counting text no session reads as
  a rule, and a rule would read one file of the tree less than every other.
- **A comment on the line that names the successor.** It keeps the line, but `docs/adr-refs` reads
  a comment as prose too, and the list's format would widen for one case.
- **`linguist-generated` on the list**, the template's way out. It works today, but it says a tool
  writes a file that no tool writes, and every rule that honours the attribute leaves the list out.

## Sources / Prior art

- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- nuc-tools#229, point 2.
- `src/rules/budget_list.rs`, `src/rules/budget_size.rs`, and `src/budget.rs` as they stand on
  2026-12-26.

## Consequences

- Positive: the template drops the line of a superseded ADR and the `linguist-generated` line, and
  `docs/adr-refs` fails nothing in the list.
- Negative: a template tree of v0.16.0 that keeps the line of the bash ADR turns red under
  0.15.0, with `gone`. The release notes of 0.15.0 name this ADR and the rules
  (DEV-checks-change-here-after-bash §4).

## Enforcement

The unit tests of the rules cite this ADR with `Verifies: API-budget-counts-adrs-in-force`:

- a template tree whose superseded `NUC-` ADR has no line: `budget/list` passes;
- the same tree with that line: `budget/list` fails with `gone`;
- a derived tree with that line: `budget/list` passes, and `budget/size` does not count it;
- an ADR in force without its line in the template: `budget/list` fails as before.
