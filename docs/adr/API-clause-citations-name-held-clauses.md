# API-clause-citations-name-held-clauses: A rule `docs/adr-clauses`, off until a `nuc.toml` names it, fails a citation outside `docs/adr/` of a `NUC-` clause that the tree's file of that ADR does not hold

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/adr-clauses` in `src/rules/docs_adr_clauses.rs`, its reason, its `decides`, and its explain text, its entry in the rules `nuc` carries and in the list of rule keys beside the contract test, the reading of the clauses a `NUC-` ADR holds in `src/explain.rs` that it shares, and its tests in `tests/check.rs`
- **Extends:** [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)

## Context

A trial take-up of template release v0.19.0, on hivevm/nuc#211, found that no check sees a citation
of a clause number that a release removed. Its finding 4:

- The copy of a derived project kept the section *Cutting a release* as its own text. That text
  cites NUC-releases-are-semver-tags §2, §3, and §7.
- v0.19.0 keeps the file of that ADR. Its *Decision* holds clauses 1, 4, 5, and 6 alone, and the
  numbers 2, 3, 7, and 8 stay free. The template moved those clauses to an `OPS-` ADR of its own.
- After the take-up, the gate passed. The notes of v0.19.0, step 4, ask a project to move such a
  citation by hand, but nothing finds the one a project overlooks.

What reads a citation today:

- `docs/adr-refs` fails a citation whose identifier names no file in `docs/adr/` (reason
  `unmatched`). Outside `docs/adr/`, it fails a citation of a superseded or rejected ADR whose line
  does not name the successor (reason `inactive`). It reads no clause number
  (NUC-adrs-are-named-by-category §6).
- `docs/section-refs` reads a section sign that cites `AGENTS.md`. It reads a clause citation of an
  ADR as none.
- The item *Citations* of `nuc upgrade` lists a line that names a `NUC-` identifier the new release
  lacks, at the take-up alone. A clause the release empties keeps its identifier, so that item
  lists nothing for it.

Forces:

- Q-6 holds a tool update to turn no green project red. A new check ships off, and only a template
  release turns it on.
- DEV-checks-change-here-against-copies §2 asks an ADR of this repository for each change of what
  a check decides. It names the rule, the first release it decides, and the cases of the copies it
  moves.
- NUC-decisions-are-proposed-then-accepted §6 lets a take-up move a citation of a `NUC-` clause in
  a project ADR. Where the cited clause changed its meaning, the project supersedes its ADR
  instead. A clause the release removed is such a change.
- `docs/adr-refs` fails `inactive` outside `docs/adr/` alone. A citation inside an ADR is part of a
  text that changes only by a successor. A sentence of history names an old ADR on purpose.

A count on 2026-12-31, by a script that reads the form of clause 2 below:

- The trees of template releases v0.16.0, v0.17.0, v0.18.0, and v0.19.0 hold no such citation.
- This repository, held to the clauses of v0.19.0, holds 42 citations of a clause v0.19.0 lacks.
  29 of them stand in 11 files under `docs/adr/`, most of them as history of a moved clause.
  13 stand outside it, among them one in `docs/SPECIFICATION.md` and three in `CONTRIBUTING.md`.

The maintainer decided on 2026-12-31, in the comment on hivevm/nuc#211, on finding 4. The rule is
weighed in the plan of `nuc` 0.16.12, as an ADR of `nuc-tools`.

## Decision

We will have a rule `docs/adr-clauses`, off by default, fail a citation of a `NUC-` clause that its
ADR's file does not hold, outside `docs/adr/`.

1. **The rule.** The rule's key is `docs/adr-clauses`, with the one reason `absent`.
   - The rule runs only where the `rules` array of `nuc.toml` names it.
   - No template release up to v0.19.0 names it, so it ships off (Q-6).
   - The rule decides from `nuc` 0.16.12 on. Its `since` is the earliest release `nuc` decides.
2. **The citation.** The rule reads the files and the lines that `docs/adr-refs` reads for its
   reason `inactive`. Among them, it reads no file under `docs/adr/`.
   - A citation is a `NUC-` identifier as `docs/adr-refs` reads one, followed by ` §n`.
   - Each `, §m` that follows names one more clause.
   - A citation in the text of a Markdown link counts. One in a code span does not.
   - The prose form "clause n of" is not read.
3. **The clauses held.** The rule reads the tree's file `docs/adr/<identifier>.md`.
   - The file holds clause n where a line of its `## Decision` section starts with `n. **`.
   - A file without a `## Decision` heading holds no clause.
   - A file that is no UTF-8 holds every clause.
   - Where the tree has no such file, the rule reports nothing. `docs/adr-refs` decides that case.
4. **The finding.** Each clause a citation names and the file does not hold is a finding at the
   citation's `file:line`.
   - Its message names the ADR, the clause, and the clauses the file holds.
   - A line gives at most one finding for one clause of one ADR.
5. **The copies.** A tree of no release names the rule, so no case of the copied tables or of the
   contract fixtures moves. `tests/tables.cases` gains no line. A tree of v0.16.0 to v0.19.0
   whose `nuc.toml` does not name the rule gets the output of `nuc check` byte for byte as before.
6. **The record of the rule.** The rule's `decides` names NUC-adrs-are-named-by-category §6 and
   this ADR. `nuc explain docs/adr-clauses` prints its text, which says that the rule ships off.
   The key joins the list kept beside the contract test.

**Out of scope:**

- the turning on of the rule in this repository's `nuc.toml`, which needs the citations outside
  `docs/adr/` moved first. One of them stands in `docs/SPECIFICATION.md`, which only a human
  changes;
- the turning on in a template release, which the template's maintainer decides;
- a citation under `docs/adr/`, which a successor or a normalization moves;
- a citation of an ADR of another category;
- the home of a moved clause, which API-citations-name-the-clause-home names in `nuc`'s own
  citations.

## Latitude

None.

## Alternatives considered

- **A reason of `docs/adr-refs`, such as `clause`** — one rule for every citation. But every
  release turns that rule on, so a tree that passes today would fail after a tool update (Q-6).
- **The rule turned on by `nuc` itself** — every project protected at once. But Q-6 allows that
  only to a template release.
- **Citations under `docs/adr/` read too** — every citation read. But an ADR in force changes only
  by a successor, and a sentence of history names an old clause on purpose. This repository alone
  would fail on 29 lines in 11 ADRs. The reason `inactive` of `docs/adr-refs` leaves the same files
  alone.
- **Every category, not `NUC-` alone** — a wrong number of a project's own clause found too. But a
  project ADR keeps its clauses while it is in force, and a supersession moves its citations by a
  map. The finding of hivevm/nuc#211, and the maintainer's comment, name the `NUC-` clauses.
- **The prose form "clause n of" read too** — more citations found. But the form has many shapes,
  as "clauses 4 and 5 of" and "its clause 2". A reading by text would err both ways.
- **A sensor instead of a rule** — reported, never failing. But the trial asks for a failure that
  a project cannot overlook. The rule is off until a `nuc.toml` names it anyway.
- **`nuc upgrade` lists each citation of a clause the new release lacks** — found at the take-up,
  beside its item *Citations*. But a citation written after the take-up goes unseen, and the item
  changes an ADR of `nuc upgrade`. It stays a follow-up.
- **The home of a moved clause named in the finding** — a hint where the clause went. But in a
  derived tree the home is no ADR of the tree. The table of moved clauses serves `nuc`'s own
  citations.
- **The clauses read by their title, as `nuc explain` reads a moved clause** — the reading of
  `src/explain.rs` as it stands. But the rule asks for the number alone. A title differs in no
  case the rule meets.
- **No rule, and the notes of each release ask for the move** — no change of `nuc`. That is what
  v0.19.0 did, and the trial found the overlooked citation only by reading.

## Sources / Prior art

- hivevm/nuc#211: the trial take-up of v0.19.0 with `nuc` 0.16.10, and its finding 4. Its
  maintainer's comment of 2026-12-31 gives the finding to the plan of `nuc` 0.16.12.
- `docs/adr/NUC-releases-are-semver-tags.md` of template releases v0.18.0 and v0.19.0, as
  `git show` prints them: eight clauses, then four.
- The count of 2026-12-31 on the trees of v0.16.0 to v0.19.0 and on this repository. A script of
  the session read the form of clause 2.
- `src/rules/docs_adr_refs.rs` and `src/explain.rs`: the reading of a citation, the reason
  `inactive`, and the reading of the clauses an ADR holds.

## Consequences

- Positive: a project that names the rule finds each citation of a clause its base no longer
  holds, as the trial asked (G-4).
- Positive: a tree of any release is decided as before, since no release names the rule (Q-6).
- Negative: a project that does not name the rule gets nothing, until a template release names it.
- Negative: a citation inside an ADR is not read. A stale one there waits for a successor or a
  normalization.
- Negative: a citation in the prose form "clause n of" is not read.
- Negative: a citation wrapped between its identifier and its ` §n` is not read.
- Negative: a `nuc.toml` that names the rule needs `minimum` 0.16.12. An older `nuc` refuses the
  unknown rule.
- Negative: `nuc` carries one more rule key, and the template one more key to weigh at a release.
- Follow-ups: the template naming the rule in a release; this repository naming it, after the
  citations it would fail are moved; `nuc upgrade` listing a citation of a clause the new release
  lacks.

## Enforcement

`tests/check.rs` must cite this ADR with `Verifies: API-clause-citations-name-held-clauses`. On
fixtures whose `nuc.toml` names the rule, it must check the following:

- A citation `NUC-x §9` outside `docs/adr/`, where the file of `NUC-x` holds clauses 1 to 8, fails
  `docs/adr-clauses:absent` at its line.
- A citation `NUC-x §2, §9` fails once, for clause 9.
- A citation in the text of a Markdown link fails, and one in a code span passes.
- The same citation in a file under `docs/adr/` passes. So does one in a file `.gitattributes` marks
  `linguist-generated`.
- A citation of a `NUC-` identifier the tree has no file for gives no finding of this rule.
- A file without a `## Decision` heading holds no clause, and a file that is no UTF-8 holds every
  one.

On the same tree, a `nuc.toml` that does not name the rule gives no finding of it. The table
harness passes with `tests/tables.cases` as it stands. The contract test of rule keys holds the
key, and `nuc explain docs/adr-clauses` prints a text that names this ADR.
