# API-own-citations-follow-the-successor: Where a tree holds the file of a `NUC-` successor that keeps the clause numbers, `nuc`'s own citations in its findings name it, and `nuc explain` answers for it

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the table of successors in `src/explain.rs`, the citations in the findings and refusals of the rules `nuc check` and `nuc gate` run, `nuc explain <ADR> [§n]` for a successor, and their tests
- **Supersedes:** [API-citations-follow-the-successor](API-citations-follow-the-successor.md)

## Context

This ADR carries the decision of API-citations-follow-the-successor over word for word, but for
what counts as a citation in clause 1. Under it, nuc 0.16.2 and 0.16.3 moved every occurrence of
the old identifier in a message, also one a finding quotes from the tree. On a tree on v0.18.0,
`docs/adr-refs` and `traceability/citations` then report a line that cites `NUC-hooks-run-nuc` as
`cites 'NUC-hooks-and-index-run-nuc', which is superseded by NUC-hooks-and-index-run-nuc`. The
finding names an identifier the line does not hold, and calls the successor superseded by itself.
This repository's trial of `nuc upgrade v0.18.0` showed 77 such findings on 2026-12-28.

Every citation of `nuc`'s own messages names a clause: `(NUC-hooks-run-nuc §3, §4)`. A finding
that quotes the tree quotes an identifier alone, `'NUC-hooks-run-nuc'`. The maintainer chose on
2026-12-28 that only `nuc`'s own citations move, in a patch before the take-up of v0.18.0.

The rest of this section is the context of API-citations-follow-the-successor, as it stood.

The messages of `nuc` cite the template's `NUC-` ADRs with their clauses, such as
`(NUC-hooks-run-nuc §3, §4)` in `devcontainer/nuc:outdated`. The template's release v0.18.0 accepts
`NUC-hooks-and-index-run-nuc`, which supersedes `NUC-hooks-run-nuc`. It keeps clauses 1 to 7 under
the same numbers and adds clause 8, the driver of the ADR index. The template reported on #270, on
2026-12-28, that a tree on v0.18.0 then reads citations of an ADR its record marks as superseded.

`nuc` decides every template release from its floor on, so one binary serves trees with either
record. Which `NUC-` files a tree holds says which record it carries. The shims of the hooks cite
`NUC-checks-run-by-nuc` in the same way, and `traceability/sensor-tests` asks the tree whether the
file of that ADR exists.

The record of this repository carries v0.17.0 and lacks the successor's file. So the `decides`
entries of the rules keep naming `NUC-hooks-run-nuc`. The docs check fails on a citation of an ADR
without a file, so the source spells the successor in two parts.

The maintainer decided on 2026-12-28 that 0.16.2 moves the citations and the lookup of
`nuc explain`. The coverage of the successor by the tests of `nuc`, and its clause 8, follow when
this repository takes up v0.18.0.

## Decision

We will have `nuc` cite, and explain, a `NUC-` successor that keeps the clause numbers where the
tree holds its file.

1. **Citations.** `src/explain.rs` lists each such successor with the ADR it supersedes and the
   last clause they share. A finding or a refusal of the rules `nuc check` and `nuc gate` run cites
   the successor in place of the old ADR. It does so where `docs/adr/<successor>.md` is a file of
   the tree, and cites the old ADR where that file is missing. A citation is the old identifier
   followed by a space and `§`, as every citation of `nuc`'s own messages is. The identifier
   alone, such as one a finding quotes from the tree, stays as the tree holds it. An identifier
   that only starts or ends with the old one, with an ASCII letter, a digit, or `-` beside it, is
   no citation of it.
2. **`nuc explain`.** `nuc explain <successor>` lists what `nuc explain <old ADR>` lists, and so
   does `nuc explain <successor> §n` for each clause they share. For a clause beyond them it exits
   2, as for a clause no entry names.
3. **The table.** The table holds `NUC-hooks-and-index-run-nuc` after `NUC-hooks-run-nuc`, clauses
   1 to 7. A take-up of a template release adds a row for each successor that keeps clause numbers.

**Out of scope:**

- the coverage of a successor by the tests of `nuc`, `traceability/coverage`, which follows with
  the take-up of the release that accepts it;
- a clause a successor adds, such as clause 8 of `NUC-hooks-and-index-run-nuc`;
- the messages of `nuc hook` and of the shims, which cite no such ADR today.

## Latitude

None.

## Alternatives considered

- **Move every occurrence, as the old decision did** — a finding then quotes the tree wrongly,
  and calls the successor superseded by itself.
- **Leave out the occurrences inside single quotes** — the quotes of the tree stand in them. But
  an apostrophe of the prose, such as "the project's", would shift every count after it.
- **Leave out the findings of the rules that read citations** — `docs/adr-refs` and the
  `traceability/` rules. But a list of rules has to grow with each rule that quotes the tree.
- **Cite the successor always** — one text. But a tree on v0.17.0 then reads a citation of an ADR
  it lacks, and its docs check fails on the same identifier in its own files.
- **Cite both** — "NUC-hooks-run-nuc or its successor". But each message grows, and the reader has
  to know which record the tree carries.
- **Wait for the take-up of v0.18.0** — the usual path. But v0.18.0 names `minimum = "0.16.2"`,
  so its trees run this release first.
- **A per-rule choice in each message** — each rule asks for the file. But three rules hold the
  same citation, and the refusals too, so one place in the shell serves them all.

## Sources / Prior art

- hivevm/nuc-tools#270, the template's comment of 2026-12-28.
- `NUC-hooks-and-index-run-nuc` on the template's `main` at c4b6df38, which supersedes
  `NUC-hooks-run-nuc` with clauses 1 to 7 kept.
- The shims' citation of `NUC-checks-run-by-nuc`, and `traceability/sensor-tests`.

## Consequences

- Positive: a tree on v0.18.0 reads citations of the ADRs in force, and one on v0.17.0 those of its
  own record.
- Positive: `nuc explain` answers for either identifier.
- Negative: one more table to keep at each take-up.
- Negative: a ported message that quotes a field of the tree with its clause still moves, such as
  the `clause` finding of `docs/adr-supersessions` on `Extends: NUC-hooks-run-nuc §9`. Its text
  is the bash's, byte for byte, so it keeps its form.
- Follow-ups: the coverage of the successor and its clause 8, with the take-up of v0.18.0; and the
  wording of `hooks/pin`, which still counts five hooks where the successor counts four.

## Enforcement

The unit tests of `src/explain.rs` and `tests/contract.rs` must cite this ADR with
`Verifies: API-own-citations-follow-the-successor`. They check:

- that a finding of `hooks/pin` cites the old ADR on a tree without the successor's file, and the
  successor on a tree with it;
- that an identifier that starts or ends with the old one stays;
- that `nuc explain <successor> §n` lists what the old ADR lists for a shared clause, and exits 2
  beyond them.
- that an occurrence without a clause, such as `'NUC-hooks-run-nuc'`, stays;
- that on a tree with the successor's file, `docs/adr-refs` and `traceability/citations` quote a
  citation of the old ADR as the line holds it.
