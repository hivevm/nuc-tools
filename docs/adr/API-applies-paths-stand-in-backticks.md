# API-applies-paths-stand-in-backticks: A rule `docs/adr-applies-paths`, off until a `nuc.toml` names it, fails a path that the *Applies to* of a proposed project ADR names outside backticks

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/adr-applies-paths` in `src/rules/`, its reason, its `decides`, and its explain text, its entry in the rules `nuc` carries and in the list of rule keys beside the contract test, and its tests in `tests/check.rs`

## Context

`nuc sense binding-adrs` reads a path of an ADR's *Applies to* only where it stands in backticks.
The rest of the field is prose, which a session matches against its work by hand. A bare path
therefore hides its ADR from every session that asks the sensor for the ADRs of that path.

Issue #332 found this case written as a check in one derived project, mbrigl/imedge, as
`scripts/check-adr-applies-paths.sh` with its fixture table. A plan there missed a clause of a
toolchain ADR whose *Applies to* named a script bare. The ADR that superseded it named its paths
bare again. The issue names the case a blind spot of `nuc` for every project.

The project's script reads each ADR that a range of commits adds or changes. A rule of `nuc check`
reads the tree and takes no range (ARCH-rules-hooks-plans-with-findings). An accepted ADR changes
only by a successor, and a successor is proposed first.
NUC-decisions-are-proposed-then-accepted §3 and §6 decide both. So each text of *Applies to* that
a change writes stands in a proposed ADR while it can still change.

Forces:

- Q-6 holds a tool update to turn no green project red. A new rule ships off, and a project or a
  template release turns it on.
- DEV-checks-change-here-against-copies §2 asks an ADR of this repository for each change of what
  a check decides. It names the rule, the first release it decides, and the cases of the copies
  it moves.
- `docs/adr-clauses` is the prior art of a rule off by default
  (API-clause-citations-name-held-clauses).

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`, that the rule ships in
`nuc` 0.16.15 and reads only the project ADRs whose status is proposed.

## Decision

We will have a rule `docs/adr-applies-paths`, off by default, fail each word of a proposed project
ADR's *Applies to* that is a path outside a code span.

1. **The rule.** The rule's key is `docs/adr-applies-paths`, with the one reason `bare`.
   - The rule runs only where the `rules` array of `nuc.toml` names it.
   - No template release names it, so it ships off (Q-6).
   - The rule decides from `nuc` 0.16.15 on. Its `since` is the earliest release `nuc` decides.
2. **The ADRs read.** The rule reads each file directly under `docs/adr/` that `docs/adr-header`
   reads as a project ADR.
   - It reads only an ADR whose status line holds 🟡.
   - It reads an ADR that git does not track yet, since a draft is written before its first
     commit.
   - It reads no `NUC-` ADR, since the template ships it (NUC-base-is-fixed §1).
   - It reads no `README.md`, no `template.md`, and no file in a directory below `docs/adr/`.
3. **The field.** The rule reads the field `**Applies to:**` of the header, with its continuation
   lines, as `src/adr.rs` reads a header field.
   - It replaces each code span by a mark that holds no word, first.
   - It then splits the value into items at each comma and at each word `and`.
   - It splits each item into words at blanks.
   - It trims from each end of a word the brackets, the quotes, the stars of emphasis, and the
     marks that end a clause.
4. **A path.** A word is a path where one of these holds:
   - it holds a `/`, such as `crates/` or `/run/x/node.sock`;
   - it is a file name with an extension, such as `deny.toml`. The name holds letters, digits,
     `_`, `.`, and `-`, and starts with no `.` or `-`. The extension follows its last dot. It
     holds letters and digits, and starts with a letter;
   - it names a file the tree tracks, such as `Makefile`.

   A word of single letters between dots, such as `e.g.`, is an abbreviation and no path.
5. **The finding.** Each path is a finding at the line of the field that holds it.
   - Its message names the word and the item, and asks for the word in backticks.
   - A word that stands twice in the field gives a finding each time.
6. **The copies.** A tree of no release names the rule, so no case of the copied tables or of the
   contract fixtures moves. `tests/tables.cases` gains no line. A tree of v0.16.0 or later whose
   `nuc.toml` does not name the rule gets the output of `nuc check` byte for byte as before.
7. **The record of the rule.** The rule's `decides` names this ADR. `nuc explain
   docs/adr-applies-paths` prints its text, which says that the rule ships off. The key joins the
   list kept beside the contract test.

**Out of scope:**

- an accepted ADR, whose *Applies to* changes only by a successor or a normalization;
- the turning on of the rule in a template release, which the template's maintainer decides;
- the turning on in this repository, which its pin of `nuc` 0.16.15 decides;
- the index row, whose *Applies to* mirrors the ADR's and which `docs/adr-index` holds.

## Latitude

None.

## Alternatives considered

- **Read each ADR that a range of commits adds or changes, as the project's script does** — an
  accepted ADR with a bare path that a change touches is found too. But a rule of `nuc check`
  takes no range, and a proposed ADR holds every text of *Applies to* that a change can still
  write.
- **Read every project ADR in force, accepted ones included** — every bare path found. But an
  accepted ADR changes only by a successor. This repository alone would fail on paths that no
  change may touch.
- **A sensor instead of a rule** — reported, never failing. But a session that writes a draft
  must see the finding before the commit, and the rule is off until a `nuc.toml` names it anyway.
- **`binding-adrs` reads bare paths too** — no new rule. But the sensor would then read prose as
  paths, and its report would change on every tree (Q-6, G-9).
- **Read the `NUC-` ADRs too** — one reading for every ADR. But the template ships them, and a
  project does not edit them (NUC-base-is-fixed §1).

## Sources / Prior art

- Issue #332, check 1, and the survey of 2027-01-01.
- mbrigl/imedge: `scripts/check-adr-applies-paths.sh` and
  `scripts/fixtures/check-adr-applies-paths.txt`, read on 2027-01-01 through `gh api`.
- API-clause-citations-name-held-clauses, the prior art of a rule off by default.
- `src/sense/binding_adrs.rs`, how the sensor reads a path of *Applies to*.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a project that names the rule finds each bare path of a draft before its ADR is
  accepted, and `binding-adrs` finds the ADR.
- Positive: a tree of any release is decided as before, since no release names the rule (Q-6).
- Negative: an accepted ADR with a bare path stays as it is. Only its successor or a
  normalization names the path in backticks.
- Negative: a word of the prose that names a tracked file, such as `Makefile`, fails though the
  author meant the word. The author writes it in backticks, or rewords it.
- Negative: a `nuc.toml` that names the rule needs `minimum` 0.16.15. An older `nuc` refuses the
  unknown rule.
- Follow-ups: the rule named in a template release.

## Enforcement

`tests/check.rs` must cite this ADR with `Verifies: API-applies-paths-stand-in-backticks`. On
fixtures whose `nuc.toml` names the rule, it must check the cases of the project's fixture table
that read one tree:

- A proposed ADR whose *Applies to* names `deny.toml` bare fails `docs/adr-applies-paths:bare`,
  and one that names it in backticks passes.
- A directory with a slash, an absolute path of the host, and a tracked file without extension
  each fail. A word that names no tracked file passes.
- Of an item with a bare path beside a path in backticks, only the bare one fails.
- A bare path in brackets at the end, in emphasis, and in strong emphasis each fail.
- A code span that holds the word `and`, rule keys in backticks, an abbreviation, and a version
  each pass.
- An untracked proposed ADR is read.
- An accepted ADR with a bare path passes, and so do a `NUC-` ADR, `docs/adr/template.md`, and a
  file in a directory below `docs/adr/`.

On the same tree, a `nuc.toml` that does not name the rule gives no finding of it. The table
harness passes with `tests/tables.cases` as it stands. The contract test of rule keys holds the
key, and `nuc explain docs/adr-applies-paths` prints a text that names this ADR.
