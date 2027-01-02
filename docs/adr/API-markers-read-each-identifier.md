# API-markers-read-each-identifier: The readers of `Verifies:` markers read every identifier of a marker, each with the clauses after it

- **Status:** 🟡 proposed
- **Date:** 2027-01-02
- **Deciders:** Markus Brigl
- **Applies to:** the reading of a `Verifies:` marker in `cited` and `marked` of `src/traceability.rs`, the rules `traceability/citations`, `traceability/coverage`, `traceability/named-tests`, and `traceability/sensor-tests` and the sensor `nuc sense citations` that share it, and their tests in `src/traceability.rs` and `tests/check.rs`

## Context

A `Verifies:` marker names the ADRs and criteria a test proves. `src/traceability.rs` reads it in
two places:

- `cited` gives the identifiers of each marker. `traceability/citations` fails an unknown one,
  `traceability/coverage` counts the ADRs and criteria cited, and `traceability/named-tests`,
  `traceability/sensor-tests`, and `nuc sense citations` read the same identifiers.
- `marked` gives each identifier with the clauses it names. `traceability/citations` reads the
  repeats of API-citations-refuse-repeats-per-block from it.

Both end a marker where the grep of the template's bash ended it: at the first identifier followed
by ` §`. The bash's pattern joins identifiers by spaces, commas, and `and`, and a `§` is none of
them. So only the last identifier read can name clauses, and an identifier after a clause is not
read at all. The hand-off of `nuc` 0.16.15 named this under its doubts.

The design revision of nuc-0-16-15 tried it on this tree at ed0b9f5b, with `nuc` 0.19.0:

- `Verifies: API-citations-name-homes-in-force §1, G-99` on a test passes `nuc check`.
  `traceability/citations` does not read `G-99`, and no other rule reads a criterion.
- The same marker with an ADR that does not exist fails only under `docs/adr-refs`.
- With an unknown ADR first and the clause after it, `traceability/citations` fails it as
  `missing`.

Eight markers of the form `A §n, X` stand on the tree at 79981422. One is
`API-citations-name-homes-in-force §1, G-6` in `tests/contract.rs`, whose `G-6` no reader counts.
The other seven name one ADR twice with two clauses, such as the two markers of
API-index-driver-folds-rows in `src/hook.rs` and `tests/hooks.rs`. Clause 4 of
API-citations-refuse-repeats-per-block passes `A §2, A §4`, and its *Enforcement* asks that one
marker `A §2, A §4` pass. Today it passes only because the second `A` is not read. Each of the
eight names an identifier that exists, so none fails under the new reading.

The forces:

- Q-1 holds that a check never passes what it could not decide. An identifier after a clause is a
  citation nobody reads, so a typo there passes.
- Q-6 holds that a tool update turns no green project red, where an accepted ADR of this
  repository names the change. A tree whose marker names an unknown identifier after a clause
  passes `nuc` 0.19.0 and fails under this ADR.
- DEV-checks-change-here-against-copies §2 asks an ADR of this repository for a check that decides
  otherwise than the last bash. It names the rules, the first release, and the cases of the copies
  it moves.
- Q-2 and TEST-copied-tables-record-the-bash hold the copied fixture tables as the record of the
  bash. The bash never met a `§` in a marker: no marker in `tests/tables/` holds one. So no copied
  case moves.

No clause of an ADR of this repository in force decides that a marker ends at ` §`:

- API-citations-refuse-repeats-per-block §2 reads the identifiers after `Verifies:`, joined by
  spaces, commas, or `and`. Its clause 4 gives each identifier the ` §n` and each `, §m` after
  it. Both read an identifier after a clause as this ADR reads it. Its *Enforcement* even presumes
  that the second `A` of `A §2, A §4` is read.
- API-clause-citations-name-held-clauses decides the rule `docs/adr-clauses`. Its clause 2
  defines a clause citation outside `docs/adr/`, with ` §n` and each `, §m`. It decides no reading
  of a marker.
- NUC-decisions-cite-tests §2 states the marker as `Verifies:` and one or more identifiers. It
  states the duty, not how a rule reads it (DEV-checks-change-here-against-copies §3).

So this ADR changes no clause of an own ADR. It is a fresh ADR, not a successor
(DEV-own-clauses-change-by-supersession §1). What moves is the reading of the bash, which
DEV-checks-change-here-against-copies §1 holds as the reference.

The maintainer decided on 2027-01-02, for ticket 08 of the revision of 2027-01-01, that every
identifier is read.

## Decision

We will have the readers of `Verifies:` markers read every identifier of a marker, each with the
clauses after it.

1. **The reading.** A marker is `Verifies:`, then an identifier, then any more identifiers.
   - An identifier may be followed by its clauses: ` §n`, and each `, §m` after it.
   - A separator of spaces and commas, or `and` between spaces, joins the next identifier. It may
     stand after an identifier or after its clauses.
   - The marker ends where no identifier follows. A `§` without its number ends it too.
2. **One reading for all.** `cited` and `marked` of `src/traceability.rs` read the same
   identifiers. The rules `traceability/citations`, `traceability/coverage`,
   `traceability/named-tests`, and `traceability/sensor-tests` and the sensor `nuc sense citations`
   read them through `cited` or `marked`.
3. **What fails.** An identifier after a clause is a citation like any other.
   - `traceability/citations` fails it as `missing`, `inactive`, `criterion`, or `malformed`, as
     for any identifier.
   - The repeats of API-citations-refuse-repeats-per-block §4 read it. `A §2, A §2` fails as
     `repeated`, and `A §2, A §4` passes.
   - `traceability/coverage` counts it as cited.
4. **The releases.** The change decides every tree `nuc` decides, from the first release of `nuc`
   after 0.19.0 on. The release notes of that release must name this ADR and the rule IDs of
   clause 2 (DEV-checks-change-here-against-copies §4).
5. **The copies.** No case of the copied fixture tables moves, since no marker of them holds a
   `§`. `tests/tables.cases` gains no line.

**Out of scope:**

- the split check of a marker, which reads the bash's patterns and no clause. A marker that ends
  in `A §1,` before a line of identifiers is not read as split;
- the reading of a clause citation outside a marker, which API-clause-citations-name-held-clauses
  decides for `docs/adr-clauses`;
- the prose form "clause n of".

## Latitude

None.

## Alternatives considered

- **A reason that fails an identifier after a clause** — the sessions then write two markers,
  `A §n` and `X`, and the reading stays that of the bash. But the one marker `A §2, A §4` that
  API-citations-refuse-repeats-per-block passes would fail. Seven markers on the tree would have to
  be split. The rule would also keep one more key stable, for a form that is not wrong.
- **Leave the reading as it is** — no tree turns red. But a typo after a clause passes, against
  Q-1. A criterion after a clause stays uncounted, and the repeat of `A §2, A §2` passes.
- **Read the identifiers after a clause in `marked` alone** — the repeats would see them, and no
  tree would turn red through `traceability/citations`. But the citations, the coverage, and the
  repeats would read different identifiers of one marker. A reader could not tell which count.

## Sources / Prior art

- The hand-off of `nuc` 0.16.15, its *Doubts*.
- The design revision of nuc-0-16-15, its trials at ed0b9f5b with `nuc` 0.19.0, and ticket 08 of
  `docs/plan/revision-2027-01-01/`.
- `cited`, `marked`, and `crate::explain::clauses` in `src/traceability.rs` and `src/explain.rs`.
- A `grep` of the tree at 79981422 for markers of the form `A §n, X`: eight, all of known
  identifiers. A `grep` of `tests/tables/`: no marker holds a `§`.

## Consequences

- Positive: each identifier a marker names is checked and counted, so a typo after a clause fails
  (Q-1). The citations, the coverage, and the repeats read the same identifiers.
- Positive: `A §2, A §4` passes because both are read with different clauses, not because the
  second is not read.
- Negative: a tree whose marker names an unknown, superseded, or rejected identifier after a
  clause turns red under the release that carries this ADR. Its release notes name the change
  (Q-6).
- Negative: the reading departs from the bash's grep. The copies hold no case of it, so only the
  tests of this repository hold it.
- Follow-ups: whether the split check reads a marker that ends in a clause and a comma.

## Enforcement

The tests cite this ADR with `Verifies: API-markers-read-each-identifier`:

- the unit test `a_marker_goes_on_after_the_clauses_of_an_identifier` in `src/traceability.rs`
  must show that `cited` reads every identifier of `A §1, G-6 and A §2, §3 Q-1,G-2`. It must show
  that `marked` gives each its own clauses;
- the test `a_marker_reads_each_identifier_after_a_clause` in `tests/check.rs` must show the
  following:
  - `A §1, G-6` counts G-6 as cited, and `nuc check` names no criterion without a test;
  - `A §1, G-99` fails `traceability/citations:criterion`;
  - `A §2, A §2` fails `traceability/citations:repeated`, and `A §1, G-6 and A §4` passes.

The table harness must pass with `tests/tables.cases` as it stands.
