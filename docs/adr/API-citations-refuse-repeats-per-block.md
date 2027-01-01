# API-citations-refuse-repeats-per-block: `traceability/citations` fails `Verifies:` markers on lines next to each other that name one identifier with one clause twice

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/citations` on a tree held to the list `nuc` carries, its reasons, and the cases of `tests/tables.cases` it moves
- **Supersedes:** [API-citations-refuse-a-repeated-identifier](API-citations-refuse-a-repeated-identifier.md)

## Context

A `Verifies:` marker names the criteria and ADRs a test proves. `traceability/citations` reads each
marker on its line, from the rest of the line after its last marker. A marker split over two lines
fails. The last bash, of template release v0.14.5, failed no marker that named one identifier
twice. Neither did `nuc` before nuc 0.14.0.

An acceptance moves citations to a successor by a map of old to new identifiers. Where a marker
named an old ADR and its successor, or two old ADRs with one successor, the marker comes out naming
the successor twice. The map script of the template's `normalize` skill dropped an old identifier
beside its successor on the same line. It did not see a marker wrapped over two comment lines as
one. A derived project found three such markers by hand in a design revision. It kept a check of
its own for them, about 190 lines with its self-test (nuc-tools#224).

A marker that names one identifier twice proves nothing more than one that names it once. It is
the trace of a move nobody finished reading. No template release from the floor v0.16.0 on ships
bash (API-floor-at-v0-16-0). A change of what a check decides is this repository's to make
(DEV-checks-change-here-against-copies §2).

API-citations-refuse-a-repeated-identifier decided all this from nuc 0.14.0 on. Its clause 4 passed
two markers that each name one identifier once, wherever they stand. On 2027-01-01 the acceptance of
the five successors of take-up-findings-v0-19-0 (e4d382d8) moved the markers by its map. Where a
test held a marker of an old ADR beside a combined marker, the map left two markers on lines next to
each other that name the successor:

```rust
/// Verifies: API-review-binding-passes-take-ups
/// Verifies: API-review-binding-passes-take-ups, API-sensors-ported-pass-take-ups
```

The gate passed. The review of that branch found three such tests, and be2c31ae fixed them. Three
more stand in `tests/contract.rs` at 4e6841f8. The case arises from any map and from a hand edit
alike, so a check is the fix, not the map. This ADR restates that ADR and changes its clause 4
(DEV-own-clauses-change-by-supersession). Its clause 3 reads the repeat as clause 4 defines it.

Tests of this repository cite one ADR by two markers on lines next to each other, with different
clauses. `src/rules/docs_adr_clauses.rs` holds `§2` over `§4`, and `tests/contract.rs` holds such
blocks too. Each marker names a clause the test proves. Single markers name one ADR with two clauses
as well, such as `A §5, A §12`. The maintainer decided on 2027-01-01 that such markers pass. Only
the same identifier with a clause in common, or twice without a clause, is a repeat.

The rule reads every tracked file that holds a marker, the copied fixture tables among them. Their
lines hold markers in the middle of a line, after the fields of a case, and the lines next to each
other name `G-1` again and again. A block therefore counts only a line that a marker opens, after
its indentation and its comment mark. On 2027-01-01 a reading of the tree by that measure found the
three tests above and no other block that repeats an identifier.

No case of the copied tables moves. Their cases hold no two lines next to each other that a marker
opens and that name one identifier. One case holds two markers on one line that name `G-1`: "a
line's second marker split, after a first on one line". The second marker does not open the line,
so clause 4 does not read it, and the case fails as `split` alone, as before.

## Decision

We will have `traceability/citations` fail an identifier repeated in one `Verifies:` marker, or in
a block of markers on lines next to each other.

1. **The rule and the releases.** The rule is `traceability/citations`. The change decides every
   tree `nuc` decides, each held to the list `nuc` carries.
2. **The marker.** The rule reads each marker of a line as it does: `Verifies:` and the identifiers
   after it, joined by spaces, commas, or `and`. A marker stands on one line, and one split over
   two lines fails as `split`. An identifier is a criterion `G-n` or `Q-n`, or an ADR identifier.
3. **The finding.** A marker that repeats an identifier is a finding at the line the marker
   starts on. A repeat is as clause 4 defines it. The finding names the identifier, and its reason
   is `repeated`. One finding stands for each identifier the marker repeats.
4. **The block of markers.** A marker opens its line where only blanks and a comment mark stand
   before it. A comment mark is one to three characters, none of them a letter, a digit, or a
   blank, such as `//`, `///`, `#`, or `--`.
   - A block is a set of lines next to each other in one file, each of which a marker opens. A
     line that no marker opens ends the block.
   - A block reads the marker that opens each of its lines. A further marker on such a line is read
     by clause 3 alone.
   - The clauses of an identifier are its ` §n` and each `, §m` after it, as
     API-clause-citations-name-held-clauses reads them.
   - A repeat is one identifier named twice with a clause in common, or twice without a clause.
     `A §2` and `A §4` pass, and so do `A` and `A §2`. `A §2, §4` and `A §4` repeat `A`.
   - The markers of one block that repeat an identifier fail. The reason is `repeated`.
   - The finding stands at the line of the first marker that repeats the identifier. It names the
     identifier. One finding stands for each identifier the block repeats. A marker that repeats
     an identifier on its own line thus gives the one finding of clause 3.
   - Two markers that each name one identifier once pass where they stand in two blocks, in one
     file or in two.
5. **Releases with bash.** A tree of a release up to v0.14.5 was decided as its bash decides it.
   That release lies below the floor, which `nuc` refuses (API-floor-at-v0-16-0), so this clause
   decides no tree.
6. **The copies.** A case of `tests/tables.cases` that the change moves is listed as decided by
   this ADR, with its cause.

**Out of scope:**

- a marker that names an identifier once and a superseded ADR beside its successor, which
  `docs/adr-refs` decides;
- the map script of the `normalize` skill, which the template ships;
- the releases with bash, which their bash decides, all below the floor.

## Latitude

None.

## Alternatives considered

- **Leave it to the project's own check.** No change of `nuc`, but every derived project that
  moves citations writes the same check again, and the template's skill produces the case.
- **Fail it on every release, the releases with bash among them** — one rule for all trees. But a
  tree of a release with bash would then be decided otherwise than its bash, against Q-2. Since
  the floor v0.16.0, `nuc` decides no such tree, and the change decides every tree alike.
- **Drop the repeat silently in the output, or fix it in place.** `nuc check` writes nothing into
  the tree, and a check that rewrites what it reads hides the move it should show.
- **Fix the map script to read a wrapped marker as one.** That is the template's skill. It would
  stop new repeats, but not find the ones already in a tree.
- **Keep clause 4, and pass two markers on two lines** — what
  API-citations-refuse-a-repeated-identifier decided. The map then leaves a repeat the gate
  passes, as it did on 2027-01-01.
- **Fail two markers of one ADR with two different clauses** — one reading of the repeat, by the
  identifier alone. Each marker names a clause the test proves, and the tests of this repository
  would have to join them into one marker `A §2, §4`. The maintainer passed them.
- **A new reason for a repeat across markers** — a key of its own, such as `repeated-block`. It
  names the same fault as `repeated`, and one more key is one more to keep stable.
- **The whole comment block as the unit, lines of prose between the markers included** — it
  reads the comment syntax of each language, which the rule does not read today. A map leaves the
  markers on lines next to each other, and so did every case found.
- **Every line that holds a marker, wherever the marker stands** — the simpler reading. But the
  copied fixture tables hold a marker in the middle of each line of a case. The lines next to each
  other name `G-1` again and again, so the tree of this repository would fail on a file it must not
  change.
- **One test as the unit** — the rule reads lines, not functions, and knows no test of any
  language.

## Sources / Prior art

- nuc-tools#224, the derived project's finding, and its check's description: the marker read as
  `traceability/citations` reads it, with the file, the line the marker starts on, and the
  identifier.
- The template's `.agents/skills/normalize/remap.sh` at v0.15.0, which drops an old identifier
  beside its successor on one line.
- The review of the acceptance e4d382d8, the fix be2c31ae, and the three tests of
  `tests/contract.rs` at 4e6841f8: `the_usage_names_gate_as_gate_names_itself`,
  `upgrade_keeps_a_file_an_own_script_sources_and_lists_each_line`, and
  `upgrade_names_the_hooks_it_writes_beside_a_blob_list_judged`.
- Ticket 01 of the design revision of 2027-01-01, and `docs/plan/nuc-0-16-15/spec.md`.

## Consequences

- Positive: a derived project drops its own check and its self-test. A repeat left by a move is
  found by the gate, not by a design revision, on one line and on lines next to each other.
- Negative: a tree that holds such a marker turned red under `nuc` 0.14.0, where 0.13.0 passed it.
  The release notes of 0.14.0 name the old ADR and the rule
  (DEV-checks-change-here-against-copies §4).
- Negative: a tree that holds two such markers on lines next to each other turns red under the
  release that carries this ADR. Its release notes name this ADR and the rule
  (DEV-checks-change-here-against-copies §4).
- Negative: the reason `repeated` is one more key to keep stable.
- Negative: two markers that repeat an identifier with a line of prose between them still pass.
- Follow-ups: whether the template's map script reads a wrapped marker as one.

## Enforcement

The unit tests of the rule cite this ADR with
`Verifies: API-citations-refuse-repeats-per-block`:

- a marker `G-1, G-1` fails at its line, naming G-1, with `repeated`;
- an identifier named three times is one finding, and two identifiers repeated are two;
- `Verifies: G-1` and `Verifies: G-1, Q-1` on lines next to each other fail at the second line,
  naming G-1, with `repeated`;
- two markers of one ADR on lines next to each other pass with two different clauses;
- they fail with a clause in common, `A §2, §4` over `A §4` among them;
- one marker `A §2, A §4` passes;
- two lines next to each other whose markers stand after other text, as in a fixture table, pass;
- two markers that each name G-1 once pass in two blocks, in one file or in two;
- an identifier repeated on the comment line after a split marker fails as `split` alone.

`tests/contract.rule-keys` lists `traceability/citations:repeated`.
