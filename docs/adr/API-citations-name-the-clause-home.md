# API-citations-name-the-clause-home: `nuc`'s own citations, and `nuc explain`, name the home of a `NUC-` clause the tree's record lacks, the list of ADRs moved whole holds each one, and a `NUC-` half of `decides` holds to its row and a copy of v0.18.0

- **Status:** ⚪ superseded by API-citations-name-homes-in-force
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the tables of successors and of moved clauses and the list of ADRs moved whole in `src/explain.rs`, the move of the citations in `cited` of `src/shell/mod.rs`, the citations in the findings and refusals of the rules `nuc check` and `nuc gate` run, the citation `src/budget.rs` holds, the `decides` of each rule and sensor of a moved clause among them `src/rules/budget_list.rs`, `src/rules/budget_size.rs`, `src/rules/docs_template_release.rs`, and `src/sense/review_binding.rs`, the reading of the successors in `src/rules/traceability_coverage.rs`, `nuc explain <ADR> [§n]` for a successor or a home, the contract test of `decides` in `tests/contract.rs`, the copies of template release v0.18.0 under `tests/support/`, and their tests
- **Supersedes:** [API-citations-follow-the-clause-home](API-citations-follow-the-clause-home.md)

## Context

The messages of `nuc` cite the template's `NUC-` ADRs with their clauses, such as
`(NUC-hooks-run-nuc §3, §4)` in `devcontainer/nuc:outdated`. Template release v0.18.0 holds
NUC-hooks-and-index-run-nuc, which supersedes that old ADR of the hooks. It keeps clauses 1 to 7
under the same numbers and adds clause 8, the driver of the ADR index.

`nuc` decides every template release from its floor on (API-floor-at-v0-16-0). So one binary
serves trees with either record. Which `NUC-` files a tree holds says which record it carries. The
shims of the hooks cite `NUC-checks-run-by-nuc` in the same way, and `traceability/sensor-tests`
asks the tree whether the file of that ADR exists.

Every citation of `nuc`'s own messages names a clause, but one. A finding that quotes the tree
quotes an identifier alone, such as `'NUC-hooks-run-nuc'`. Moving that quote too makes a finding
name an identifier the line does not hold. `docs/adr-refs` and `traceability/citations` then call
the successor superseded by itself. This repository's trial of `nuc upgrade v0.18.0` showed 77 such
findings on 2026-12-28. The maintainer chose that day that only `nuc`'s own citations move.

OPS-nuc-tools-governs-the-template moves the clauses that bind only the template's own repository
into `OPS-` ADRs of this repository. Its clause 1 names each moved clause and its home. Template
release v0.19.0 removes them from the `NUC-` text. It removes NUC-rule-text-is-budgeted and
NUC-template-bash-moves-into-nuc whole, and the old ADR of the hooks too. Other ADRs keep their
files and lose a clause or a bullet.

The code cites three of the moved clauses:

- `budget/list` and `budget/size` decide NUC-rule-text-is-budgeted §1, *Ratchet*. Their messages
  cite `(NUC-rule-text-is-budgeted)` without a clause, from the constant `ADR` of `src/budget.rs`.
  That ADR moves whole, to OPS-template-rule-text-is-budgeted, which keeps clause 1.
- `docs/template-release` decides NUC-releases-are-semver-tags §8 and cites it in its finding on
  a pending ADR. The clause moves to OPS-template-cuts-its-releases §4. Clause 4 of the old ADR
  stays, and the rule keeps deciding it.
- `nuc sense review-binding` decides NUC-decisions-are-proposed-then-accepted §4 and cites it in
  its report. Only the third bullet of that clause moves, to OPS-template-corrects-in-place §1. The
  clause keeps its number and its title, *Implementation*.

No message or `decides` of `nuc` cites the other moved clauses. Among them is every clause of
NUC-template-bash-moves-into-nuc. A `grep` of `src/` on 2026-12-31 found none.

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

API-citations-follow-the-clause-home decided all this from nuc 0.16.10 on. This ADR restates its
eleven clauses and its Enforcement. It restates its Out of scope less the coverage of the
successor, which the take-up of v0.18.0 did. The take-up of v0.19.0 into this repository
asks for changes, in `docs/plan/take-up-v0-19-0/spec.md`, questions 1 and 2:

- Its clause 4 lists only the ADRs moved whole that a message cites without a clause. So
  NUC-template-bash-moves-into-nuc is not in it, and `docs/adr-refs` cannot read one list of both.
- Its clause 11 holds each `NUC-` half of `decides` to a clause of an accepted ADR of the tree.
  After the take-up, `NUC-rule-text-is-budgeted §1` names no file. `NUC-releases-are-semver-tags §8`
  names a clause the file lacks.
- The halves must stay, so that trees of v0.16.0 to v0.18.0 keep their citations and
  `nuc explain`. Its Out of scope handed them to this take-up.
- The explain unit test reads its two copies of v0.18.0 from `docs/adr/`, and the take-up changes
  both files.
- One of its alternatives names the old ADR of the hooks outside a code span. Once v0.19.0 removes
  that file, `docs/adr-refs` fails the line, and a record in force keeps its words.

A change of a clause of an ADR in force of this repository is a supersession, not a narrowing.
The maintainer decided so on 2026-12-27, as DEV-checks-change-here-against-copies records, and
again for this ADR on 2026-12-31. `docs/adr-refs` reads no superseded ADR, so the old line stops
failing once this ADR replaces it.

The pass of a mention of an ADR moved whole in `docs/adr-refs` is a narrowing of a `NUC-` clause.
API-adrs-moved-whole-stay-named decides it and reads the list of clause 4 of this ADR.

## Decision

We will have `nuc` cite, and explain, the home in force of each `NUC-` clause it cites. That home
is the tree's `NUC-` ADR where it holds the clause, else a successor or the `OPS-` home.

1. **Citations.** `src/explain.rs` lists each successor that keeps clause numbers, with the ADR it
   supersedes and the last clause they share. A finding or a refusal of the rules `nuc check` and
   `nuc gate` run cites the successor in place of the old ADR.
   - It does so where `docs/adr/<successor>.md` is a file of the tree, and cites the old ADR where
     that file is missing.
   - A citation is the old identifier followed by a space and `§`, as every citation of `nuc`'s
     own messages is.
   - The identifier alone, such as one a finding quotes from the tree, stays as the tree holds it.
     Clause 6 names the one exception.
   - An identifier that holds the old one with an ASCII letter, a digit, or `-` beside it is no
     citation of it.
2. **`nuc explain`.** `nuc explain <successor>` lists what `nuc explain <old ADR>` lists, and so
   does `nuc explain <successor> §n` for each clause they share. For a clause beyond them it exits
   2, as for a clause no entry names.
3. **The table of successors.** The table holds `NUC-hooks-and-index-run-nuc` after
   `NUC-hooks-run-nuc`, clauses 1 to 7. A take-up of a template release adds a row for each
   successor that keeps clause numbers.
4. **The table of moved clauses and the list of ADRs moved whole.** `src/explain.rs` lists each
   moved clause that a message or a `decides` of `nuc` cites.
   - A row holds the `NUC-` ADR, the clause number, the clause's bold title, the `OPS-` home, and
     the home's clause. It holds these rows:

     | `NUC-` clause | Bold title | `OPS-` home |
     |---|---|---|
     | NUC-rule-text-is-budgeted §1 | Ratchet | OPS-template-rule-text-is-budgeted §1 |
     | NUC-releases-are-semver-tags §8 | the bold title of clause 8 | OPS-template-cuts-its-releases §4 |

   - Where a cell gives no title, the row holds the literal bold title the Context quotes, as
     v0.16.0 to v0.18.0 carry it.
   - A message or a `decides` that cites another moved clause adds its row in the same change.
   - The list of ADRs moved whole, `MOVED_WHOLE`, holds each `NUC-` ADR with its home. These are
     the ADRs that the table of clause 1 of OPS-nuc-tools-governs-the-template moves whole to one
     home.
   - It holds NUC-rule-text-is-budgeted with OPS-template-rule-text-is-budgeted, and
     NUC-template-bash-moves-into-nuc with OPS-template-bash-moves-into-nuc.
   - An ADR of the list has a row only where a message or a `decides` of `nuc` cites one of its
     clauses. NUC-template-bash-moves-into-nuc has none.
   - No `NUC-` ADR stands in both this table and the table of successors.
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
   as `(<NUC>)`, the identifier between parentheses.
   - It cites `(<OPS>)` where the ADR has a row, the base list is a file, and the tree holds no
     row's clause of that ADR.
   - An ADR of the list without a row keeps its `(<NUC>)` in every message. `cited` moves only the
     identifier of a row.
   - Every other occurrence without a clause stays.
   - The constant `ADR` of `src/budget.rs` keeps the `NUC-` identifier, and the shell moves it.
7. **One place.** `cited` in `src/shell/mod.rs` moves both kinds of citation in the findings and
   the refusal of a run. It reads `docs/adr/<NUC>.md` only for a message that holds a row's
   identifier, and each such file once per run. The rows of moved clauses go first, then the
   successors. Since the two tables share no ADR, the order changes no byte.
8. **Two homes in `decides`.** An entry of `decides` names one ADR and at most one clause. So a
   rule that decides a row's clause lists the `NUC-` clause and its `OPS-` home as two entries.
   - `budget/list` and `budget/size` list `NUC-rule-text-is-budgeted §1` and
     `OPS-template-rule-text-is-budgeted §1`.
   - `docs/template-release` adds `OPS-template-cuts-its-releases §4`.
   - `nuc explain <NUC> §n` and `nuc explain <OPS> §m` then both list the rule with its keys, with
     no lookup of their own.
9. **A moved bullet.** A rule or sensor that decides a moved bullet of a clause that stays keeps its
   citation. It only adds the home to its `decides`, and the table holds no row for it. So
   `nuc sense review-binding` keeps citing NUC-decisions-are-proposed-then-accepted §4 byte for
   byte, and adds `OPS-template-corrects-in-place §1` to its `decides`.
10. **Coverage.** `traceability/coverage` reads only the table of successors. A home of clause 4 is
    no `NUC-` ADR of the base list, so the table of moved clauses adds nothing to its count.
11. **The contract of `decides`.** One contract test holds each clause a rule decides to a clause
    of an accepted ADR. It holds the `OPS-` homes of clauses 4 and 9 too.
    - A row's `NUC-` half is held to its copy, whatever the tree holds.
    - It passes where the table of moved clauses holds its row. The copy of v0.18.0 of that `NUC-`
      ADR that clause 12 keeps must hold the clause under the row's title too.
    - Every other entry is held as before.
    - A second contract test holds that each rule whose `decides` names a row's `NUC-` clause names
      its home, and the reverse.
12. **The copies of v0.18.0.** The tests keep a copy of NUC-rule-text-is-budgeted and of
    NUC-releases-are-semver-tags as template release v0.18.0 holds them.
    - They lie under `tests/support/`, as clause 5 of TEST-copies-keep-foreign-identifiers asks.
    - The explain unit test and the contract test of clause 11 read them, and no file of
      `docs/adr/`.
    - A copy holds a clause where a line of its Decision starts with `n. **<title>.**`, compared as
      bytes, as in clause 5.
    - A row added later adds the copy of its `NUC-` ADR in the same change.
    - A copy names only ADRs that the tree holds or that clause 4 lists as moved whole. So
      `docs/adr-refs` reads no deleted identifier there, and the copy is not marked generated.

**Out of scope:**

- a clause a successor adds, such as clause 8 of `NUC-hooks-and-index-run-nuc`;
- the messages of `nuc hook` and of the shims, which cite no such ADR today;
- the reports of the sensors, which `cited` does not read;
- what the budget rules count on a derived tree, which API-budget-silent-on-derived-trees decides;
- what `docs/adr-refs` reads of a mention of an ADR moved whole, which
  API-adrs-moved-whole-stay-named decides.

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
  it lacks. Its docs check fails on the same identifier in its own files.
- **Cite both always** — the old ADR of the hooks "or its successor", or the `NUC-` clause and its
  `OPS-` home. But each message grows, and the reader has to know which record the tree carries.
  A tree on v0.18.0 would read other bytes than nuc 0.16.9 prints (Q-6).
- **A per-rule choice in each message** — each rule asks for the file. But three rules hold the
  same citation, and the refusals too, so one place in the shell serves them all.
- **Key a moved clause on the file alone** — the test of clause 1. But NUC-releases-are-semver-tags
  keeps its file when clause 8 leaves, so its trees on v0.19.0 would cite a clause they lack.
- **Key a moved clause on its number alone** — a scan for `8. `. But a record that loses clauses is
  renumbered, and another clause then answers to the number.
- **Move a citation wherever the file is missing, with no base list asked** — one test fewer. But
  the trees of the contract tests hold no template record, and their findings would change bytes.
- **A table of template releases in place of reading the tree** — one lookup. But nuc 0.16.10
  knows no release v0.19.0, and places such a tree at the newest release it knows. So it cannot
  tell the record by the release.
- **Narrow the old ADR instead of superseding it** — a short record. But clause 4 would be
  contradicted, and the maintainer holds such a change to be a supersession. The old line on the
  ADR of the hooks would also keep failing.
- **Give NUC-template-bash-moves-into-nuc a row** — one rule for the whole list. But a row names a
  clause and a title for a citation no message makes. The second test of clause 11 would then ask
  for a rule that decides it.
- **A second list for `docs/adr-refs`, beside `MOVED_WHOLE`** — no change here. But two lists of
  the same pairs would drift apart.
- **Drop the `NUC-` halves from `decides`** — the contract test would pass unchanged. But trees of
  v0.16.0 to v0.18.0 would lose `nuc explain` of a clause they hold.
- **Pass a row's `NUC-` half without a copy** — no file to keep. But a wrong title in a row would
  pass, while the copy holds the row to the text the trees carry.
- **Keep reading the copies from `docs/adr/`** — no move. But the take-up deletes one of them and
  drops clause 8 from the other.
- **Keep the copies in `src/testing.rs`** — beside the fixture texts. But a copy of an ADR is a
  document, and a file under `tests/support/` keeps it byte for byte.
- **Mark the copies `linguist-generated`** — `docs/adr-refs` would skip them. But every other docs
  rule would skip them too, and the copies of v0.18.0 name no deleted identifier today.

## Sources / Prior art

- hivevm/nuc-tools#270, the template's comment of 2026-12-28.
- `NUC-hooks-and-index-run-nuc` on the template's `main` at c4b6df38, which keeps clauses 1 to 7 of
  the old ADR of the hooks.
- The shims' citation of `NUC-checks-run-by-nuc`, and `traceability/sensor-tests`.
- hivevm/nuc-tools#300, the template's request to move its self-management out.
- The clause titles of NUC-rule-text-is-budgeted and NUC-releases-are-semver-tags at this
  repository's take-ups of v0.16.0 (0b0e3b21), v0.17.0 (2b4ee9c2), and v0.18.0 (7a210872).
- `docs/plan/template-governance/spec.md`, its sections *The citation*, *Two homes in `decides`*,
  and *A moved bullet*.
- `docs/plan/take-up-v0-19-0/spec.md`, questions 1 and 2, and its dry run of the take-up.
- The cut of v0.19.0 on hivevm/nuc, bd21c2a and de10b75, and the map of v0.19.0 in its hand-off.

## Consequences

- Positive: a tree on v0.18.0 reads citations of the ADRs in force, and one on v0.17.0 those of its
  own record.
- Positive: a tree on v0.19.0 reads, for each moved clause, the `OPS-` ADR that holds it now (G-6).
- Positive: every tree of v0.16.0 to v0.18.0 keeps its messages byte for byte (Q-6).
- Positive: `nuc explain` answers for either identifier.
- Positive: this repository takes up v0.19.0 with the `NUC-` halves of `decides` kept and their
  contract test green.
- Positive: one list names every ADR moved whole, for `cited` and for `docs/adr-refs`.
- Negative / trade-offs: two tables, one list, and two copies to keep at each take-up and each
  moved clause.
- Negative / trade-offs: a ported message that quotes a field of the tree with its clause still
  moves. An example is the `clause` finding of `docs/adr-supersessions` on
  `Extends: NUC-hooks-run-nuc §9`. Its text is the bash's, byte for byte, so it keeps its form.
- Negative / trade-offs: `cited` reads a file of the tree where it tested only for existence before.
  It reads only inside the tree (Q-12), and only for a message that cites a row.
- Negative / trade-offs: a title that the template rewrites in place moves the citation to the
  home, though the clause stayed.
- Follow-ups: the wording of `hooks/pin`, which still counts five hooks where the successor counts
  four. At the acceptance of this ADR, each citation of the old one moves to it, the `Verifies:`
  markers among them.

## Enforcement

The unit tests of `src/explain.rs` and `tests/contract.rs` must cite this ADR with
`Verifies: API-citations-name-the-clause-home`. They check:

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
- that each rule whose `decides` names a row's `NUC-` clause names its home, and the reverse;
- that `MOVED_WHOLE` holds the two ADRs of clause 4 with their homes;
- that each ADR of the list with a row has the same home in the table;
- that no row names NUC-template-bash-moves-into-nuc, and that `cited` leaves
  `(NUC-template-bash-moves-into-nuc)` byte for byte;
- that the test of the template copies reads the copies under `tests/support/` and no file of
  `docs/adr/`;
- that it fails a copy that drops a row's title;
- that the contract test of `decides` passes a `NUC-` half with a row whose copy holds its clause,
  on a tree without the file;
- that it fails a `NUC-` half without a row, by a case on a given entry.

The copied tables and the contract fixtures hold that every case that passed with nuc 0.16.9
still passes (Q-6).
