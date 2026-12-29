# TEST-copied-tables-record-the-bash: The rules are tested against the copies of the fixture tables of the last runner of v0.15.0, the record of the bash, each pinned by its blob, with every case that does not agree listed as pending, as not ported, or as decided by an ADR in force; no parity harness runs

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the copies of the template's fixture tables under `tests/tables/`, their blob list `tests/tables.blobs`, the list of cases that do not agree `tests/tables.cases`, the runner `tests/tables.rs`, the list of copied self-test cases `tests/bash_cases.tsv` with its test `tests/bash_cases.rs`, the mark of the copies in `.gitattributes`, the copy of the last runner `tests/runners/check-all.v0-15-0`, any parity harness, its corpus, variants, map from bash messages to rule IDs, or take-up replay, any table `[[check]]` of `nuc.toml` or job of `.github/workflows/parity-and-platforms.yml` that runs one, and every clause of another ADR in force that names the harness

## Context

Up to template release v0.15.0, a parity harness ran the bash and `nuc` on a corpus of pinned trees
and on variants, and failed on any difference. Its last corpus held one tree, the last runner of
v0.15.0. Template release v0.16.0 ships no bash, and `nuc` refuses a tree below it
([API-floor-at-v0-16-0](API-floor-at-v0-16-0.md)). So there is no bash left to compare with. The
maintainer decided on 2026-12-26 that the harness goes entirely and that the copied tables stay as
the record of the bash.

The harness held more than the comparison of checks. Its scenarios compared `nuc branch` with the
template's scripts, `nuc sense` with the bash sensors, and `nuc upgrade` with this repository's own
take-ups of template releases. The copies hold none of these. The contract tests of `nuc branch`,
`nuc sense`, and `nuc upgrade` hold them instead.

G-1 and Q-2 ask that a rule report what the last bash reports, but where an ADR of this repository
moves it. The copies are what keeps that.

Template release v0.15.0 ships no `scripts/` (issue #203), so no table of its checks lies at its
tag. Its last runner, the template's `main` at ebf7c7a7, carries the tables `nuc` decides the bash
by ([DEV-checks-change-here-against-copies](DEV-checks-change-here-against-copies.md)). Among them
is the table of the GitHub adapter with the cases of hivevm/nuc#148, which no tag will ever hold.
The copies are pinned at that commit. The maintainer decided so on 2026-12-23. The pin moved on
2026-12-24 to the template's two commits that prepare the tree without scripts, 8eaa992b and then
ebf7c7a7. They change no table and no file a copy is taken from, so the copies stand as they were
taken at e3be5dd2.

From release v0.9.1 on, the template kept the cases of its checks in fixture tables under
`scripts/fixtures/`. Each case builds a tree from steps on a base fixture its table's header spells
out. It expects an exit and the key and subjects of each finding, never wording. Every finding of
`nuc` names the same key
([API-command-line-explains-clauses](API-command-line-explains-clauses.md)), so `nuc` can run the
template's own cases.

The tests build their repositories through the real git CLI under a cleared environment
([TEST-fixtures-keep-own-home](TEST-fixtures-keep-own-home.md)). Q-11 keeps the checks off the
network. Q-7 forbids `nuc` to run repository content; the steps of `check-shell.txt` write
scripts, which a rule of `nuc` reads and never runs. An ADR identifier inside a copy of a template
release is not a citation of this record
([TEST-copies-keep-foreign-identifiers](TEST-copies-keep-foreign-identifiers.md)).

## Decision

We will test the rules against the record of the bash, and run no parity harness. The record is
the copies of the fixture tables of the last runner of v0.15.0. Each copy is pinned by its blob. A
runner builds each case's tree and compares keys and subjects. Every case that does not agree is
listed in one of three ways:

- pending on the ticket that ports it;
- not ported, with its reason;
- decided by the ADR in force that decides it otherwise, with its reason.

1. **The copies.**
   - `tests/tables/` holds the tables of the template's checks that `nuc` ports, and of its sensors
     that `nuc` ports and that keep a table.
   - Each copy is byte for byte the table at the commit of the last runner of v0.15.0, ebf7c7a7 of
     the template's `main`.
   - No later release ships a table, so no copy replaces them. They are the record of the bash.
2. **The pin.**
   - `tests/tables.blobs` names, per line, the release, the blob of a table at that commit, and its
     file under `tests/tables/`. Its header names the commit.
   - The runner fails on a copy whose blob differs from its line, and on a copy or a line without
     the other.
   - No check reads the template's repository for the copies. They were checked against the commit
     when they were taken, and the blobs hold them since.
   - `.gitattributes` marks each copy under `tests/tables/`, and the copy of the last runner
     `tests/runners/check-all.v0-15-0`, `linguist-generated`. A copy keeps the identifiers of the
     bash it records, as TEST-copies-keep-foreign-identifiers §2 asks. A later template release may
     supersede the ADR such an identifier names, and the line must not fail `docs/adr-refs` then.
     The rule exempts a marked file from `inactive`. Whether it also exempts one from `unmatched`,
     where a release deletes the ADR's file, is the rule's to decide, not this ADR's.
   - This is not the case API-budget-counts-and-lowers rejects for `docs/budget.txt`. That list
     is this repository's own text. It names the ADRs in force and drops the line of one
     superseded, so the mark would hide a line that must go. A copy is not this repository's text.
     No hand edits it, as no hand edits a file a tool writes, and its blob holds it. Every rule
     that honours the mark then leaves it out, and rightly: no rule of this repository's prose
     reads another record's words.
3. **The runner.**
   - For each case, it builds the tree the table's header and the case's steps describe, through
     the real git CLI.
   - It runs the rules of `nuc`, or the sensor of the table, as a tree of the earliest release
     `nuc` decides. A tree of that release is checked as the last runner of v0.15.0 checked a tree.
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
5. **The parity harness.** No parity harness runs, with all it compared.
   - No corpus, variants, cache, map of messages, or comparison of a harness stands in this
     repository.
   - No scenario compares the hooks, `nuc branch`, `nuc sense`, or a take-up with bash.
   - No table `[[check]]` of `nuc.toml` runs a harness, and no job of CI does. No stamp of one is
     kept.
   - No test of this repository runs the bash of a template release.
6. **The clauses that name the harness.** Some clauses of other ADRs in force name the harness.
   They name its corpus, a row, its variants, its job, its check, its self-test, or its stamp.
   Those words hold no duty, as the floor voids the clauses of old releases. The rest of each
   clause stands as it reads.
   - These are all of them: the item *Parity* of API-sensors-ported-or-own,
     API-floor-at-v0-16-0 §8, and API-tests-kept-reads-every-ignore §5.
   - A clause whose duty would have to change in its words, not only lose them, is not voided here.
     An ADR that supersedes its ADR changes it.

**Out of scope:**

- the tables of checks `nuc` does not port;
- which rules `nuc` ports;
- the release before which `nuc` refuses a tree, a decision of its own;
- the list of copied self-test cases `tests/bash_cases.tsv` and its test, which
  API-floor-at-v0-16-0 decides;
- the jobs of CI beside the harness, which OPS-toolchain-checks-held-without-parity decides.

## Latitude

None.

## Alternatives considered

- **Copies of the tables of the newest release `nuc` ports, pinned at its tag** — what
  an earlier ADR decided on 2026-12-21. Template release
  v0.15.0 ships no table at its tag, so an earlier ADR pinned the copies at
  its last runner, as clauses 1 and 2 carry.
- **A harness on the pinned trees of the releases from v0.14.2 on, with v0.11.1 for the hook
  scenarios, and on variants of them** — what an earlier ADR decided on 2026-12-21.
  It compared every port with the bash on real trees, as a required check. It
  did not stand once the floor refused those trees and no release shipped bash.
- **The last runner of a release without scripts added to the corpus, pinned by its commit, and its
  tag merging it or its hand-off** — what three earlier ADRs decided. The last runner stays as the
  commit the copies are taken from. The tag of a release holds no bash to compare with.
- **Keep the harness on the last runner of v0.15.0, as a declared check** — what
  an earlier ADR decided. A port would still be
  compared with bash on a real tree. But the floor refuses that tree, and every push would pay a
  CI job for a comparison with a bash no supported release ships.
- **Keep the harness's scenarios of `nuc branch`, `nuc sense`, and the take-ups** — they test more
  than the checks. But each compares a command with a script no release ships, or replays a
  take-up the contract tests of `nuc upgrade` hold on fixtures. The maintainer chose to remove the
  harness entirely.
- **Delete the copies too** — nothing of the bash left to keep. But the copies are the one record of
  what the last bash decided, and DEV-checks-change-here-against-copies needs a reference to name
  a change against.
- **Keep the check of the pin against the template's commit** — the copies stay tied to the
  template. But it needs the network and a cache, both of which went with the harness, and the
  copies never move again.
- **A successor of each ADR that names the harness** — each would read clean. But a successor of an
  ADR that only loses the harness's words would rewrite the record for one word. Clause 6 voids
  those words, as the floor voids the clauses of old releases, and supersedes only where a duty
  changes.
- **Clause 6 reads every clause anew, the copies in place of the harness** — what the first draft
  of this ADR did. But that changes the duty of clauses in force, and
  NUC-decisions-are-proposed-then-accepted §6 has a project change one only by superseding it.
- **The copies edited, the cases deleted** — nothing to list, but a copy would no longer be
  the template's blob, and the pin is what keeps it so.
- **A decided case without a reason, the ADR alone** — shorter, but the line would not say which
  part of the ADR decides the case, and a reader would open the ADR to find it.
- **The ADR left to review, unchecked by the runner** — simpler, but a case would stay decided by an
  ADR that was superseded, which no one notices until the next port.
- **Cases that agree by chance listed too** — a record of each, but the runner would then accept a
  listed case that agrees, and lose the check that ends a pending case.
- **Pending cases without a ticket, each with a reason** — flexible, but a gap would stay unseen
  once the work that left it ends.
- **The cases copied into unit tests** — no runner to keep, but each case rewritten by hand, its key
  and subjects read off the table, for 250 cases.

## Sources / Prior art

- The maintainer's answer of 2026-12-26: the harness goes entirely, and the copies stay.
- The harness's manifest `tests/parity/corpus.toml`, `tests/tables.blobs`, `tests/tables.cases`,
  and the job `parity` of `.github/workflows/parity-and-platforms.yml`, as they stood on
  2026-12-26.
- The template's fixture tables at ebf7c7a7, whose headers give the form of a case and the base
  fixture.
- `git hash-object`, which computes the blob of a file as git stores it.

## Consequences

- Positive: no push waits for a comparison with a bash no release ships. The gate runs no harness,
  and CI no job of one.
- Positive: each rule stays held to the last bash's own cases, and a change away from them names
  its ADR, which the runner checks (G-1, Q-2).
- Negative / trade-offs: a case the copies lack and only a tree of the corpus showed goes untested.
  The scenarios of `nuc branch`, `nuc sense`, and the take-ups rest on the contract tests alone.
- Follow-ups: whether the empty list of inline cases and its test go.

## Enforcement

`tests/tables.rs` must cite this ADR with a `Verifies:` marker. It fails on each of the following:

- a copy whose blob differs from `tests/tables.blobs`;
- a copy or a line of that list without the other;
- a case that neither agrees nor is listed in `tests/tables.cases`;
- a listed case that agrees;
- a line of that list that names no case;
- a pending case whose ticket file does not exist;
- a decided case whose ADR has no file under `docs/adr/` or whose status is not accepted;
- a copy under `tests/tables/`, or the copy of the last runner, that `.gitattributes` does not
  mark `linguist-generated`.

A table `[[check]]` whose script is gone fails the gate, as a check that cannot run.

**Not mechanically decidable:** whether a clause of another ADR still names the harness as a duty.
The review reads each ADR a change proposes against clause 6. The maintainer keeps the required
check `parity` out of the ruleset on `main`, which no test of this repository reaches.
