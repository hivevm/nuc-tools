# TEST-copies-keep-foreign-identifiers: An ADR identifier inside a copy of another record is not a citation of this record, and no map moves it

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the messages of `nuc` that copy a bash message of a template release, the copies of the template's tables under `tests/tables/` and `tests/passes/`, `src/testing.rs`, `tests/support/`, and every map a normalization or a migration applies to this repository
- **Narrows:** [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)

## Context

`nuc` reproduces the findings of the bash checks of the template (G-1, Q-2). Some of its messages
copy the bash messages word for word, and those name ADRs as the release named them. These
identifiers name ADRs of another record: the template at a given release.

This repository took up template release v0.9.0 and later releases. The inherited ADRs, once
numbered 0001 to 0006, became the fixed base of `NUC-` ADRs, and every ADR of this record carries an
identifier of a category and a slug. The copies did not move with them. A test writes such an
identifier through `src/testing.rs` or `tests/support/`.

The rules are tested against copies of the template's fixture tables, under `tests/tables/`
([TEST-copied-tables-record-the-bash](TEST-copied-tables-record-the-bash.md)). `nuc gate` is
tested against copies of the tables of the scripts it passes without arguments, under
`tests/passes/`. Each copy is pinned by its blob, in `tests/tables.blobs` and `tests/passes.blobs`.
The copies carry the template's identifiers. Some are fixture ones such as `FIX-rule-x`. Others
are `NUC-` ones of the release they were copied from, among them the identifiers of ADRs a later
template release superseded or deleted. A map of a template release that re-cuts a `NUC-` ADR
would move the identifier in a copy, and the copy would no longer match its blob.

The base has no clause for a foreign identifier. Its clause on citations,
[NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md), requires every citation
to name a file in `docs/adr/`. The map script of the `normalize` skill, `remap.sh`, moves an
identifier wherever it stands as a word. It skips `docs/adr/` and the files the hooks' blob list
pins, and it has no option to exclude another path. That clause carries the project's addition
only if a decision of the project says which identifiers are foreign.

## Decision

We will keep an ADR identifier inside a copy of another record as the copied record wrote it.

1. A copy of another record is one of these:
   - a message of `nuc` that reproduces a message of a template release;
   - a tree, a variant, or a fixture of a parity harness, which this repository no longer keeps
     (TEST-copied-tables-record-the-bash §5);
   - a copy of a table of the template under `tests/tables/` or `tests/passes/`;
   - a fixture text that `src/testing.rs` or `tests/support/` writes.
2. An identifier inside such a copy names an ADR of the copied record. It is not a citation of
   this record, and it must not be changed to an identifier of this record.
3. A map that a normalization or a migration applies must leave each such identifier as it was.
   The author of the change must revert each move of one by hand after the map script ran.
4. A comment or a document of this repository that cites a decision is a citation of this record.
   It names an ADR of this record, and the map moves it.
5. A test must write a foreign identifier through `src/testing.rs` or `tests/support/`, out of the
   reach of the map.

**Out of scope:**

- which messages `nuc` copies, which TEST-copied-tables-record-the-bash and API-floor-at-v0-16-0
  decide;
- the form of a citation of this record, which the template's base decides;
- the lists beside the copies, such as `tests/tables.cases`, which are this repository's own and
  cite this record.

## Latitude

None.

## Alternatives considered

- **Only the messages, the parity trees, and the fixture texts are copies** — what
  an earlier ADR decided. The copies under
  `tests/tables/` and `tests/passes/` came after it. A map would move their identifiers, and
  nothing but their blobs would say that the move was wrong.
- **Keep the inherited numbers 0001 to 0006, as the inherited ADR-0005 did** — template release
  v0.9.0 deletes the numbered inherited ADRs and replaces them by the fixed base. A project must not
  edit that base, so the numbers cannot stay.
- **Rewrite the copied messages to the new identifiers** — `nuc` would then differ from the bash it
  reproduces, and the tests that expect a copied message would fail on each.
- **No decision, the reverts left to the skill** — the skill names the revert but not which
  identifiers are foreign. A reviewer without this conversation would take a kept "ADR-0003" for a
  missed reference.

## Sources / Prior art

- Template release v0.9.0, release notes, "Taking it up", item 5: a file that keeps an old number
  on purpose is reverted by hand.
- Template release v0.9.1, `.agents/skills/normalize/SKILL.md`, section 8, step 8: a reference to
  something other than this record's ADR keeps its old number.

## Consequences

- Positive: every normalization and every take-up of a template release keeps the copies equal to
  what they copy. A reviewer can tell a kept old identifier from a missed one.
- Negative / trade-offs: each map run needs a hand revert of the foreign identifiers it moved,
  until the map script can exclude paths.
- Follow-ups: an exclusion option of the map script, suggested to the template.

## Enforcement

**Not mechanically decidable:** whether an identifier names an ADR of this record or of a copied
one depends on what the text copies. No test can read that. The review of a normalization or a
migration checks that a diff under `tests/parity/`, which this repository no longer keeps, touches
no line outside a comment. Two checks catch a moved copy as a side effect,
without citing this ADR:

- the tests of `nuc` that expect a copied message fail when a message no longer matches;
- `tests/tables.rs` and `tests/contract.rs` fail when a copy under `tests/tables/` or
  `tests/passes/` no longer matches its blob.
