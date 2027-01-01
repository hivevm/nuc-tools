# API-citations-refuse-repeats-per-block: `traceability/citations` fails `Verifies:` markers on lines next to each other that name one identifier with one clause twice

- **Status:** 🟡 proposed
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
alone (DEV-own-clauses-change-by-supersession).

Two tests of this repository cite one ADR by two markers on lines next to each other, with two
clauses: `§2` and `§4`. One stands in `src/rules/docs_adr_clauses.rs`, the other in
`tests/contract.rs`. Each marker names a different clause the test proves. The maintainer decided on
2027-01-01 that such markers pass. Only the same identifier with the same clause, or twice without
a clause, is a repeat.

No case of the copied tables moves. One case of `tests/tables/check-traceability.txt` holds two
markers that name one identifier in one run: "a line's second marker split, after a first on one
line". It expects `split` at line 1, and that finding still stands. The copies' test holds a case
that fails to its expected key and subjects, so a further finding on that line moves no case. No
passing case holds two markers that name one identifier.

## Decision

We will have `traceability/citations` fail an identifier repeated in one `Verifies:` marker, or in
markers on lines next to each other.

1. **The rule and the releases.** The rule is `traceability/citations`. The change decides every
   tree `nuc` decides, each held to the list `nuc` carries.
2. **The marker.** The rule reads each marker of a line as it does: `Verifies:` and the identifiers
   after it, joined by spaces, commas, or `and`. A marker stands on one line, and one split over
   two lines fails as `split`. An identifier is a criterion `G-n` or `Q-n`, or an ADR identifier.
3. **The finding.** A marker that names one identifier twice is a finding at the line the marker
   starts on. It names the identifier, and its reason is `repeated`. One finding stands for each
   identifier named more than once.
4. **The run of markers.** A run is a set of lines next to each other in one file, each of which
   holds a marker. A line without a marker ends the run.
   - The markers of one run that name one identifier twice fail. The reason is `repeated`.
   - A repeat is one identifier named twice with the same clause, or twice without a clause. The
     clause of an identifier is the ` §n` right after it on the marker's line.
   - Two markers of one run that name one ADR with two different clauses pass, such as `A §2` and
     `A §4`.
   - The finding stands at the line of the first marker that names the identifier a second time.
     It names the identifier. One finding stands for each identifier the run repeats. A marker
     that repeats an identifier on its own line thus gives the one finding of clause 3.
   - Two markers that each name one identifier once pass where they stand in two runs, in one file
     or in two.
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
  identifier alone. Each marker names a clause the test proves, and the two tests of this
  repository would have to join them into one marker `A §2, §4`. The maintainer passed them.
- **A new reason for a repeat across markers** — a key of its own, such as `repeated-block`. It
  names the same fault as `repeated`, and one more key is one more to keep stable.
- **One comment block as the unit, lines of prose between the markers included** — it reads the
  comment mark of each language, which the rule does not read today. A map leaves the markers on
  lines next to each other, and so did every case found.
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
  release that carries this ADR. Its release notes name this ADR and the rule.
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
- two markers of one ADR on lines next to each other pass with two different clauses, and fail
  with one clause;
- two markers that each name G-1 once pass in two runs, in one file or in two;
- an identifier repeated on the comment line after a split marker fails as `split` alone.

`tests/contract.rule-keys` lists `traceability/citations:repeated`.
