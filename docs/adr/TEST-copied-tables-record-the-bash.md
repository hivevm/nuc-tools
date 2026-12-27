# TEST-copied-tables-record-the-bash: The rules are tested against the copies of the fixture tables of the last runner of v0.15.0, the record of the bash, each pinned by its blob, with every case that does not agree listed as pending on a ticket, as not ported, or as decided by an ADR in force; the parity harness is retired

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the copies of the template's fixture tables under `tests/tables/`, their blob list `tests/tables.blobs`, the list of cases that do not agree `tests/tables.cases`, the runner `tests/tables.rs`, the list of copied self-test cases `tests/bash_cases.tsv` with its test `tests/bash_cases.rs`, the mark of the copies in `.gitattributes`, the copy of the last runner `tests/runners/check-all.v0-15-0`, and the parity harness that goes: `tests/parity/`, its manifest `tests/parity/corpus.toml`, the entry of the last runner of a release without scripts in it, the variants kept beside it, `scripts/check-parity.sh`, its self-test and libraries, their tables `[[check]]` in `nuc.toml`, its job in `.github/workflows/parity-and-platforms.yml`, the map from bash messages to rule IDs, the take-up replay of `CONTRIBUTING.md`, and every clause of another ADR in force that names the harness
- **Supersedes:** [TEST-parity-runs-as-declared-check](TEST-parity-runs-as-declared-check.md), [TEST-tables-copied-from-last-runner](TEST-tables-copied-from-last-runner.md)

## Context

Two ADRs hold the rules to the bash. TEST-parity-runs-as-declared-check has a harness run the bash
and `nuc` on a corpus of pinned trees and on variants, and fail on any difference. Under the floor
of `nuc` 0.15.0 its corpus holds one tree, the last runner of v0.15.0.
TEST-tables-copied-from-last-runner holds the rules to copies of the fixture tables of that runner,
pinned by their blobs, and checks the pin against the template's commit through the harness.

Template release v0.16.0 ships no bash, and `nuc` 0.16.0 refuses a tree of v0.15.x
(API-releases-from-v0-16-0). The harness's one tree is then a tree the floor refuses, and there is
no later bash to compare with. Its job costs each push a CI runner, and its declared check and
self-test run in every gate. The maintainer decided on 2026-12-26 that the harness goes entirely
and that the copied tables stay as the record of the bash.

The harness held more than the comparison of checks. Its scenarios compared `nuc branch` with the
template's scripts, `nuc sense` with the bash sensors, and `nuc upgrade` with this repository's own
take-ups of template releases. The copies hold none of these. The contract tests of `nuc branch`,
`nuc sense`, and `nuc upgrade` hold them instead.

Many ADRs in force name the harness. Some name a row of it that a change moves, as
DEV-checks-change-here-after-bash §2 asked. Others name it as what holds a port to the bash, such as
API-gate-runs-runner-lists §11 or SEC-gates-run-a-released-nuc §5. The maintainer decided on
2026-12-27 that a clause whose duty changes is superseded, and one that only names the harness
loses those words. G-1 and Q-2 ask that a rule
report what the last bash reports, but where an ADR of this repository moves it. The copies are
what keeps that from now on.

The rest of this section is the context of TEST-tables-copied-from-last-runner, as it stood.

Template release v0.15.0 ships no `scripts/` (issue #203), so no table of its checks lies at its
tag. Its last runner, the template's `main` at ebf7c7a7, carries the tables `nuc` must decide
v0.15.0 by (DEV-checks-change-here-against-copies). Among them is the table of the GitHub adapter
with the cases of hivevm/nuc#148, which no tag will ever hold. The copies are pinned at that commit.
The maintainer decided so on 2026-12-23. The pin moved on 2026-12-24 to the template's two commits
that prepare the tree without scripts, 8eaa992b and then ebf7c7a7. They change no table and no file
a copy is taken from, so the copies stand as they were taken at e3be5dd2.

From release v0.9.1 on, the template keeps the cases of its checks in fixture tables under
`scripts/fixtures/`. Each case builds a tree from steps on a base fixture its table's header spells
out, and expects an exit and the key and subjects of each finding, never wording. Every finding of
`nuc` names the same key (API-command-line-and-claim-exits), so `nuc` can run the template's own
cases.

The tests build their repositories through the real git CLI under a cleared environment
(TEST-fixtures-keep-own-home). Q-11 keeps the checks off the network. Q-7 forbids `nuc` to run
repository content; the steps of `check-shell.txt` write scripts, which a rule of `nuc` reads and
never runs. An ADR identifier inside a copy of a template release is not a citation of this record
(TEST-copies-keep-foreign-identifiers).

## Decision

We will test the rules against the record of the bash and retire the parity harness. The record is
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
   - This is not the case API-budget-holds-adrs-in-force rejected for `docs/budget.txt`. That list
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
5. **The parity harness.** The harness is retired, with all it compared.
   - Its corpus, its variants, its cache, its map of messages, and its comparisons go:
     `tests/parity/`, `scripts/check-parity.sh`, its self-test, and its libraries.
   - Its scenarios of the hooks, of `nuc branch`, of `nuc sense`, and of the take-ups go with it.
   - No table `[[check]]` of `nuc.toml` runs it, and no job of CI does. Its stamp goes.
   - No test of this repository runs the bash of a template release.
6. **The clauses that name the harness.** Some clauses of other ADRs in force name the harness. They
   name its corpus, a row of it, its variants, its job, its declared check, its self-test, or its
   stamp. From `nuc` 0.16.0 on, the words that name the harness hold no duty, as the floor voids
   the clauses of old releases. The rest of each clause stands as it reads.
   - These are all of them:
     - SEC-gates-run-a-released-nuc §5 and the line of its Enforcement that names
       `scripts/check-parity.sh`. Also the item of its *Not mechanically decidable* on the parity
       of each check `nuc gate` runs in-process;
     - the item *Parity* of API-sensors-ported-to-the-list, and the self-test of the harness its
       Enforcement names;
     - the first sentence of API-shell-mode-holds-adapter-scripts §4;
     - API-budget-holds-adrs-in-force §6, API-citations-refuse-a-repeated-identifier §6,
       API-not-gates-scripts-held §6, and API-tests-kept-reads-every-ignore §5, each on parity;
     - the line of the Enforcement of API-output-formats-carry-reason on the parity check;
     - the words of OPS-nuc-version-by-change §1 that name the parity harness;
     - the rows `bind_sub_*` of the harness that the Enforcement of
       SEC-repository-commands-neutralized-in-submodules names;
     - the tree under `tests/parity/` and the harness that TEST-copies-keep-foreign-identifiers
       names;
     - the comparison of `nuc branch` with the scripts in the Enforcement of
       API-command-line-and-check-keys, and in the *Applies to*, the Consequences, and the
       Enforcement of API-branch-commands-keep-remote-hooks. A successor of each changes their exit
       codes, and the comparison holds no duty in the meantime.
   - A clause whose duty would have to change in its words, not only lose them, is not voided here.
     An ADR that supersedes its ADR changes it. Such are DEV-checks-change-here-against-copies,
     API-gate-runs-the-carried-list, API-sensor-tests-cite-one-adr, and API-upgrade-from-v0-16-0
     for the replay of the take-ups.

**Out of scope:**

- the tables of checks `nuc` does not port;
- which rules `nuc` ports;
- the release before which `nuc` refuses a tree, a decision of its own;
- the list of copied self-test cases `tests/bash_cases.tsv` and its test, which the ADR of the
  releases `nuc` knows decides;
- the jobs of CI beside the harness, which OPS-toolchain-checks-held-without-parity decides.

## Latitude

None.

## Alternatives considered

- **Keep the harness on the last runner of v0.15.0** — what TEST-parity-runs-as-declared-check
  decided under the floor of 0.15.0. A port would still be compared with bash on a real tree. But
  the floor of 0.16.0 refuses that tree, and every push would pay a CI job for a comparison with a
  bash no supported release ships.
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
- **A successor of each ADR that names the harness** — each would read clean now. But a successor
  of an ADR that only loses the harness's words would rewrite the record for one word. Clause 6
  voids those words, as the floor voids the clauses of old releases, and supersedes only where a
  duty changes.
- **Clause 6 reads every clause anew, the copies in place of the harness** — what the first draft
  of this ADR did. But that changes the duty of clauses in force, and
  NUC-decisions-are-proposed-then-accepted §6 has a project change one only by superseding it.

The alternatives of TEST-tables-copied-from-last-runner, as it weighed them:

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
- `tests/parity/corpus.toml`, `tests/tables.blobs`, `tests/tables.cases`, and the job `parity` of
  `.github/workflows/parity-and-platforms.yml`, as they stand on 2026-12-26.
- The template's fixture tables at ebf7c7a7, whose headers give the form of a case and the base
  fixture.
- `git hash-object`, which computes the blob of a file as git stores it.

## Consequences

- Positive: no push waits for a comparison with a bash no release ships. The gate loses a declared
  check and its self-test, and CI a required job.
- Positive: each rule stays held to the last bash's own cases, and a change away from them names
  its ADR, which the runner checks (G-1, Q-2).
- Negative / trade-offs: a case the copies lack and only a tree of the corpus showed goes untested.
  The scenarios of `nuc branch`, `nuc sense`, and the take-ups rest on the contract tests alone.
- Negative / trade-offs: Q-2 asks that the harness report zero differences. With no harness, the
  specification needs its words moved, which only the human lands.
- Negative / trade-offs: until the next normalization, the ADRs clause 6 voids still name the
  harness, and a reader reads this one beside them.
- Negative / trade-offs: the maintainer accepts this ADR ahead of the ADRs clause 6 names as
  superseding, since the harness went before them. Until those are in force, their predecessors
  still name the harness as a duty no change can meet: DEV-checks-change-here-after-bash §2,
  API-gate-runs-runner-lists §11, API-sensor-tests-cite-successor, and API-upgrade-from-v0-15-0.
  The maintainer named this gap on 2026-12-27. It lasts only on the branch that lands both, and
  `main` never holds it. API-command-line-and-check-keys stays in force longer; clause 6 voids its
  comparison of `nuc branch`.
- Follow-ups: the restatement of G-1, G-9, Q-1, Q-2, and Q-6 in the specification, without the
  corpus; whether the empty list of inline cases and its test go.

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
The review reads each ADR a change proposes against clause 6. The maintainer drops the required
check `parity` from the ruleset on `main`, which no test of this repository reaches.
