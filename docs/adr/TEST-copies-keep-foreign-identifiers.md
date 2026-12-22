# TEST-copies-keep-foreign-identifiers: An ADR identifier inside a copy of a template release is not a citation of this record, and no map moves it

- **Status:** 🟡 proposed
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the messages of `nuc` that copy a bash message of a template release, `tests/parity/`, the copies of the template's tables under `tests/tables/` and `tests/passes/`, `src/testing.rs`, `tests/support/`, and every map a normalization or a migration applies to this repository
- **Supersedes:** [TEST-copies-keep-old-identifiers](TEST-copies-keep-old-identifiers.md)
- **Narrows:** [NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)

## Context

`nuc` reproduces the findings of the bash checks of each template release it places (G-1, Q-2).
Its messages copy the bash messages word for word, and those name ADRs as the release named them:
"(ADR-0003)" for the release that carried it. The parity corpus pins trees of other repositories
whose ADR files carry the numbers of their own release. These identifiers name ADRs of another
record: the template at a given release, or a repository of the corpus.

This repository took up template release v0.9.0 and later releases. The inherited ADRs, once
numbered 0001 to 0006, became the fixed base of `NUC-` ADRs, and every ADR of this record carries an
identifier of a category and a slug. The copies did not move with them. Messages of `nuc` named such
numbers while it decided releases that used them, and the trees and variants under `tests/parity/`
keep the numbers and identifiers of their own releases. A test writes such an identifier through
`src/testing.rs` or `tests/support/`.

The rules are tested against copies of the template's fixture tables, under `tests/tables/`, and
`nuc gate` against copies of the tables of the scripts it passes without arguments, under
`tests/passes/`. Each copy is pinned by its blob at the release it came from, in
`tests/tables.blobs` and `tests/passes.blobs`. The copies carry the template's identifiers: fixture
ones such as `FIX-rule-x`, and `NUC-` ones that this record carries too, such as
`NUC-checks-are-bash`. [TEST-copies-keep-old-identifiers](TEST-copies-keep-old-identifiers.md),
which this one supersedes, did not name these copies, which came after it. A map of a template
release that re-cuts a `NUC-` ADR would move the identifier in a copy, and the copy would no
longer match its blob.

The base has no clause for a foreign identifier. Its clause on citations,
[NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md), requires every citation
to name a file in `docs/adr/`. The map script of the `normalize` skill, `remap.sh`, moves an
identifier wherever it stands as a word. It skips `docs/adr/` and the files the hooks' blob list
pins, and it has no option to exclude another path. A repository of
the corpus on a later release carries identifiers of the same form as this record's, so a map can
reach them. That clause carries the project's addition only if a decision of the project says
which identifiers are foreign.

## Decision

We will keep an ADR identifier inside a copy of another record as the copied record wrote it.

1. A copy of another record is one of these:
   - a message of `nuc` that reproduces a message of a template release;
   - a tree, a variant, or a fixture under `tests/parity/`;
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

- which messages `nuc` copies, which TEST-parity-corpus-pinned and
  TEST-hook-scenarios-on-bash-hooks decide;
- the form of a citation of this record, which the template's base decides;
- the lists beside the copies, such as `tests/tables.cases`, which are this repository's own and
  cite this record.

## Alternatives considered

- **Keep the inherited numbers 0001 to 0006, as the inherited ADR-0005 did** — template release
  v0.9.0 deletes the numbered inherited ADRs and replaces them by the fixed base. A project must not
  edit that base, so the numbers cannot stay.
- **Rewrite the copied messages to the new identifiers** — `nuc` would then differ from the bash of
  every release before v0.9.0, and the parity harness would fail on each such message.
- **The copies under `tests/tables/` and `tests/passes/` left out, as
  TEST-copies-keep-old-identifiers left them** — a map would move their identifiers, and nothing
  but their blobs would say that the move was wrong.
- **No decision, the reverts left to the skill** — the skill names the revert but not which
  identifiers are foreign. A reviewer without this conversation would take a kept "ADR-0003" for a
  missed reference.

## Sources / Prior art

- Template release v0.9.0, release notes, "Taking it up", item 5: a file that keeps an old number
  on purpose is reverted by hand.
- Template release v0.9.1, `.agents/skills/normalize/SKILL.md`, section 8, step 8: a reference to
  something other than this record's ADR keeps its old number.

## Consequences

- Positive: every normalization and every take-up of a template release keeps parity with the
  releases `nuc` places. A reviewer can tell a kept old identifier from a missed one.
- Negative / trade-offs: each map run needs a hand revert of the foreign identifiers it moved,
  until the map script can exclude paths.
- Follow-ups: an exclusion option of the map script, suggested to the template.

## Enforcement

**Not mechanically decidable:** whether an identifier names an ADR of this record or of a copied
one depends on what the text copies. No test can read that. The review of a normalization or a
migration checks that the diff under `tests/parity/` touches no line outside a comment. Two checks
catch a moved copy as a side effect, without citing this ADR:

- the parity harness (`scripts/check-parity.sh`) fails when a message of `nuc` no longer matches the
  bash message of its release;
- the tests of `nuc` that expect a copied message fail the same way;
- `scripts/check-parity.sh`, `tests/tables.rs`, and `tests/contract.rs` fail when a copy under
  `tests/tables/` or `tests/passes/` no longer matches its blob.
