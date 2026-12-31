# API-citations-follow-the-clause-home: `nuc`'s own citations, and `nuc explain`, name the home of a `NUC-` clause the tree's record lacks: a successor that keeps the clause numbers, or the `OPS-` ADR a moved clause went to

- **Status:** ⚪ superseded by API-citations-name-the-clause-home
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the tables of successors and of moved clauses in `src/explain.rs`, the move of the citations in `cited` of `src/shell/mod.rs`, the citations in the findings and refusals of the rules `nuc check` and `nuc gate` run, the citation `src/budget.rs` holds, the `decides` of each rule and sensor of a moved clause among them `src/rules/budget_list.rs`, `src/rules/budget_size.rs`, `src/rules/docs_template_release.rs`, and `src/sense/review_binding.rs`, the reading of the successors in `src/rules/traceability_coverage.rs`, `nuc explain <ADR> [§n]` for a successor or a home, and their tests
- **Supersedes:** [API-own-citations-follow-the-successor](API-own-citations-follow-the-successor.md)

## Context

The messages of `nuc` cite the template's `NUC-` ADRs with their clauses, such as
`(NUC-hooks-run-nuc §3, §4)` in `devcontainer/nuc:outdated`. The template's release v0.18.0 accepts
`NUC-hooks-and-index-run-nuc`, which supersedes `NUC-hooks-run-nuc`. It keeps clauses 1 to 7 under
the same numbers and adds clause 8, the driver of the ADR index. The template reported on #270, on
2026-12-28, that a tree on v0.18.0 then reads citations of an ADR its record marks as superseded.

`nuc` decides every template release from its floor on (API-floor-at-v0-16-0). So one binary
serves trees with either record. Which `NUC-` files a tree holds says which record it carries. The
shims of the hooks cite `NUC-checks-run-by-nuc` in the same way, and `traceability/sensor-tests`
asks the tree whether the file of that ADR exists.

The record of this repository carries v0.18.0, which holds the successor's file and marks the old
ADR as superseded. The docs check fails on a citation of an ADR that is no longer in force. So
`src/explain.rs` spells the old identifier in two parts, `hooks_run_nuc!`, and a message cites it
through that macro.

Every citation of `nuc`'s own messages names a clause, but one. A finding that quotes the tree
quotes an identifier alone, `'NUC-hooks-run-nuc'`. Moving that quote too makes a finding name an
identifier the line does not hold. `docs/adr-refs` and `traceability/citations` then call the
successor superseded by itself. This repository's trial of `nuc upgrade v0.18.0` showed 77 such
findings on 2026-12-28. The maintainer chose that day that only `nuc`'s own citations move.

API-own-citations-follow-the-successor decides this much. This ADR restates its three clauses as
clauses 1 to 3, and its Out of scope and its Enforcement, and widens them.

The widening comes from OPS-nuc-tools-governs-the-template. Its clause 1 moves clauses that bind
only the template's own repository into `OPS-` ADRs of this repository. Its clause 2 lets each bind
through its `NUC-` text until the template release that removes it. Template release v0.19.0
removes them, no earlier than 2027-01-11. The table of successors knows no clause that moves to an
ADR of another record, and no home that renumbers it.

The code cites three of the moved clauses today:

- `budget/list` and `budget/size` decide NUC-rule-text-is-budgeted §1, *Ratchet*. Their messages
  cite `(NUC-rule-text-is-budgeted)` without a clause, from the constant `ADR` of `src/budget.rs`.
  That ADR moves whole, to OPS-template-rule-text-is-budgeted, which keeps clause 1.
- `docs/template-release` decides NUC-releases-are-semver-tags §8 and cites it in its finding on
  a pending ADR. The clause moves to OPS-template-cuts-its-releases §4. Clause 4 of the old ADR
  stays, and the rule keeps deciding it.
- `nuc sense review-binding` decides NUC-decisions-are-proposed-then-accepted §4 and cites it in
  its report. Only the third bullet of that clause moves, to OPS-template-corrects-in-place §1. The
  clause keeps its number and its title, *Implementation*.

No message or `decides` of `nuc` cites the other moved clauses: NUC-template-work-is-paced §1,
NUC-template-learns-from-projects §5, clauses 2, 3, and 7 of NUC-releases-are-semver-tags, the
sentence of NUC-decisions-are-proposed-then-accepted §6, and NUC-template-bash-moves-into-nuc.
A `grep` of `src/` on 2026-12-31 found none.

A tree keeps the file of an ADR that loses only some clauses, as NUC-releases-are-semver-tags
does. So the file alone does not say whether the clause stayed. The template also renumbers a
record that loses clauses, so the number alone does not say it either. The bold title of a
numbered item does: `8. **Accepted only.**`. The title is the same at the template's releases
v0.16.0, v0.17.0, and v0.18.0, for both clauses with a clause number that `nuc` cites.

The contract tests of `tests/check.rs` build trees without a template record. These trees hold no
`docs/adr/NUC.blobs` and often no `NUC-` ADR. Their budget findings cite
`(NUC-rule-text-is-budgeted)` byte for byte. A tree of a template release carries
`docs/adr/NUC.blobs`, the base list, from v0.16.0 on, and so does v0.19.0. Every derived tree on the
floor v0.16.0 carries it (API-floor-at-v0-16-0). So the move asks for the base list first.

The plan is `docs/plan/template-governance/`. Its ticket 04 adds only the budget row and the second
list of clause 4, with the `decides` entries of the budget rules. Its ticket 05 adds the row of
NUC-releases-are-semver-tags §8. It also adds the `decides` entries of `docs/template-release` and
`nuc sense review-binding`. So the contract test of clause 11 holds at each step.

## Decision

We will have `nuc` cite, and explain, the home in force of each `NUC-` clause it cites. That home
is the tree's `NUC-` ADR where it holds the clause, else a successor or the `OPS-` home.

1. **Citations.** `src/explain.rs` lists each successor that keeps clause numbers, with the ADR it
   supersedes and the last clause they share. A finding or a refusal of the rules `nuc check` and
   `nuc gate` run cites the successor in place of the old ADR. It does so where
   `docs/adr/<successor>.md` is a file of the tree, and cites the old ADR where that file is
   missing. A citation is the old identifier followed by a space and `§`, as every citation of
   `nuc`'s own messages is. The identifier alone, such as one a finding quotes from the tree,
   stays as the tree holds it. Clause 6 names the one exception. An identifier that only starts or
   ends with the old one, with an ASCII letter, a digit, or `-` beside it, is no citation of it.
2. **`nuc explain`.** `nuc explain <successor>` lists what `nuc explain <old ADR>` lists, and so
   does `nuc explain <successor> §n` for each clause they share. For a clause beyond them it exits
   2, as for a clause no entry names.
3. **The table of successors.** The table holds `NUC-hooks-and-index-run-nuc` after
   `NUC-hooks-run-nuc`, clauses 1 to 7. A take-up of a template release adds a row for each
   successor that keeps clause numbers.
4. **The table of moved clauses.** `src/explain.rs` lists each moved clause that a message or a
   `decides` of `nuc` cites. A row holds the `NUC-` ADR, the clause number, the clause's bold title,
   the `OPS-` home, and the home's clause. It holds these rows:

   | `NUC-` clause | Bold title | `OPS-` home |
   |---|---|---|
   | NUC-rule-text-is-budgeted §1 | Ratchet | OPS-template-rule-text-is-budgeted §1 |
   | NUC-releases-are-semver-tags §8 | the bold title of clause 8 | OPS-template-cuts-its-releases §4 |

   A second list names each `NUC-` ADR that OPS-nuc-tools-governs-the-template §1 moves whole. Of
   those, it holds each that a message of `nuc` cites without a clause, with its home; each has a
   row in the table. It holds NUC-rule-text-is-budgeted, with OPS-template-rule-text-is-budgeted.
   Where a cell gives no title, the row holds the literal bold title the Context quotes, as v0.16.0
   to v0.18.0 carry it. A message that cites another moved clause adds its row in the same change.
   No `NUC-` ADR stands in both this table and the table of successors.
5. **The citation of a moved clause.** A citation `<NUC> §n` of a row stays where the tree holds
   the clause. The tree holds it where three things hold:
   - `docs/adr/NUC.blobs` is a file of the tree;
   - `docs/adr/<NUC>.md` is a file of the tree;
   - a line of its Decision section starts with `n. **<title>.**`, the row's number and bold title.

   The citation `<NUC> §n` matches under the rule of clause 1 on its neighbours, with no digit after
   `n`. Lines compare as bytes. A file without a `## Decision` heading holds no clause. Where the
   base list is a file and the clause is not held, `nuc` cites `<OPS> §m` in its place. Where the
   base list is missing, the citation stays as nuc 0.16.9 prints it.

   A file that cannot be read, or is no UTF-8, counts as holding the clause. So a broken read
   changes no byte and the citation stays as today. The verdict of a check does not depend on its
   citation, so this touches no outcome (Q-1).

   In a citation of several clauses, such as `§4, §8`, the citation stays unless every clause it
   names moves to the same home. It then cites `<OPS> §m, …`, each clause by its home's number, in
   their order.
6. **A citation without a clause.** A message cites an ADR of the list of clause 4 without a clause
   as `(<NUC>)`, the identifier between parentheses. It cites `(<OPS>)`, the home's identifier,
   where the base list is a file and the tree holds no row's clause of that ADR. Every other
   occurrence without a clause stays. The constant `ADR` of `src/budget.rs` keeps the `NUC-`
   identifier, and the shell moves it.
7. **One place.** `cited` in `src/shell/mod.rs` moves both kinds of citation in the findings and
   the refusal of a run. It reads `docs/adr/<NUC>.md` only for a message that holds a row's
   identifier, and each such file once per run. The rows of moved clauses go first, then the
   successors. Since the two tables share no ADR, the order changes no byte.
8. **Two homes in `decides`.** An entry of `decides` names one ADR and at most one clause. So a
   rule that decides a row's clause lists the `NUC-` clause and its `OPS-` home as two entries.
   `budget/list` and `budget/size` list `NUC-rule-text-is-budgeted §1` and
   `OPS-template-rule-text-is-budgeted §1`. `docs/template-release` adds
   `OPS-template-cuts-its-releases §4`. `nuc explain <NUC> §n` and `nuc explain <OPS> §m` then both
   list the rule with its keys, with no lookup of their own.
9. **A moved bullet.** A rule or sensor that decides a moved bullet of a clause that stays keeps its
   citation. It only adds the home to its `decides`, and the table holds no row for it. So
   `nuc sense review-binding` keeps citing NUC-decisions-are-proposed-then-accepted §4 byte for
   byte, and adds `OPS-template-corrects-in-place §1` to its `decides`.
10. **Coverage.** `traceability/coverage` reads only the table of successors. A home of clause 4 is
    no `NUC-` ADR of the base list, so the table of moved clauses adds nothing to its count.
11. **The contract of `decides`.** One contract test holds each clause a rule decides to a clause
    of an accepted ADR, and the `OPS-` homes of clauses 4 and 9 too. A new contract test holds that
    each rule whose `decides` names a row's `NUC-` clause names its home, and the reverse.

**Out of scope:**

- the coverage of a successor by the tests of `nuc`, `traceability/coverage`, which follows with
  the take-up of the release that accepts it;
- a clause a successor adds, such as clause 8 of `NUC-hooks-and-index-run-nuc`;
- the messages of `nuc hook` and of the shims, which cite no such ADR today;
- the reports of the sensors, which `cited` does not read;
- the `NUC-` halves of the two-home entries, which fail the contract test of clause 11 once this
  repository takes up v0.19.0. The take-up spec of v0.19.0 handles them;
- what the budget rules count on a derived tree, which an ADR on the budget of a derived tree
  decides.

## Latitude

None.

## Alternatives considered

- **Move every occurrence of the old identifier** — what nuc 0.16.2 and 0.16.3 did, under the first
  form of clause 1. A finding then quotes the tree wrongly, and calls the successor superseded
  by itself.
- **Leave out the occurrences inside single quotes** — the quotes of the tree stand in them. But
  an apostrophe of the prose, such as "the project's", would shift every count after it.
- **Leave out the findings of the rules that read citations** — `docs/adr-refs` and the
  `traceability/` rules. But a list of rules has to grow with each rule that quotes the tree.
- **Cite the successor always** — one text. But a tree on v0.17.0 then reads a citation of an ADR
  it lacks, and its docs check fails on the same identifier in its own files.
- **Cite both always** — "NUC-hooks-run-nuc or its successor", or the `NUC-` clause and its
  `OPS-` home. But each message grows, the reader has to know which record the tree carries, and a
  tree on v0.18.0 reads other bytes than nuc 0.16.9 prints (Q-6).
- **Wait for the take-up of v0.18.0** — the usual path. But v0.18.0 names `minimum = "0.16.2"`,
  so its trees run that release first.
- **A per-rule choice in each message** — each rule asks for the file. But three rules hold the
  same citation, and the refusals too, so one place in the shell serves them all.
- **Key a moved clause on the file alone** — the test of clause 1. But NUC-releases-are-semver-tags
  keeps its file when clause 8 leaves, so its trees on v0.19.0 would cite a clause they lack.
- **Key a moved clause on its number alone** — a scan for `8. `. But a record that loses clauses is
  renumbered, and another clause then answers to the number.
- **Move a citation wherever the file is missing, with no base list asked** — one test fewer. But
  the trees of the contract tests hold no template record, and their findings would change bytes.
- **A table of template releases in place of reading the tree** — nuc 0.16.10 knows no release
  v0.19.0, and places such a tree at the newest release it knows. So it cannot tell the record by
  the release.

## Sources / Prior art

- hivevm/nuc-tools#270, the template's comment of 2026-12-28.
- `NUC-hooks-and-index-run-nuc` on the template's `main` at c4b6df38, which supersedes
  `NUC-hooks-run-nuc` with clauses 1 to 7 kept.
- The shims' citation of `NUC-checks-run-by-nuc`, and `traceability/sensor-tests`.
- hivevm/nuc-tools#300, the template's request to move its self-management out.
- The clause titles of NUC-rule-text-is-budgeted and NUC-releases-are-semver-tags at this
  repository's take-ups of v0.16.0 (0b0e3b21), v0.17.0 (2b4ee9c2), and v0.18.0 (7a210872).
- `docs/plan/template-governance/spec.md`, its sections *The citation*, *Two homes in `decides`*,
  and *A moved bullet*.

## Consequences

- Positive: a tree on v0.18.0 reads citations of the ADRs in force, and one on v0.17.0 those of its
  own record.
- Positive: a tree on v0.19.0 reads, for each moved clause, the `OPS-` ADR that holds it now (G-6).
- Positive: every tree of v0.16.0 to v0.18.0 keeps its messages byte for byte (Q-6).
- Positive: `nuc explain` answers for either identifier.
- Negative: two more tables to keep at each take-up and each moved clause.
- Negative: a ported message that quotes a field of the tree with its clause still moves, such as
  the `clause` finding of `docs/adr-supersessions` on `Extends: NUC-hooks-run-nuc §9`. Its text
  is the bash's, byte for byte, so it keeps its form.
- Negative: `cited` reads a file of the tree where it tested only for existence before. It reads
  only inside the tree (Q-12), and only for a message that cites a row.
- Negative: a title that the template rewrites in place moves the citation to the home, though
  the clause stayed.
- Follow-ups: the coverage of the successor and its clause 8, with the take-up of v0.18.0; the
  wording of `hooks/pin`, which still counts five hooks where the successor counts four; and the
  `NUC-` halves of `decides` with the take-up of v0.19.0.

## Enforcement

The unit tests of `src/explain.rs` and `tests/contract.rs` must cite this ADR with
`Verifies: API-citations-follow-the-clause-home`. They check:

- that a finding of `hooks/pin` cites the old ADR on a tree without the successor's file, and the
  successor on a tree with it;
- that an identifier that starts or ends with the old one stays;
- that `nuc explain <successor> §n` lists what the old ADR lists for a shared clause, and exits 2
  beyond them;
- that an occurrence without a clause, such as `'NUC-hooks-run-nuc'`, stays;
- that on a tree with the successor's file, `docs/adr-refs` and `traceability/citations` quote a
  citation of the old ADR as the line holds it;
- that on a fixture tree of template release v0.18.0, each finding of the budget rules is byte for
  byte what nuc 0.16.9 prints;
- that on a twin without `docs/adr/NUC-rule-text-is-budgeted.md`, each such finding cites
  `(OPS-template-rule-text-is-budgeted)`;
- that on a twin whose NUC-rule-text-is-budgeted holds clause 1 under another title, the finding
  cites the `OPS-` home;
- that on a twin whose NUC-rule-text-is-budgeted holds the title under another number, such as
  `7. **Ratchet.**`, the finding cites the `OPS-` home;
- that on a twin without the `NUC-` file, an item path in a message stays, such as
  `docs/adr/NUC-rule-text-is-budgeted.md`;
- that a citation naming several clauses moves only where all move to one home, and then names each
  clause by its home's number;
- that a file that cannot be read, or is no UTF-8, keeps the `NUC-` citation;
- that on a tree without `docs/adr/NUC.blobs`, the budget findings cite the `NUC-` ADR;
- that on a twin without clause 8 of NUC-releases-are-semver-tags, the finding of
  `docs/template-release` on a pending ADR cites OPS-template-cuts-its-releases §4;
- that `nuc explain` with NUC-rule-text-is-budgeted §1, and with
  OPS-template-rule-text-is-budgeted §1, lists `budget/list` and `budget/size` with their keys;
- that `nuc explain OPS-template-corrects-in-place §1` lists `review-binding`, whose report keeps
  its citation;
- that the table of moved clauses and the table of successors share no ADR;
- that each rule whose `decides` names a row's `NUC-` clause names its home, and the reverse.

The copied tables and the contract fixtures hold that every case that passed with nuc 0.16.9
still passes (Q-6).
