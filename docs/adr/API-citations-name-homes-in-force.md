# API-citations-name-homes-in-force: `nuc`'s own citations, and `nuc explain`, name the home that template releases from v0.19.0 on hold for each `NUC-` clause `nuc` cites, and the list of ADRs moved whole holds each one

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the list of ADRs moved whole in `src/explain.rs`, the citations in the findings and refusals of the rules `nuc check` and `nuc gate` run and of `nuc budget`, the citation `src/budget.rs` holds, the `decides` of each rule and sensor of a moved clause among them `src/rules/budget_list.rs`, `src/rules/budget_size.rs`, `src/rules/docs_template_release.rs`, and `src/sense/review_binding.rs`, each `decides` and message that cited the old ADR of the hooks, what `src/rules/traceability_coverage.rs` counts for another ADR, `nuc explain <ADR> [§n]` for a successor or a home, the contract test of `decides` in `tests/contract.rs`, the move of the citations in `cited` of `src/shell/mod.rs` and the tables of successors and of moved clauses in `src/explain.rs` that it removes, the copies of template release v0.18.0 under `tests/support/` that it removes and the copy of v0.19.0 there, and their tests
- **Supersedes:** [API-citations-name-the-clause-home](API-citations-name-the-clause-home.md)

## Context

The messages of `nuc` cite the template's `NUC-` ADRs with their clauses, such as
`(NUC-hooks-run-nuc §3, §4)` in `devcontainer/nuc:outdated`. Template release v0.18.0 holds
NUC-hooks-and-index-run-nuc, which supersedes that old ADR of the hooks. It keeps clauses 1 to 7
under the same numbers and adds clause 8, the driver of the ADR index.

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

While `nuc` decided v0.16.0 to v0.18.0, one binary served trees with either record.
API-citations-name-the-clause-home therefore moved each citation by the tree. It kept a table of
successors and a table of moved clauses in `src/explain.rs`. `cited` in `src/shell/mod.rs` moved
a citation where the tree held the successor's file, or held the base list and not the moved
clause. It kept the `NUC-` half of each moved clause in `decides`, and copies of two ADRs of
v0.18.0 under `tests/support/` to hold those halves to. A tree that lacked the base list kept the
`NUC-` citation, as the contract tests of `tests/check.rs` do.

**The floor.** API-floor-at-v0-19-0 raises the floor of `nuc` to template release v0.19.0, from
`nuc` 0.19.0 on. Every base from v0.19.0 on holds NUC-hooks-and-index-run-nuc and no old ADR of
the hooks. It holds no NUC-rule-text-is-budgeted, and its NUC-releases-are-semver-tags has no
clause 8. The trees of v0.19.0 and v0.20.0 read at their tags hold exactly this. Their
NUC-decisions-are-proposed-then-accepted keeps clause 4 under its title *Implementation*.
`docs/base-blobs` fails an edited base. So every tree `nuc` 0.19.0 decides, with its base as its
release ships it, reads the same homes. The moves of `cited` change no byte there. Only trees
before v0.19.0, or a tree without a template record, read the fallbacks.

DEV-own-clauses-change-by-supersession §1 has an ADR that changes a clause of this repository
supersede the ADR that holds it, restated whole. This ADR restates
API-citations-name-the-clause-home whole. Each clause keeps its number. What the floor changes:

- clause 1: `nuc` cites NUC-hooks-and-index-run-nuc itself, and moves no citation by the tree;
- clause 2: `nuc explain` reads the successor as any ADR;
- clause 3: no table of successors;
- clause 4: no table of moved clauses. The list of ADRs moved whole stays, since
  API-adr-refs-reads-qualified-homes §2 reads it;
- clauses 5 and 6: `nuc` cites the `OPS-` home of a moved clause itself, on every tree;
- clause 7: `cited` moves nothing, so it goes;
- clause 8: `decides` names the `OPS-` home alone. The `NUC-` half served trees before v0.19.0;
- clause 10: no ADR counts for another in `traceability/coverage`;
- clauses 11 and 12: the contract of `decides` holds every entry as before. No copy of v0.18.0
  stays.

Clause 9 stays as it reads: the moved bullet leaves its clause in every release `nuc` decides.

The pass of a mention of an ADR moved whole in `docs/adr-refs` is a narrowing of a `NUC-` clause.
API-adr-refs-reads-qualified-homes decides it and reads the list of clause 4 of this ADR.

## Decision

We will have `nuc` cite, and explain, the home of each `NUC-` clause it cites as template releases
from v0.19.0 on hold it. That home is the `NUC-` ADR of those releases where it holds the clause,
else its `OPS-` home.

1. **Citations.** A finding, a refusal, and an entry of `decides` of `nuc` cite a `NUC-` clause
   by the ADR that holds it in template release v0.19.0.
   - They cite NUC-hooks-and-index-run-nuc wherever they cited the old ADR of the hooks, with the
     same clause numbers, 1 to 7.
   - They cite the `OPS-` home of a moved clause in place of the `NUC-` clause, as clauses 5, 6,
     and 8 decide.
   - `nuc` moves no citation by the tree. A message holds the citation the code writes, whatever
     `NUC-` files the tree holds.
   - An identifier alone that a finding quotes from the tree stays as the tree holds it.
2. **`nuc explain`.** `nuc explain NUC-hooks-and-index-run-nuc [§n]` lists each rule and sensor
   whose `decides` names it, as for any ADR.
   - The old ADR of the hooks and a moved `NUC-` clause are ADRs no entry names. `nuc explain`
     exits 2 on them, as API-command-line-explains-clauses §10 decides.
3. **No table of successors.** `nuc` carries no table of successors.
   - A later template release may supersede a `NUC-` ADR that `nuc` cites. While `nuc` still
     decides a release with the old ADR, an ADR of this repository must decide those citations.
4. **The list of ADRs moved whole.** `src/explain.rs` carries no table of moved clauses. The list
   of ADRs moved whole, `MOVED_WHOLE`, holds each `NUC-` ADR with its home.
   - These are the ADRs that the table of clause 1 of OPS-nuc-tools-governs-the-template moves
     whole to one home.
   - It holds NUC-rule-text-is-budgeted with OPS-template-rule-text-is-budgeted, and
     NUC-template-bash-moves-into-nuc with OPS-template-bash-moves-into-nuc.
5. **The citation of a moved clause.** A message that decides a moved clause cites its `OPS-` home
   and the home's clause.
   - The finding of `docs/template-release` on a pending ADR cites
     OPS-template-cuts-its-releases §4.
   - Its other findings keep their citations of NUC-releases-are-semver-tags §1 and §4, which
     every release from v0.19.0 on holds.
6. **A citation without a clause.** A message of the budget rules and of `nuc budget` cites
   `(OPS-template-rule-text-is-budgeted)`, on every tree.
   - The constant `ADR` of `src/budget.rs` may keep the `NUC-` identifier for the list of
     clause 4. No message cites it.
   - A message that cites an ADR of the list of clause 4 without a clause cites its home.
7. **No move in the shell.** The shell moves no citation of a finding or a refusal. `cited` of
   `src/shell/mod.rs` reads no `NUC-` file for a citation.
8. **One home in `decides`.** An entry of `decides` names one ADR and at most one clause. A rule
   that decides a moved clause names its `OPS-` home alone.
   - `budget/list` and `budget/size` name `OPS-template-rule-text-is-budgeted §1`.
   - `docs/template-release` names `NUC-releases-are-semver-tags §4` and
     `OPS-template-cuts-its-releases §4`.
   - `nuc explain <OPS> §m` then lists the rule with its keys, with no lookup of its own.
9. **A moved bullet.** A rule or sensor that decides a moved bullet of a clause that stays keeps its
   citation. It only adds the home to its `decides`. So `nuc sense review-binding` keeps citing
   NUC-decisions-are-proposed-then-accepted §4 byte for byte, and adds
   `OPS-template-corrects-in-place §1` to its `decides`.
10. **Coverage.** `traceability/coverage` counts no ADR by the markers of another. A home of clause
    4 is no `NUC-` ADR of the base list, so it adds nothing to the count.
11. **The contract of `decides`.** One contract test holds each clause a rule decides to a clause
    of an accepted ADR of this repository. It holds the `OPS-` homes of clauses 8 and 9 too.
    - No entry names a `NUC-` ADR that this repository's record lacks.
    - A second contract test holds that no `decides` names a moved `NUC-` clause.
12. **No copies of v0.18.0.** The tests keep no copy of a `NUC-` ADR of template release v0.18.0.
    - A test that reads the record of the floor reads the copy of v0.19.0 under `tests/support/`.

**Out of scope:**

- a clause a successor adds, such as clause 8 of NUC-hooks-and-index-run-nuc;
- the messages of `nuc hook` and of the shims, which cite no such ADR today;
- the reports of the sensors, which `cited` does not read;
- what the budget rules count on a derived tree, which API-budget-silent-on-derived-trees decides;
- what `docs/adr-refs` reads of a mention of an ADR moved whole, which
  API-adr-refs-reads-qualified-homes decides;
- the citations of a later template release that moves or supersedes a clause `nuc` cites, which
  an ADR of this repository decides with that take-up.

## Latitude

None.

## Alternatives considered

- **Move each citation by the tree, as before** — what API-citations-name-the-clause-home decided.
  A tree before v0.19.0 would keep its bytes. But `nuc` refuses such a tree from the floor on, and
  every tree it decides reads the homes this ADR cites. The tables, the move, and the copies would
  serve no tree.
- **Keep the tables empty, with the move in the shell** — the next template release that moves a
  clause adds a row. But no release `nuc` knows moves one, and code kept for a later need is not
  the simplest thing
  ([`AGENTS.md` §1](../../AGENTS.md#1-principles)).
  The ADR of that take-up can bring the move back.
- **Keep the `NUC-` halves in `decides`** — `nuc explain NUC-rule-text-is-budgeted §1` still
  answers. But no tree `nuc` decides holds that ADR, and the contract test would need the copies
  of v0.18.0 to hold the halves to.
- **Keep the fallback for a tree without the base list** — the contract trees of `tests/check.rs`
  keep their bytes. But a tree of a template release carries the base list, and `docs/base-blobs`
  fails a tree that drops it. The fallback would serve test trees alone.
- **Move every occurrence of the old identifier** — what nuc 0.16.2 and 0.16.3 did, under the first
  form of clause 1. A finding then quotes the tree wrongly, and calls the successor superseded
  by itself.
- **Cite both always** — the old ADR of the hooks "or its successor", or the `NUC-` clause and its
  `OPS-` home. But each message grows, and no tree `nuc` decides holds the old ADR.
- **A second list for `docs/adr-refs`, beside `MOVED_WHOLE`** — no change here. But two lists of
  the same pairs would drift apart.
- **Drop `MOVED_WHOLE` with the tables** — one list fewer. But
  API-adr-refs-reads-qualified-homes §2 reads it to pass a mention of an ADR moved whole, on every
  tree from v0.19.0 on.
- **Narrow the old ADR instead of superseding it** — a short record. But its clauses would be
  contradicted, and the maintainer holds such a change to be a supersession.

## Sources / Prior art

- hivevm/nuc-tools#270, the template's comment of 2026-12-28.
- hivevm/nuc-tools#300, the template's request to move its self-management out.
- API-citations-name-the-clause-home, which this ADR restates.
- API-floor-at-v0-19-0, and the maintainer's decision of 2027-01-01 that everything before v0.19.0
  may go.
- The trees of template releases v0.19.0 and v0.20.0, read at their tags on 2027-01-01: their
  `docs/adr/` holds NUC-hooks-and-index-run-nuc and no old ADR of the hooks, no
  NUC-rule-text-is-budgeted, and no clause 8 of NUC-releases-are-semver-tags. Their
  NUC-decisions-are-proposed-then-accepted holds clause 4, *Implementation*.
- `src/explain.rs`, `cited` of `src/shell/mod.rs`, and the `decides` of the rules of clause 8, at
  fe6be2c5 of `main`.
- The cut of v0.19.0 on hivevm/nuc, bd21c2a and de10b75, and the map of v0.19.0 in its hand-off.

## Consequences

- Positive: a tree of v0.19.0 or later reads, for each moved clause, the `OPS-` ADR that holds it
  now (G-6), and the ADR of the hooks its record holds.
- Positive: every tree of v0.19.0 or later with its base as shipped keeps its messages byte for
  byte (Q-6).
- Positive: no table, no move in the shell, and no copy to keep at each take-up.
- Positive: one list names every ADR moved whole, for `docs/adr-refs`.
- Positive: the code names NUC-hooks-and-index-run-nuc as it stands, not an identifier spelt in
  two parts.
- Negative / trade-offs: a tree whose base lacks the successor's file, or holds a moved clause,
  reads citations of a record it does not hold. `docs/base-blobs` fails that tree already.
- Negative / trade-offs: a tree without the base list, such as a contract tree of
  `tests/check.rs`, reads `(OPS-template-rule-text-is-budgeted)` where `nuc` 0.16.15 prints
  `(NUC-rule-text-is-budgeted)`.
- Negative / trade-offs: `nuc explain` of the old ADR of the hooks, or of
  NUC-rule-text-is-budgeted, exits 2. A reader of an older record reads the successor or the home.
- Negative / trade-offs: a later template release that moves a clause `nuc` cites needs an ADR of
  its own, while `nuc` decides the release before it.
- Follow-ups: at the acceptance of this ADR, each citation of the old one moves to it, the
  `Verifies:` markers among them.

## Enforcement

The unit tests of `src/explain.rs`, `tests/check.rs`, and `tests/contract.rs` must cite this ADR
with `Verifies: API-citations-name-homes-in-force`. They check:

- that a finding of `hooks/pin` and of `devcontainer/nuc` cites NUC-hooks-and-index-run-nuc, on a
  tree with its file and on one without it;
- that an occurrence without a clause that a finding quotes from the tree stays;
- that `nuc explain NUC-hooks-and-index-run-nuc §n` lists the rules that decide clause n, for each
  clause from 1 to 7 that a rule decides;
- that on the copy of template release v0.19.0 under `tests/support/`, each finding of the budget
  rules and of `docs/template-release` is byte for byte what `nuc` 0.16.15 prints;
- that on a tree without `docs/adr/NUC.blobs`, the budget findings cite
  `(OPS-template-rule-text-is-budgeted)`;
- that on a tree that holds `docs/adr/NUC-rule-text-is-budgeted.md` with clause 1, the budget
  findings cite `(OPS-template-rule-text-is-budgeted)`;
- that the finding of `docs/template-release` on a pending ADR cites
  OPS-template-cuts-its-releases §4, on a tree whose NUC-releases-are-semver-tags holds clause 8
  too;
- that `nuc explain OPS-template-rule-text-is-budgeted §1` lists `budget/list` and `budget/size`
  with their keys;
- that `nuc explain OPS-template-corrects-in-place §1` lists `review-binding`, whose report keeps
  its citation;
- that `MOVED_WHOLE` holds the two ADRs of clause 4 with their homes;
- that the contract test of `decides` holds every entry to a clause of an accepted ADR of this
  repository;
- that no `decides` names NUC-rule-text-is-budgeted or NUC-releases-are-semver-tags §8.

The copied tables and the contract fixtures hold that every case that passed with nuc 0.16.15
still passes (Q-6). The trees without the base list of the fifth item are the exception.
