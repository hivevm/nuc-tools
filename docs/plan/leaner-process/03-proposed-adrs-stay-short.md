# Ticket: A rule holds proposed ADRs short

## What to build

API-proposed-adrs-stay-short as the rule `docs/adr-length`, off by default. Where `nuc.toml`
names it, `nuc check` fails a proposed project ADR of more than 1500 words, or one whose Decision
holds more than 600, naming the file, the count, and the bound. The ticket starts once the
maintainer has accepted API-proposed-adrs-stay-short. This repository turns the rule on only in
ticket 04, since its CI runs the released `nuc`, which refuses a rule it does not know.

## Acceptance criteria

- [ ] Given a proposed project ADR of 1500 words with a Decision of 600, when `nuc check` runs,
  then the rule passes; at 1501 words it fails with `docs/adr-length:words`, and at a Decision of
  601 with `docs/adr-length:decision`.
- [ ] Given an accepted ADR or a `NUC-` ADR over both bounds, when `nuc check` runs, then the rule
  passes.
- [ ] Given a `nuc.toml` that does not name the rule, when `nuc check` runs, then nothing changes
  from today (Q-6).
- [ ] Given this repository's proposed ADRs and the built `nuc` with the rule named, when
  `nuc check` runs, then the rule passes.
- [ ] The tests cite API-proposed-adrs-stay-short with a `Verifies:` marker, and the rule's key
  stands in the contract lists.

## Read first

- Touches: `src/rules/`, `src/adr.rs`, `tests/check.rs`, `tests/contract.rule-keys`,
  `tests/contract.rule-ids`
- API-applies-paths-stand-in-backticks, clause 2, for the ADRs the rule reads.
- `src/rules/docs_adr_applies_paths.rs` and its tests as the golden path.

## Blocked by

- None (can start immediately)

## Mode

with the human: the rule parses Markdown, a protected part (DEV-fresh-review-but-routine).
