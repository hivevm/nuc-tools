# API-citations-refuse-a-repeated-identifier: `traceability/citations` fails a `Verifies:` marker that names one identifier twice

- **Status:** ⚪ superseded by API-citations-refuse-repeats-per-block
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/citations` on a tree held to the list `nuc` carries, its reasons, and the cases of `tests/tables.cases` it moves

## Context

A `Verifies:` marker names the criteria and ADRs a test proves. `traceability/citations` reads each
marker on its line, from the rest of the line after its last marker. A marker split over two lines
fails. The last bash, of template release v0.14.5, failed no marker that named one identifier
twice. Neither did `nuc` before this decision.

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

## Decision

We will have `traceability/citations` fail, on a tree held to the list `nuc` carries, a
`Verifies:` marker that names one identifier twice.

1. **The rule and the releases.** The rule is `traceability/citations`. The change decides every
   tree `nuc` decides, each held to the list `nuc` carries.
2. **The marker.** The rule reads each marker of a line as it does: `Verifies:` and the identifiers
   after it, joined by spaces, commas, or `and`. A marker stands on one line, and one split over
   two lines fails as `split`. An identifier is a criterion `G-n` or `Q-n`, or an ADR identifier.
3. **The finding.** A marker that names one identifier twice is a finding at the line the marker
   starts on. It names the identifier, and its reason is `repeated`. One finding stands for each
   identifier named more than once.
4. **What passes.** Two markers that each name one identifier once pass, in one file or in two.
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

## Sources / Prior art

- nuc-tools#224, the derived project's finding, and its check's description: the marker read as
  `traceability/citations` reads it, with the file, the line the marker starts on, and the
  identifier.
- The template's `.agents/skills/normalize/remap.sh` at v0.15.0, which drops an old identifier
  beside its successor on one line.

## Consequences

- Positive: a derived project drops its own check and its self-test. A repeat left by a move is
  found by the gate, not by a design revision.
- Negative: a tree that holds such a marker turned red under `nuc` 0.14.0, where 0.13.0 passed it.
  The release notes of 0.14.0 name this ADR and the rule (DEV-checks-change-here-against-copies §4).
- Negative: the reason `repeated` is one more key to keep stable.
- Follow-ups: whether the template's map script reads a wrapped marker as one.

## Enforcement

The unit tests of the rule cite this ADR with
`Verifies: API-citations-refuse-a-repeated-identifier`:

- a marker `G-1, G-1` fails at its line, naming G-1, with `repeated`;
- an identifier named three times is one finding, and two identifiers repeated are two;
- two markers that each name G-1 once pass;
- an identifier repeated on the comment line after a split marker fails as `split` alone.

`tests/contract.rule-keys` lists `traceability/citations:repeated`.
