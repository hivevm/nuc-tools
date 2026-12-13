# Ticket: The derived repositories of the corpus are pinned at their current `main`

## What to build

The corpus pins hivevm/nectar, hivevm/ocelli, and mbrigl/opamp-fleet at commits of template release
v0.6.1. Their `main` has moved on: the maintainer checked on 2026-12-13 that nectar and ocelli carry
v0.11.0 and opamp-fleet v0.11.1. Under the floor of v0.11.0 the old pins would be refused. This
ticket moves the three pins to a current commit of their `main` while the floor is still v0.5.0, so
that the tracer, ticket 02, trims a corpus whose derived trees already stand on v0.11.x. A pull
request moves a pin under TEST-parity-harness and its proposed successor alike.

- **The pins:** each of `nectar`, `ocelli`, and `opamp-fleet` moves to the commit of its `main`
  the session reads with the human. Its comment names the release its README names, and its `cost`
  is measured as the header of the corpus says.
- **The variants:** the rows that name these three trees for a numbered record (`docs/adr/0001-…`
  and the like) lose their names; each ported rule that fired on them gets a variant that applies
  to a tree of v0.11.x, as the rows named `-v9` do for the template's trees. `inherited-adrs` and
  `template-identity-badge` name a derived tree today; each keeps a derived tree that stays where
  its rule fires there.
- **Differences:** a parity difference on a moved tree that is no edit of this ticket is a finding
  for the backlog, not a change of a rule.

## Acceptance criteria

- [ ] Given the moved pins, when `scripts/check-parity.sh` runs, then it passes, and each of the
  three trees names v0.11.0 or later in its README.
- [ ] Given the moved pins, when the harness reads the variants, then no variant names one of the
  three trees for a file the tree lacks.
- [ ] Given the change, when the corpus is read, then each moved entry carries a measured `cost`.

## Read first

- Touches: `tests/parity/corpus.toml`, `tests/parity/variants.tsv`
- `docs/adr/TEST-parity-harness.md` and `docs/adr/TEST-parity-corpus-from-v0-11.md`: *Decision*,
  the clauses on the corpus and the variants
- The golden path: the rows of `tests/parity/variants.tsv` named `-v9`, the variants for the record
  by category
- The seam: the parity harness

## Blocked by

- None (can start immediately)

## Mode

with the human: the commits of three repositories outside this one become pins of the gate, which
the human chooses, and DEV-one-agent-one-ticket allows no unattended work. The stop: when a moved
tree shows a difference that no variant edit explains, the session records it in the backlog,
writes here what it found, and hands off.
