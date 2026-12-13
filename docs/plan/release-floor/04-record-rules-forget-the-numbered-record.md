# Ticket: The rules of the ADR record forget the numbered record

## What to build

Before v0.9.0 the template named its ADRs by number, kept drafts, and inherited numbered ADRs. Every
rule of the record and the record's reader branch on that release. From v0.11.0 on no tree `nuc`
decides has a numbered record, so each rule keeps the behaviour of the record by category alone.

The branches to remove, counted on `main` at d6e86fc as lines outside the tests that read a release
before v0.11.0:

| Module | Lines | What goes |
|---|---|---|
| `src/rules/docs_adr_supersessions.rs` | 4 | the flip before v0.6.0 and the numbered record |
| `src/rules/docs_adr_identifiers.rs` | 3 | the numbered record |
| `src/rules/docs_adr_refs.rs` | 3 | the numbered references |
| `src/rules/docs_adr_index.rs` | 2 | the numbered names |
| `src/rules/docs_adr_link_targets.rs` | 2 | the numbered targets |
| `src/rules/docs_base_blobs.rs` | 2 | the release without the base |
| `src/rules/docs_adr_header.rs`, `docs_links.rs`, `docs_section_refs.rs`, `docs_skill_pointers.rs` | 1 each | the numbered record |
| `src/rules/docs_adr_numbering.rs`, `docs_inherited_adrs.rs`, `docs_no_draft_on_main.rs` | 2 each | the whole check; the rule stays and reports nothing |
| `src/shell/mod.rs` | 3 | the inputs read only for a numbered record |
| `src/adr.rs` | — | the numbered name patterns and the `by_category` switches, where no caller is left |

The unit tests of these modules that set a release before v0.11.0 go with the branch: about 20
tests across the thirteen rule modules. The three rules the numbered record retired keep their ID,
their entry in `nuc explain`, and one test that they report nothing on a tree of v0.11.0 or later;
the `nuc.toml` of v0.12.0 turns them on (API-releases-decided-from-v0-11, *Consequences*).

Out of this ticket: the citation of ADR-0005 by `docs/template-release`, which reads the record's
files, not the release; ticket 05 judges it.

## Acceptance criteria

- [ ] Given the change, when `scripts/check-parity.sh` runs, then it passes with the same
  comparisons as before the change.
- [ ] Given the change, when `tests/tables.rs` runs, then every case agrees or is listed as before.
- [ ] Given a tree of v0.11.0 with a numbered ADR file, when `nuc check` runs with
  `docs/adr-numbering` on, then the rule reports nothing, as the bash of v0.11.0 does.
- [ ] Given the change, when `grep` looks for the constant of the release v0.9.0 in the modules
  above, then it finds none.

## Read first

- Touches: `src/adr.rs`, `src/shell/mod.rs`, `src/rules/docs_adr_*.rs`,
  `src/rules/docs_base_blobs.rs`, `src/rules/docs_inherited_adrs.rs`,
  `src/rules/docs_no_draft_on_main.rs`, `src/rules/docs_links.rs`,
  `src/rules/docs_section_refs.rs`, `src/rules/docs_skill_pointers.rs`
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, *Consequences*
- `docs/ARCHITECTURE.md`: the paragraphs on the record and on the rules
- `docs/CONVENTIONS.md`: "A port copies the bash, quirks included"
- The seam: the unit tests of each rule, the fixture tables, the parity harness

## Blocked by

- docs/plan/release-floor/03-self-test-copies-of-v0-8-1-go.md

## Mode

with the human: it removes code and tests of the rules, a protected part, and
DEV-one-agent-one-ticket allows no unattended work. The stop: when removing a branch changes a
finding, an exit, or a comparison on a tree of v0.11.0 or later, the session restores the branch,
writes here which one, and hands off.
