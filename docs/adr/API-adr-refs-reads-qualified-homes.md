# API-adr-refs-reads-qualified-homes: `docs/adr-refs` reads a mention of a `NUC-` ADR moved whole as naming the file of its `OPS-` home, where the tree holds that file, and passes a reference qualified ` of hivevm/nuc-tools` in every file it reads

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/adr-refs` in `src/rules/docs_adr_refs.rs`, its `decides` and its explain text, the list `MOVED_WHOLE` in `src/explain.rs` that it reads, its reading of a reference qualified ` of hivevm/nuc-tools`, and its tests in `tests/check.rs`
- **Supersedes:** [API-adrs-moved-whole-stay-named](API-adrs-moved-whole-stay-named.md)
- **Narrows:** [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)

## Context

Template release v0.19.0 removes NUC-rule-text-is-budgeted and NUC-template-bash-moves-into-nuc.
Clause 1 of OPS-nuc-tools-governs-the-template moves every clause of each to one `OPS-` ADR of this
repository. The same release deletes the old ADR of the hooks, `NUC-hooks-run-nuc`, which
NUC-hooks-and-index-run-nuc replaced.

A dry run cloned this repository at 375cab32 and deleted the three files. `nuc check` of nuc
0.16.10 then failed `docs/adr-refs` with the reason `unmatched` on 82 lines:

- 34 lines of 8 ADRs of this repository in force;
- 7 lines of NUC-hooks-and-index-run-nuc and 3 of `docs/adr/NUC.blobs`, which the take-up replaces;
- 3 lines of `docs/budget.txt`, which the take-up deletes;
- 22 lines of the plans, 4 of the sources, and 9 of the tests.

API-citations-name-the-clause-home supersedes the ADR that held 9 of the 34 lines, so the rule no
longer reads them. The other 25 lines name one of the two ADRs moved whole. They restate a clause
in its `OPS-` home, hold a row of the table of moved clauses, or tell history. A map would turn
most of them into citations of a home inside that home. A take-up may move citations only, by
clause 6 of NUC-decisions-are-proposed-then-accepted.

Clause 6 of NUC-adrs-are-named-by-category asks each citation of an ADR to name a file in
`docs/adr/`. This repository holds the `OPS-` home of each ADR moved whole. The table of clause 1
of OPS-nuc-tools-governs-the-template gives the home of each. So a mention of such an ADR names a
decision whose file this repository holds under another identifier.
TEST-copies-keep-foreign-identifiers reads an identifier of another record in the same way, as
naming that record's ADR.

A change of what `docs/adr-refs` decides needs an ADR of this repository, by clause 2 of
DEV-checks-change-here-against-copies. The `Narrows:` field names a clause of a `NUC-` ADR alone
(NUC-base-is-fixed §1).

Only this repository holds an `OPS-` home. A derived tree reads the rule as before, so nothing is
raised in the template. This is no disagreement under clause 3 of
DEV-checks-change-here-against-copies. A tree without an `OPS-` home decides as the `NUC-` template
does.

API-adrs-moved-whole-stay-named read the list of API-citations-name-the-clause-home, which
supersedes the record that held 9 of the lines. The human took both in one commit. Either alone
would have left the gate red at the take-up of v0.19.0. The maintainer took the answer to question
1 of `docs/plan/take-up-v0-19-0/spec.md` on 2026-12-31.

A take-up of v0.19.0 in a derived project then filed hivevm/nuc#221. A comment of the project's own
shell script cited a sentence of NUC-decisions-are-proposed-then-accepted §6. That sentence moved
to clause 2 of OPS-template-corrects-in-place. Step 4 of the notes of v0.19.0 offers two ways:
drop the citation, or name the home in a code span.

- A code span exists only in Markdown.
- In the script's comment, `docs/adr-refs` failed the `OPS-` identifier `unmatched`, with
  backticks or without.
- So only the drop was left, and one run of `nuc gate` of 455 s went red on it.

A derived tree holds no `OPS-` file, so clause 3 passes no such mention there. The finding asks
for a reference qualified by its repository, such as `OPS-template-corrects-in-place §2 of
hivevm/nuc-tools`. TEST-copies-keep-foreign-identifiers reads an identifier of another record in
the same way. hivevm/nuc#219 meets the same form, where `nuc remap` leaves a citation whose home
the tree lacks. API-remap-lists-what-it-leaves leaves it to the hand, which then writes the
qualified form.

The maintainer decided on 2027-01-01, in decision 6 of
`docs/plan/take-up-findings-v0-19-0/spec.md`: `docs/adr-refs` accepts an identifier followed by
` of hivevm/nuc-tools`, in every file it reads.

This ADR restates API-adrs-moved-whole-stay-named whole, as
DEV-own-clauses-change-by-supersession §1 asks. It keeps the pass of an ADR moved whole. It adds
the pass of a qualified reference, in clause 3, and names this ADR in clause 5. Every clause keeps
its number.

## Decision

We will have `docs/adr-refs` pass a mention of an ADR moved whole where the tree holds its `OPS-`
home, and a reference qualified by hivevm/nuc-tools anywhere.

1. **The reading.** In clause 6 of NUC-adrs-are-named-by-category, a mention of an ADR moved whole
   names the file of its `OPS-` home. The table of clause 1 of OPS-nuc-tools-governs-the-template
   gives that home.
2. **The list.** The ADRs moved whole, with their homes, are those of the list of clause 4 of
   API-citations-name-the-clause-home. They are NUC-rule-text-is-budgeted with
   OPS-template-rule-text-is-budgeted, and NUC-template-bash-moves-into-nuc with
   OPS-template-bash-moves-into-nuc. `MOVED_WHOLE` of `src/explain.rs` holds them, and the rule
   reads that list. It keeps none of its own.
3. **The mention.** A reference of `docs/adr-refs` to an ADR of that list that matches no ADR file
   passes where `docs/adr/<home>.md` is an ADR file of the tree.
   - It passes in every text file the rule reads, with or without a clause after it.
   - Where the tree lacks the home's file, the reference fails `unmatched` as before, byte for byte.
   - A qualified reference is a reference, with its clause where it has one, directly followed by
     the bytes ` of hivevm/nuc-tools`. One backtick may stand between the two, as a code span ends.
     The forms are `OPS-template-corrects-in-place §2 of hivevm/nuc-tools` and
     ``` `OPS-template-corrects-in-place §2` of hivevm/nuc-tools ```.
   - The byte after the qualifier is none, or none of a letter, a digit, `_`, `-`, and `/`. So a
     `.` or a `)` after it ends it.
   - A qualified reference that matches no ADR file passes, in every text file the rule reads, of
     any category. A qualified reference that matches an ADR file decides as before.
   - The qualifier is these bytes alone: one space, `of`, one space, and `hivevm/nuc-tools`.
     Another repository does not qualify a reference.
   - Every other reference, and every other reason of the rule, decides as before.
4. **The trees.** A derived tree of any release holds no `OPS-` home, so each of its mentions
   decides as before (Q-6). No fixture of the copied tables or of the contract tests holds one
   either. No case of the copied tables moves, and `tests/tables.cases` gains no line.
   - A qualified reference turns no green tree red, since it only passes.
   - No case of the copied tables holds ` of hivevm/nuc-tools` after a reference outside a code
     span. So the qualified pass moves no case of them either.
5. **The rule.** The `decides` of `docs/adr-refs` names API-adr-refs-reads-qualified-homes. The
   rule's explain text names both passes. The pass of an ADR moved whole decides the rule from nuc
   0.16.11 on, and the qualified pass from nuc 0.16.14 on.

**Out of scope:**

- a missing ADR without a home, such as the old ADR of the hooks, which fails as before;
- the base files, the blob list, and `docs/budget.txt`, which the take-up replaces or deletes;
- a home that is later superseded, which its successor and the next normalization decide;
- how `nuc` cites an ADR moved whole, which API-citations-name-the-clause-home decides;
- the rewording of the 25 lines, which the next normalization of this record may take up;
- writing a qualified reference, which the hand does and the notes of v0.20.0 describe;
- whether a qualified reference names an ADR that hivevm/nuc-tools holds, which `nuc` cannot read
  on a derived tree;
- a qualified reference in the fixtures of `nuc upgrade`, whose item *Citations* reads `NUC-`
  identifiers alone.

## Latitude

None.

## Alternatives considered

- **Supersede each of the 8 ADRs with a successor that names the removed ADR by topic.** That is
  the precedent of the take-up of v0.17.0. It costs 8 successors and 8 acceptances for lines of
  restatement and history.
- **Normalize this repository's record with the take-up.** It is the largest option, and the
  pending normalization would join a take-up that has its own risks.
- **Move every mention by the map of v0.19.0.** A restatement in a home would cite that home
  itself. A take-up may move citations only, and a text in force keeps its words.
- **Put each mention in a code span, or spell it in two parts.** The text of an ADR in force does
  not change outside a supersession or a normalization.
- **Keep the three `NUC-` files after the take-up.** The blob list of v0.19.0 names none of them,
  and a session would read clauses that bind through their homes.
- **Pass a mention of any missing `NUC-` ADR where some `OPS-` ADR exists.** A misspelt identifier
  would pass, and the rule would lose its purpose.
- **A list of exempt lines in `nuc.toml`.** Each take-up would grow it by hand. Derived trees would
  read a key that only this repository needs.
- **Read the map of v0.19.0 at run time.** `nuc` ships no map, and `src/explain.rs` already holds
  the pairs.
- **A list of its own in the rule.** Two lists of the same pairs would drift apart.
- **The notes say that outside Markdown the citation is dropped** — the other proposal of
  hivevm/nuc#221, and no change of `nuc`. But a project then loses the citation of a clause that
  still binds it.
- **Any repository qualifies, `of <owner>/<repo>`** — one form for every foreign record. But no
  other record holds homes of the base, and a slip of the owner or the name would pass.
- **The qualified pass only for `OPS-` identifiers** — the narrowest reading. But the homes of the
  base are `OPS-` today, and the category is this repository's choice. The qualifier alone tells a
  foreign record.
- **A qualifier read across a line break, or with any blanks** — fewer lines fail. But a test then
  decides more forms, and a comment can keep the form on one line.
- **A qualified reference that matches a file passes too** — one rule. But on this repository's own
  tree it would hide a reference to an inactive ADR, which the rule reports.

## Sources / Prior art

- `docs/plan/take-up-v0-19-0/spec.md`, question 1, and the dry run of ticket 01.
- hivevm/nuc#221 and hivevm/nuc#219, and decision 6 of
  `docs/plan/take-up-findings-v0-19-0/spec.md`.
- The cut of v0.19.0 on hivevm/nuc, bd21c2a and de10b75, and the map of v0.19.0 in its hand-off.
- `src/rules/docs_adr_refs.rs` and `src/explain.rs` as they stood at 375cab32.
- TEST-copies-keep-foreign-identifiers, for an identifier read as naming another record's ADR.

## Consequences

- Positive: the take-up of v0.19.0 leaves the 25 lines as they stand, with no successor to accept.
- Positive: the sources and the tests name the two ADRs moved whole with no spelling in two parts.
- Positive: every derived tree, of v0.16.0 to v0.19.0, keeps its findings byte for byte (Q-6).
- Negative / trade-offs: a reader meets mentions of ADRs this repository no longer holds. The table
  of clause 1 of OPS-nuc-tools-governs-the-template names each home.
- Negative / trade-offs: a derived tree that writes an ADR named like a home passes the mention
  too. The names are this repository's, so such a tree is unlikely.
- Negative / trade-offs: clause 6 of NUC-adrs-are-named-by-category reads in this repository with
  an exception its text does not name.
- Positive: a derived project cites a home of the base in a script's comment, and the citation
  passes (hivevm/nuc#221).
- Negative / trade-offs: a qualified reference passes whatever it names. A misspelt identifier
  with the qualifier passes on a derived tree.
- Negative / trade-offs: the qualifier names this repository by its host path. A move of the
  repository changes the form, and the rule with it.
- Follow-ups: the release notes of nuc 0.16.11 named API-adrs-moved-whole-stay-named and
  `docs/adr-refs`, as clause 4 of DEV-checks-change-here-against-copies asks. Those of nuc 0.16.14
  name this ADR and the qualified pass. The notes of v0.20.0 name the form.

## Enforcement

The cases of `docs/adr-refs` in `tests/check.rs` must cite this ADR with
`Verifies: API-adr-refs-reads-qualified-homes`. They check:

- that a tree with `docs/adr/OPS-template-rule-text-is-budgeted.md` and without the `NUC-` file
  passes a mention of NUC-rule-text-is-budgeted, in a Markdown file and in a source file;
- that it passes the mention with a clause after it too;
- that the same holds for NUC-template-bash-moves-into-nuc and its home;
- that a twin without the home's file fails each mention `unmatched`, byte for byte as nuc 0.16.10;
- that a missing `NUC-` ADR outside the list, such as the old ADR of the hooks, still fails where
  both homes are files;
- that the `decides` of `docs/adr-refs` names this ADR;
- that `nuc explain docs/adr-refs` names both passes;
- that a derived tree without `OPS-` files passes a shell comment
  `# OPS-template-corrects-in-place §2 of hivevm/nuc-tools`, and the same without the clause;
- that the same comment with the reference in backticks passes, and so does a qualifier followed
  by `.` at the end of a sentence;
- that the same citation without the qualifier fails `unmatched`, byte for byte as nuc 0.16.13;
- that a qualified reference in a Markdown file passes, outside a code span;
- that `of hivevm/other` and `of hivevm/nuc-tools-x` qualify no reference;
- that a qualified reference to an ADR file that is superseded still fails as before.

The copied tables and the contract fixtures hold that no other finding moves (Q-6).
