# Ticket: Two passes for a take-up

## What to build

Two small passes, each by its successor of ticket 01. Each is a few lines of code with its tests,
so they share a ticket. Both let a take-up stand as the notes describe it.

- **`docs/adr-refs`** (hivevm/nuc#221). A reference followed by ` of hivevm/nuc-tools` passes in
  every file the rule reads, with or without a clause between. A shell comment
  `# OPS-template-corrects-in-place §2 of hivevm/nuc-tools` passes on a derived tree. The rule's
  `decides` and explain text name the successor.
- **`nuc sense review-binding`** (hivevm/nuc#215). A commit leaves the list of mixed commits in
  two cases. Its message holds a line `ADR map:` alone. Or each ADR text it changes is a file of
  the base. The headline and its count move as for the template's removal.

## Acceptance criteria

- [ ] Given a derived tree without `OPS-` files and a script whose comment cites
      `OPS-template-corrects-in-place §2 of hivevm/nuc-tools`, when `nuc check` runs, then
      `docs/adr-refs` reports nothing for it.
- [ ] Given the same citation without the qualifier, when `nuc check` runs, then it fails
      `docs/adr-refs:unmatched` byte for byte as before.
- [ ] Given each case of the copied tables, when they run, then each passes, or the successor
      lists it.
- [ ] Given a take-up commit that changes `docs/adr/NUC-*.md`, `docs/adr/NUC.blobs`, `AGENTS.md`,
      and a skill, when `nuc sense review-binding` runs, then it lists no mixed commit.
- [ ] Given a commit of an own ADR and a source file, with `ADR map:` in its message, when the
      sensor runs, then it lists no mixed commit. Without that line it lists the commit as before.
- [ ] Given every other case of the sensor's unit tests, when they run, then each keeps its bytes.

## Read first

- Touches: `src/rules/docs_adr_refs.rs`, `src/sense/review_binding.rs`,
  `src/sense/review_binding/tests.rs`, `tests/check.rs`
- The successors of ticket 01 on `docs/adr-refs` and on review-binding.
- Golden path: the pass of API-adrs-moved-whole-stay-named and its tests, and the pass of
  API-review-binding-passes-adr-removal and its tests.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/01-the-adrs-of-0-16-14.md

## Mode

with the human: it changes what a check of every derived project decides, and
DEV-one-agent-one-ticket allows no unattended work.
