# TEST-template-tables-v0-14-2: The rules are tested against copies of the template's fixture tables of the newest release `nuc` ports, each pinned by its blob, with every case that does not agree listed as pending on a ticket, as not ported, or as decided by an ADR in force, and no copy of a self-test of a release before v0.14.2

- **Status:** 🟢 accepted
- **Date:** 2026-12-21
- **Deciders:** Markus Brigl
- **Applies to:** the copies of the template's fixture tables under `tests/tables/`, their blob list `tests/tables.blobs`, the list of cases that do not agree `tests/tables.cases`, the runner `tests/tables.rs`, the check of the blobs in `scripts/check-parity.sh`, and the list of copied self-test cases `tests/bash_cases.tsv` with its test `tests/bash_cases.rs`
- **Supersedes:** [TEST-template-tables-alone](TEST-template-tables-alone.md)

## Context

G-1 and Q-2 ask that a rule report what the bash check of the release a tree carries reports. The
parity harness decides that on the trees of its corpus and the variants derived from them
([TEST-parity-corpus-v0-14-2](TEST-parity-corpus-v0-14-2.md)), so a case that no tree shows
goes undecided.

From release v0.9.1 on, the template keeps the cases of its checks in fixture tables under
`scripts/fixtures/`. Each case builds a tree from steps on a base fixture its table's header spells
out, and expects an exit and the key and subjects of each finding, never wording. Every finding of
`nuc` names the same key ([API-command-line-with-branch](API-command-line-with-branch.md)), so `nuc`
can run the template's own cases. A table changes with each release, and the cases of one release
describe that release's checks. Today `tests/tables/` holds nine tables of v0.14.2, the release
`tests/tables.blobs` names: those of eight checks, the GitHub adapter's among them, and that of the
plain-rules sensor.

The tests build their repositories through the real git CLI under a cleared environment
([TEST-fixtures-with-own-home](TEST-fixtures-with-own-home.md)). Q-11 keeps the checks off the
network, and the tests run offline but for the parity harness, which fetches its corpus into a
cache. Q-7 forbids `nuc` to run repository content; the steps of `check-shell.txt` write scripts,
which a rule of `nuc` reads and never runs. An ADR identifier inside a copy of a template release is
not a citation of this record
([TEST-copies-keep-old-identifiers](TEST-copies-keep-old-identifiers.md)).

Some cases of the tables cannot agree, and no ticket ports them. A case of a tree without a README
expects a finding where `nuc` refuses such a tree. Cases on a tree whose README names v0.1.0,
v0.2.0, or v0.8.1 expect the checks of the table's release. `nuc` refuses those trees, since they
name a release before the earliest it decides
([API-releases-from-v0-14-2](API-releases-from-v0-14-2.md)). None of them is a gap
a ticket closes, nor a rule `nuc` leaves to the bash. `tests/tables.cases` lists them, and every
other case that does not agree, with its ADR or its reason.

All of this was first decided with the cases of the bash self-tests of v0.8.1 kept for the releases
before the tables. The rules copied those cases into their unit tests, and `tests/bash_cases.rs`
held the unit tests to their list. The record before this one, TEST-template-tables-alone, kept
that decision and changed the two points below. This ADR keeps that record and changes one point
more: the floor of clause 5 moves from v0.11.0 to v0.14.2, the earliest release `nuc` decides from
2026-12-20 on. The parity harness then holds no tree of a release before v0.14.2 for the checks, so
clause 5 no longer names those releases, and no copy of a self-test of one stays.

- **No copy of a self-test of a release before v0.11.0 stays.** The maintainer raised the earliest
  release `nuc` decides to v0.11.0 on 2026-12-13, so no rule checks a tree of v0.8.1 any more. This
  ADR raises that bound to v0.14.2.
- **The scope follows the copies `tests/tables.blobs` already pins.** The first decision left the
  table of `check-devcontainer.sh`, the table of the plain-rules sensor, and the inline cases of a
  self-test out of scope. Since then the port of the Dev Container check and of the sensor added
  both tables, and the runner runs the sensor for its table. The hooks pin check of v0.12.0 kept its
  cases inline, and `tests/bash_cases.rs` held them. At the release of the copies, that check has a
  table as well, and the list of inline cases is empty. Clauses 1, 3, and 5 name these, so the
  record says what the tests already do.

## Decision

We will test the rules against copies of the template's fixture tables of the newest release `nuc`
ports. Each copy is pinned by its blob at that release's tag. A runner builds each case's tree and
compares keys and subjects. Every case that does not agree is listed in one of three ways:

- pending on the ticket that ports it;
- not ported, with its reason;
- decided by the ADR in force that decides it otherwise, with its reason.

1. **The copies.**
   - `tests/tables/` holds the tables of the template's checks that `nuc` ports, and of its sensors
     that `nuc` ports and that keep a table.
   - Each copy is byte for byte the table at the tag of the newest release `nuc` ports.
   - A port of a later release replaces them in the change that adds the release. The tables of an
     older release are not kept.
2. **The pin.**
   - `tests/tables.blobs` names, per line, the release, the blob of a table at its tag, and its
     file under `tests/tables/`.
   - The runner fails on a copy whose blob differs from its line, and on a copy or a line without
     the other.
   - `scripts/check-parity.sh` reads the release's tag from the template's repository in its cache.
     It fetches the tag where the cache lacks it.
   - It fails where the tag holds another blob at that path, or where it cannot read the tag.
   - It needs no tree of that release pinned in the corpus, since the copies may lead the pins while
     a port is under way.
3. **The runner.**
   - For each case, it builds the tree the table's header and the case's steps describe, through
     the real git CLI.
   - It runs the rules of `nuc`, or the sensor of the table, as the release of the copies.
   - It compares the exit and each expected key and subject, by the reading the table's header
     gives.
   - It runs no step that the table's header does not describe, and no script a step writes.
4. **The cases that do not agree.** `tests/tables.cases` lists each case of a copy that does not
   agree, by its table and name, with its rule and one of:
   - `pending <ticket>`, the path of the ticket under `docs/plan/` that ports it;
   - `not ported <reason>`, for a case of a rule `nuc` leaves to the bash;
   - `decided by <ADR> <reason>`, for a case whose expectation an ADR in force decides otherwise for
     `nuc`: the ADR's identifier, then why it decides the case so.

   The runner fails on each of the following:
   - a case that neither agrees nor is listed;
   - a listed case that agrees;
   - a line that names no case of a copy;
   - a pending case whose ticket file is gone;
   - a decided case whose ADR has no file under `docs/adr/` or is not accepted.

   A case that agrees for a reason other than the template's stands in no list.
5. **The releases before.** The parity harness holds each release from v0.14.2 up to the newest on
   its pinned trees.
   - No copy of the cases of a bash self-test of a release before v0.14.2 stays.
   - A self-test may keep its cases inline and have no table. A list of its cases at the release
     that brings it may then stand beside a test. That test holds the unit tests to the list.

**Out of scope:**

- the tables of checks `nuc` does not port;
- which rules `nuc` ports.

## Latitude

None.

## Alternatives considered

- **Keep clause 5 at v0.11.0** — what TEST-template-tables-alone decided on 2026-12-13. But the
  parity harness no longer holds those releases for the checks, and `nuc` refuses their trees, so
  the clause would name a guarantee nothing keeps.
- **Keep the copies of the self-tests of v0.8.1** — what this record decided first, on 2026-11-15. A
  rule stays held to the cases of the releases before the tables. But `nuc` decides no release
  before v0.11.0 any more, so those cases test behaviour no tree reaches.
- **The cases pending on a ticket for good** — what the first ADR on the tables allowed, accepted on
  2026-11-15, which knew only `pending` and `not ported`. No new status, but a pending case says a
  port will make it agree, and the runner would fail once the ticket's file is gone.
- **The cases as not ported** — no new status, but `not ported` says the rule is the bash's,
  while `nuc` ports `docs/template-release` and `docs/base-blobs` and decides these cases on
  purpose.
- **The copies edited, the cases deleted** — nothing to list, but a copy would no longer be
  the template's blob, and the pin is what keeps it so.
- **A decided case without a reason, the ADR alone** — shorter, but the line would not say which
  part of the ADR decides the case, and a reader would open the ADR to find it.
- **The ADR left to review, unchecked by the runner** — simpler, but a case would stay decided by an
  ADR that was superseded, which no one notices until the next port.
- **Cases that agree by chance listed too** — a record of each, but the runner would then accept a
  listed case that agrees, and lose the check that ends a pending case.
- **The tables of every release whose tables changed** — each release held to its own cases, but
  several copies of mostly the same cases to keep, one more with each release, where the parity
  corpus already pins a tree of each release.
- **The tables read from the corpus's cache of the template** — no copy to keep, but the tests then
  need the network to fill the cache, and `cargo test` would depend on the harness having run.
- **The pin checked offline only** — no network, but whether the blob is the template's would rest
  on the review alone.
- **Pending cases without a ticket, each with a reason** — flexible, but a gap would stay unseen
  once the work that left it ends.
- **The cases copied into unit tests, as up to v0.8.1** — no runner to keep, but each case
  rewritten by hand, its key and subjects read off the table, for 250 cases and again with every
  release.
- **The parity harness alone** — no copy and no runner, but a case no tree of the corpus shows
  stays undecided, and a variant per case would grow the corpus run by the cases.

## Sources / Prior art

- The template's fixture tables under `scripts/fixtures/` at v0.14.2, whose headers give the form of
  a case and the base fixture, and `tests/tables.blobs`, which pins the copies.
- `tests/bash_cases.rs` and `tests/bash_cases.tsv`: the list of inline cases, empty at the release
  of the copies.
- The tag message of the template's v0.9.1: the fixture tables expect keys and data, never wording.
- `tests/tables.cases`, whose decided cases name the ADR that decides them.
- `git hash-object`, which computes the blob of a file as git stores it.

## Consequences

- Positive: each rule is held to the template's own cases, beyond what the corpus shows (G-1, Q-2),
  without a case rewritten by hand. A copy edited by hand or left behind its release is caught, and
  so is a gap that outlives its ticket. A case `nuc` decides otherwise on purpose names the ADR
  that decides it, and stays checked against that ADR's status. The tests stay offline (Q-11).
- Positive: the unit tests that copy a case of a release before v0.14.2 go with the behaviour they
  test, and the lists of those cases go with them.
- Negative / trade-offs: the runner has to read every step the tables describe, and a release that
  adds a step needs the runner to learn it. The copies are files of the template inside this
  repository, replaced with each release. The pin's tie to the template is checked only where the
  parity harness runs. An older release's cases that a later release changed are held only by its
  tree in the corpus.
- Follow-ups: whether the empty list of inline cases and its test go.

## Enforcement

`tests/tables.rs` must cite this ADR with a `Verifies:` marker. It fails on each of the following:

- a copy whose blob differs from `tests/tables.blobs`;
- a copy or a line of that list without the other;
- a case that neither agrees nor is listed in `tests/tables.cases`;
- a listed case that agrees;
- a line of that list that names no case;
- a pending case whose ticket file does not exist;
- a decided case whose ADR has no file under `docs/adr/` or whose status is not accepted.

`scripts/check-parity.sh` fails where it cannot read the release's tag of the template. It also
fails where a blob of `tests/tables.blobs` is not the blob of its table at that tag.
`scripts/test-check-parity.sh`
decides both.

`tests/bash_cases.rs` must cite this ADR with a `Verifies:` marker. It fails on a list under
`tests/bash_cases/` frozen at a release before v0.14.2.
