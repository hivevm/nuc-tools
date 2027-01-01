# API-named-tests-exist-and-cite: A rule `traceability/named-tests`, off until a `nuc.toml` names it, fails a test that an accepted project ADR's *Enforcement* names where no file defines it, the file the text names does not, or a Rust test of that name lacks the ADR's marker

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/named-tests` in `src/rules/`, its three reasons, its `decides`, and its explain text, its entry in the rules `nuc` carries and in the list of rule keys beside the contract test, the reading of the markers in `src/traceability.rs` that it shares, and its tests in `tests/check.rs`
- **Extends:** [NUC-decisions-cite-tests §3](NUC-decisions-cite-tests.md)

## Context

An ADR's *Enforcement* names the test that holds the decision, as step 6 of the skill
`propose-adr` asks. It often names the test by its function, such as `a_test_of_the_decision`.
Two things can go wrong after the acceptance:

- The test is renamed or deleted, and the record names a test no file defines.
- The test exists, but carries no `Verifies:` marker of the ADR. traceability/coverage counts
  the ADR as cited where any other file cites it, so the named test escapes.

The template's `scripts/check-traceability.sh` held the first case as its fifth part, up to
template release v0.15.0. The port into `nuc` dropped it. Issue #332 found both cases written as
checks in mbrigl/opamp-fleet:

- `scripts/check-named-tests.sh` fails a named test that no file defines, with the reason
  `undefined`. Where the text names the test's file, it fails a file that does not define it, with
  the reason `elsewhere`.
- `scripts/check-named-test-markers.sh` fails a Rust test of a named name without the ADR's
  marker, with the reason `unmarked`. A review there found seven tests without their marker.

Each script carries a fixture table, which the plan takes as the rule's cases.

Forces:

- Q-6 holds a tool update to turn no green project red. A new rule ships off.
- DEV-checks-change-here-against-copies §2 asks an ADR of this repository for each change of what
  a check decides.
- traceability/coverage reads the markers of every file git does not ignore
  (NUC-decisions-cite-tests §2). A second reading of the markers would read them otherwise.
- `docs/adr-clauses` is the prior art of a rule off by default
  (API-clause-citations-name-held-clauses).

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`, that one rule with three
reasons holds both scripts, and that it reads markers in Rust alone.

## Decision

We will have a rule `traceability/named-tests`, off by default, fail each test an accepted project
ADR's *Enforcement* names that is undefined, defined elsewhere, or unmarked.

1. **The rule.** The rule's key is `traceability/named-tests`, with the reasons `undefined`,
   `elsewhere`, and `unmarked`.
   - The rule runs only where the `rules` array of `nuc.toml` names it.
   - No template release names it, so it ships off (Q-6).
   - The rule decides from `nuc` 0.16.15 on. Its `since` is the earliest release `nuc` decides.
2. **The ADRs read.** The rule reads each project ADR whose status line holds 🟢. It reads the
   text from its heading `## Enforcement` to the end of the file, as both scripts read it.
   - It reads no `NUC-` ADR, whose tests are `nuc`'s.
   - It reads no ADR of another status, since a proposed ADR may name a test still to come.
3. **A named test.** A named test is the text of a code span that is lower-case words joined by
   three or more underscores, such as `one_two_three_four`.
   - The first word starts with a letter. Each word holds letters and digits alone.
   - A shorter name, such as `three_word_name`, is not read.
4. **The file the text names.** The section is read as one text, so that a sentence may break
   between a name and its file.
   - A path is a code span whose text ends in a dot and an extension, or in a `/` for what lies
     below it. A path that is the text of a Markdown link is read by the link's target, without
     its anchor and its leading `./` and `../`.
   - The text names the file of a test where the test is followed by ` in ` and a path, or by ` (`
     and a path.
   - A run of names joined by `,` and `and` before such a path takes that path for each name.
   - In a list item, a path or a run of paths may be followed by a colon. It then names the file of
     each test after it in the item, up to the next path. The test is defined in one of them.
   - A file is named by a path where its path equals the path or ends in `/` and the path. A path
     that ends in `/` names each file below it.
5. **A definition.** A file defines a name where a line of it starts, after blanks, with the name
   and then, after optional blanks, `(`, `:`, or `<`.
   - Before the name, the line may hold `pub` or `pub(<word>)`, each followed by blanks.
   - After that, it may hold `async`, `const`, or `unsafe`, and then `fn`, each followed by
     blanks.
   - The files read are those git does not ignore, tracked or new, but the Markdown files.
   - A comment defines nothing, since it starts with no name.
6. **`undefined` and `elsewhere`.** A named test that no file defines fails as `undefined`. A named
   test whose text names its file fails as `elsewhere` where no named file defines it. The message
   of `elsewhere` names the files that do define it.
7. **`unmarked`.** The rule reads each file git does not ignore whose name ends in `.rs`.
   - The block of a function is the run of lines directly above its `fn <name>` line that are
     comments or attributes. A comment starts with `//`, and an attribute with `#[`. An attribute
     over several lines counts whole. A blank line or any other line ends the block.
   - A function is a test where an attribute of its block is `#[test]` or a path that ends in
     `::test`, such as `#[tokio::test]`, with or without arguments.
   - A function is a test too where the same file passes its name to a macro that makes tests. The
     name is the last argument of the call. The file defines the macro by `macro_rules!`, and its
     body holds such an attribute.
   - Each definition of a named test that is a test must carry a `Verifies:` marker in its block.
     The marker names the ADR, as the traceability rules read a marker. Each definition without one
     fails as `unmarked`.
   - A definition that is no test is not held. `undefined` decides whether a named test is
     defined at all.
8. **The finding.** A finding of `undefined` or `elsewhere` stands at the line of the ADR that
   names the test. A finding of `unmarked` stands at the line of the function, and its message
   names the ADR.
9. **The cases.** The rule takes every case of the two fixture tables of mbrigl/opamp-fleet, as
   they stood on 2027-01-01. Each case reads one tree, so each carries over. The finding of a case
   of `unmarked` stands at the test's line, as item 8 decides, not at the ADR's.
10. **The copies.** A tree of no release names the rule, so no case of the copied tables or of the
    contract fixtures moves. `tests/tables.cases` gains no line. A tree of v0.16.0 or later whose
    `nuc.toml` does not name the rule gets the output of `nuc check` byte for byte as before.
11. **The record of the rule.** The rule's `decides` names NUC-decisions-cite-tests §3 and this
    ADR. `nuc explain traceability/named-tests` prints its text, which says that the rule ships
    off. The key joins the list kept beside the contract test.

**Out of scope:**

- markers of a named test in a language other than Rust;
- whether a named test holds what the ADR says, which review decides;
- a test that the *Enforcement* names in prose, or by a shorter name;
- the turning on of the rule in a template release, which the template's maintainer decides.

## Latitude

None.

## Alternatives considered

- **Two rules, one per script** — each reason under its own key. But both read the same names of
  the same sections, and one rule reads them once.
- **Markers in every language** — a test in a script held too. But the project's script reads Rust
  alone, the block of a test differs by language, and no other project asked.
- **A reason of traceability/coverage** — no new key. But that rule runs on every tree of every
  release, so a tree that passes today would fail after a tool update (Q-6).
- **Drafts read too** — a name checked before the acceptance. But a draft names a test its
  implementation is still to write.
- **The finding of `unmarked` at the ADR's line, as the project's script writes it** — one place
  for every finding. But the fix goes into the test, and the finding stands where it is made.
- **A marker read as the project's script reads it** — its tokens of capitals, a hyphen, and the
  rest. But `nuc` reads markers in one place, and a second reading could count a marker that the
  traceability rules reject.

## Sources / Prior art

- Issue #332, check 2, and the survey of 2027-01-01.
- mbrigl/opamp-fleet: `scripts/check-named-tests.sh`, `scripts/check-named-test-markers.sh`, and
  their fixture tables `scripts/fixtures/check-named-tests.txt` and
  `scripts/fixtures/check-named-test-markers.txt`, read on 2027-01-01 through `gh api`.
- The template's `scripts/check-traceability.sh` up to v0.15.0, its fifth part.
- `src/traceability.rs`, how the markers are read.
- API-clause-citations-name-held-clauses, the prior art of a rule off by default.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a project that names the rule learns of a named test that is gone or moved, and of a
  named test without the ADR's marker, at the next `nuc check` (G-4).
- Positive: a tree of any release is decided as before, since no release names the rule (Q-6).
- Negative: a name of four words or more in backticks that is no test, such as a field, must be
  defined somewhere. An *Enforcement* that names such a field of another repository fails.
- Negative: a test in another language is held to exist, but not to its marker.
- Negative: the rule reads every text file of the tree for definitions, which costs a read of the
  tree on each run where it is on.
- Negative: a `nuc.toml` that names the rule needs `minimum` 0.16.15.
- Follow-ups: markers in another language, should a project ask; the rule named in a template
  release.

## Enforcement

`tests/check.rs` must cite this ADR with `Verifies: API-named-tests-exist-and-cite`. On fixtures
whose `nuc.toml` names the rule, it must check each case of the two fixture tables of
mbrigl/opamp-fleet, among them:

- A named test and a named field that a file defines pass.
- A named test that only a comment or a Markdown file names fails as `undefined` at the ADR's
  line. So does one defined only in a file git ignores.
- A name of three words or fewer is not read.
- A test that the text names in a file that does not define it fails as `elsewhere`. So does one
  in a paragraph that breaks right after `in`, and the first name of a run joined by `and`. A test
  placed by `(` and a path fails the same way.
- Names listed under a path and a colon pass where that file defines them, and fail as
  `elsewhere` where it does not.
- A proposed, a superseded, and a rejected ADR may name a test no file defines.
- A Rust test without the ADR's marker fails as `unmarked` at the test's line. So does one with
  another ADR's marker alone, or with a marker of a longer identifier.
- A marker that lists the ADR among others passes, above an indented async test and above an
  attribute over several lines. A bracket inside an attribute's string hides no later test.
- A marker parted from the test by a blank line fails. So do a marker of the item before and a
  marker inside the body.
- A named function that is no test is not held. A helper that a macro of the file turns into tests
  is held. A function passed to a macro that makes no test is not.
- A test that two ADRs name carries both markers. Each definition that is a test is held.

On the same tree, a `nuc.toml` that does not name the rule gives no finding of it. The table
harness passes with `tests/tables.cases` as it stands. The contract test of rule keys holds the
key, and `nuc explain traceability/named-tests` prints a text that names this ADR.
