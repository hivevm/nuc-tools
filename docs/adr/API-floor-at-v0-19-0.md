# API-floor-at-v0-19-0: `nuc` decides the template releases from v0.19.0 on, refuses every other tree naming `nuc` 0.16.15, places a tree at the newest release it knows at or before the tree's, and takes `NUC-checks-run-by-nuc` as the ADR of the checks

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the earliest release `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` decide, the list of the releases `nuc` knows in `src/placement.rs`, the release a rule and a sensor check a tree as, the blobs of the template's scripts `nuc` carries, the rows of `tests/releases.tsv`, the releases of the copies of the template's tables under `tests/tables/`, every message, refusal, `nuc explain` text, and shim that cites the ADR of the checks, and what `docs/adr-refs` reads of a pinned or generated file
- **Supersedes:** [API-floor-at-v0-16-0](API-floor-at-v0-16-0.md)

## Context

G-1 asks that a derived project get the findings of the checks of its own release, Q-1 that nothing
pass when it could not decide, and Q-6 that an update of `nuc` alone turn no green project red.

API-floor-at-v0-16-0 set the floor of `nuc` at template release v0.16.0. `nuc` 0.16.x knows v0.16.0,
v0.17.0, v0.18.0, v0.19.0, and v0.20.0. It carries code, lists, tests, and fixtures for the three
releases before v0.19.0:

- the list of `nuc gate` for v0.16.0, and the one for v0.17.0 held against it;
- the rows of `tests/releases.tsv` and the fixture trees at v0.16.0, v0.17.0, and v0.18.0;
- the take-up of a release that still holds the template's budget ADR, which v0.19.0 deletes;
- the citations of a `NUC-` clause that trees of v0.16.0 to v0.18.0 still hold, and the copies of
  v0.18.0 the tests keep for them.

On 2027-01-01 the maintainer decided that `nuc` decides template releases from v0.19.0 on, and
that everything before v0.19.0 may go. The refusals name `nuc` 0.16.15, the next patch of the 0.16
line. It knows v0.16.0 to v0.20.0, so it takes a tree of v0.16.0, v0.17.0, or v0.18.0 up to
v0.19.0. The release that carries the new floor is `nuc` 0.19.0, after 0.16.15, as a release of
its own. OPS-nuc-minor-names-its-floor §1 names the minor of `nuc` by its floor, and
OPS-nuc-minor-names-its-floor §4 has a rise skip the minors between.

DEV-own-clauses-change-by-supersession §1 has an ADR that changes a clause of this repository
supersede the ADR that holds it, restated whole. This ADR restates API-floor-at-v0-16-0 whole. Each
clause keeps its number. What the new floor changes:

- clause 1: the floor is v0.19.0, and each refusal names `nuc` 0.16.15 and v0.19.0;
- clause 2: a tree of v0.19.0 is checked as `nuc` 0.16.15 checks it. That is still as the copied
  tables hold the last runner of v0.15.0: no row of `tests/releases.tsv` names a change after
  v0.15.0;
- clause 3: `nuc` 0.19.0 knows v0.19.0 and v0.20.0;
- clause 9: the rules are held to the copies as a tree of v0.19.0;
- clause 10: it drops the list of the successors of 0.16.0, which is history;
- clauses 12 and 13: the first release a change decides is the floor. Clause 13 drops what the mark
  did before v0.16.0, on trees no release of `nuc` since 0.16.0 decides;
- clauses 7, 10, 12, and 13: the release they name as the floor;
- the Out of scope: the take-up beyond the floor is API-upgrade-takes-up-from-floor's, the
  successor of the ADR in force for it.

The keys stay `:floor` and `:old`. A project's CI matches the key, not the wording around it
(API-command-line-explains-clauses). A key of its own for each floor would break that match at every
rise, and tell a project nothing the message does not.

This ADR names the template's ADR that kept the checks in bash by topic, as *the bash ADR*, and not
by its identifier. Template release v0.17.0 deleted its file. From then on, `docs/adr-refs` fails
each mention of its identifier as `unmatched`, and `docs/links` each link to its file. Neither reads
a superseded ADR. This ADR names the bash ADR as what `nuc` reads or writes, not as a rule it relies
on. A move of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would make its
sentences false. The maintainer decided on 2026-12-28 to name it by topic.

An ADR in force that cites API-floor-at-v0-16-0 §n reads, from the acceptance on, the same clause
of this ADR: each clause keeps its number.

**The clauses this ADR voids.** A clause that clause 10 voids decides no tree that `nuc` decides.
So no verdict changes, and DEV-own-clauses-change-by-supersession §1 does not apply to it. The grep
of the record for v0.16.0, v0.17.0, and v0.18.0 names one such clause of an ADR in force:

- the bullet of API-setup-close-removes-budget-list §6 on a tree where the template's budget ADR
  stands, which is before the cut of v0.19.0. No template release from v0.19.0 on holds that file.

**The clauses that stand.** These clauses name the old floor or a release before v0.19.0, and still
decide each tree from v0.19.0 on in their words:

- API-boundary-core-reads-unicode-blanks §1 and SEC-checks-and-gh-spawned-directly §11: their duty
  holds from v0.16.0 on, so it holds from v0.19.0 on;
- API-clause-citations-name-held-clauses §5: a tree of v0.19.0 keeps its findings byte for byte;
- API-index-driver-is-nuc §2 and §3, and API-ready-judges-base-and-main: they key on the files of
  the tree and on its record, not on its release;
- TEST-copied-tables-record-the-bash §3: it runs the copies as the earliest release `nuc` decides,
  now v0.19.0, which clause 2 checks as the last runner of v0.15.0 checked a tree.

**The clauses that need their own successor.** These clauses would need other words for v0.19.0.
Clause 10 voids none of them, and no part of their ADR. An ADR that supersedes their ADR changes
them, as DEV-own-clauses-change-by-supersession §1 asks:

- API-gate-runs-lists-per-release §1 and §8: `nuc` knows each release it carries a list for, and
  it carries one for v0.17.0. The list of v0.17.0 is held against that of v0.16.0.
- API-upgrade-names-what-it-leaves: its title takes up a release from v0.16.0 on. The reasons
  `old` and `floor` of the item *Exit codes* name `nuc` 0.15.0 and v0.16.0. The last bullet of the
  item *The budget list* decides a new release that holds its budget ADR.
- API-citations-name-the-clause-home: clauses 1, 5, and 6 keep a citation where the tree lacks the
  successor or holds a moved clause. Clauses 3, 4, 8, 11, and 12 hold the rows, the `NUC-` halves
  of `decides`, and the copies of v0.18.0. Only trees before v0.19.0 read them: an unedited base of
  v0.19.0 or later holds every successor of its table and no moved clause.
- API-blob-lists-written-and-pinned §10: it names v0.11.0 as the release the hooks of the earliest
  template release `nuc` decides come from, v0.16.0.

## Decision

We will have `nuc` decide the template releases from v0.19.0 on and refuse every other tree. Each
clause of the record that decides only an earlier release, or only a record in which the bash ADR
is in force, is void. The bash ADR is the template's ADR that kept the checks in bash, which
`NUC-checks-run-by-nuc` supersedes. This ADR means its identifier wherever it speaks of a citation
of it in a tree, a table, or a text.

1. **The floor.** v0.19.0 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` must refuse
     every tree whose README names an earlier release, whichever rules `nuc.toml` turns on. The
     hooks refuse too: they fail closed (Q-1).
   - They must refuse a tree that has `scripts/check-all.sh`, whatever its README names. A runner
     is a release before v0.15.0.
   - Each refusal names `nuc` 0.16.15, which takes a tree of v0.16.0 to v0.18.0 up to v0.19.0.
     `nuc check`, `nuc sense`, `nuc branch`, and `nuc gate` exit 2. A hook refuses as its refusals
     do.
   - Each refusal ends in the key of its command, with the keys of the floor of `nuc` 0.15.0:
     `[check/run:floor]`, `[gate/run:floor]`, `[hook/run:floor]`, `[sense/<name>:floor]`, and
     `[branch/<name>:floor]`.
   - `nuc upgrade` ends its refusal in `[upgrade/run:old]` where the README names an earlier
     release, and in `[upgrade/run:floor]` where the tree has the runner.
2. **The behaviour.** A rule knows the releases from v0.19.0 on at which its check changed, by an
   ADR of this repository (DEV-checks-change-here-against-copies). It checks a tree as the latest of
   them at or before the release the tree carries. It checks a tree of v0.19.0 as `nuc` 0.16.15
   checks it. That is as the last runner of v0.15.0 checked a tree, as the copied tables hold it.
   An ADR of this repository may change the check.
3. **A later release.** `nuc` checks a release newer than any it knows as the newest one it knows.
   `nuc` 0.19.0 knows v0.19.0 and v0.20.0, and no release before v0.19.0. The list of v0.19.0 is
   the list by which `nuc` 0.16.15 runs a tree of v0.19.0. The `nuc.toml` of a release that changes
   a check raises its minimum to a `nuc` that carries the change.
4. **`unreleased`.** `nuc` checks it as the newest release it knows, but for a tree with a runner,
   which clause 1 refuses.
5. **Not decided.**
   - `nuc` refuses a tree without a `README.md`, whatever rules are turned on.
   - It refuses a tree whose README has no `Template release` line, or a line that names no
     release, unless `docs/template-release` is turned on.
   - With that rule on, the rule fails the run with the finding the last runner reports. A rule
     that reads the release then reports only the findings it reports on every release it knows.
6. **The sensors.** `nuc sense` must report as the sensor of the release the tree carries, as the
   rules do. Where the README names no release, it must report as the newest release `nuc` knows.
   A tree whose release has no such sensor is not decided. `nuc sense` must exit 2 there, with the
   key `[sense/<name>:release]`.
7. **The blobs.** `nuc` carries no blob of a template script. A release from v0.19.0 on ships none
   that `nuc` ports.
8. **The parity harness.** `nuc` has none: no corpus, no pinned tree, no row of it, and no hook
   scenario, as TEST-copied-tables-record-the-bash decides.
9. **The copies of the tables.** The copies are those of the last runner of v0.15.0. They stay as
   the record of the bash, and the rules are held to them as a tree of v0.19.0. No copy of the
   cases of a bash self-test of an earlier release stays.
10. **The record.** A clause of another ADR in force holds no longer where it decides only one of
    these:
    - a tree before v0.19.0;
    - a tree with a runner;
    - a record in which the bash ADR is in force.

    Such a clause is no obligation: no tree, blob, copy, list, row, scenario, branch, or comparison
    is kept for it. Each clause that decides v0.19.0 and later stays as it reads. A normalization
    of the record drops the void clauses. A clause whose words would have to change for v0.19.0 is
    not voided here: an ADR that supersedes its ADR changes it.
11. **The texts.** Every message, refusal, and `nuc explain` text of `nuc` cites
    `NUC-checks-run-by-nuc` where it cited the bash ADR.
    - Each cites the clause of `NUC-checks-run-by-nuc` that binds the path it names.
    - Where no clause of it binds the path, the text cites the ADR of nuc-tools that holds the path,
      named as one of nuc-tools. Such is a project's own script under `scripts/`, which `shell/mode`
      holds: its text cites API-shell-mode-holds-adapter-scripts §2 of nuc-tools.
12. **The checks it changes.** Clause 11 changes the checks of a release without bash, as
    DEV-checks-change-here-against-copies §2 asks to name.
    - The rule is `shell/mode`. It decides every release from the floor on. The changes of
      `traceability/sensor-tests` and of the shims' refusals are those of
      API-sensor-tests-cite-checks-adr and API-pre-push-names-uncommitted-paths.
    - `traceability/coverage` keeps its verdicts: the set of `NUC-` ADRs `nuc` carries follows the
      markers of this repository's tests, and a superseded ADR counts on no tree.
    - On a tree of v0.19.0 or later whose base is the template's, the verdicts stay. The base
      carries `NUC-checks-run-by-nuc` there, and `docs/base-blobs` fails an edited base.
    - Each case of the copied tables of `shell/mode` that expects a citation of the bash ADR
      moves. Each such case is listed in `tests/tables.cases` as decided by this ADR, with its
      cause. Such are the cases of `shell/mode` in `check-shell` that name clause 9 of the bash ADR.
13. **The files a release may outlive.** No release from the floor on holds the file of the bash
    ADR, which v0.17.0 deleted. A file that keeps the words of another tree must still pass
    `docs/adr-refs`.
    - `docs/adr-refs` reports nothing on a file `.githooks/nuc.blobs` pins, or a file that
      `.gitattributes` marks `linguist-generated`. This holds for every reason, `unmatched`
      included.
    - Such a file is the hooks the pin holds, or a copy a project keeps as a record, as
      TEST-copied-tables-record-the-bash keeps the tables.
    - The change is one of `docs/adr-refs`, and it decides every release from the floor on. No case
      of the copied tables moves for it, since no copy marks a file.

**Out of scope:**

- what `nuc.toml` holds and the default state of a rule, which API-toml-minimum-rules-workflows
  decides;
- what `nuc upgrade` takes up beyond its earliest release, which
  API-upgrade-takes-up-from-floor decides;
- how the copies of the tables are taken and run, which TEST-copied-tables-record-the-bash decides;
- the keys no run can reach after the floor, which API-command-line-explains-clauses §6 keeps
  listed;
- the version of the release that carries the floor, which OPS-nuc-minor-names-its-floor decides;
- the clauses whose words would have to change for v0.19.0, which their own successors decide:
  API-gate-runs-lists-at-floor, API-upgrade-takes-up-from-floor, API-citations-name-homes-in-force,
  and API-blob-lists-pinned-at-floor.

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.16.0** — what API-floor-at-v0-16-0 decided. No project would have to take
  up a release first. But the list of v0.16.0, the take-up of the budget list to a release that
  holds its ADR, the citations of moved clauses, and their fixtures stay for three releases that
  `nuc` 0.16.15 takes up to v0.19.0 anyway.
- **The floor at v0.20.0** — the newest release. But a project on v0.19.0 would be refused, and
  v0.20.0 changes no check that the floor would drop.
- **Raise the floor in a patch of 0.16** — one release fewer. But OPS-nuc-minor-names-its-floor §4
  has a release that raises the floor take the floor's minor, and a project reads its floor from
  the minor.
- **Raise the floor in 0.16.15 itself** — one release fewer. But 0.16.15 is the release the
  refusals name. A project on v0.16.0 to v0.18.0 needs a `nuc` that still decides its tree and
  takes it up.
- **Keys of their own for the new floor** — such as `[check/run:floor-v0-19-0]`. A project could
  tell the two floors apart by the key. But a project's CI that matches `:floor` would miss the new
  refusal, and the message already names the release.
- **Name both 0.15.0 and 0.16.15 in the refusal of a tree before v0.16.0** — the whole way in one
  message. But `nuc` would have to tell v0.15.x from earlier trees again, and 0.16.15 names 0.15.0
  on such a tree itself.
- **A successor of each ADR whose clauses decide only v0.16.0 to v0.18.0** — each carrying every
  other clause word for word. This ADR keeps clause 10 of API-floor-at-v0-16-0, which voids such
  clauses and has a normalization drop them. A void clause decides no tree `nuc` decides, so no
  verdict changes.
- **Void the clauses whose words change too** — fewer successors. But such a clause still binds
  v0.19.0 in other words, and DEV-own-clauses-change-by-supersession §1 has a project change it only
  by superseding its ADR.
- **Drop the keys no run can reach after the floor** — a shorter list of keys. But
  API-command-line-explains-clauses §6 keeps a key as stable as a rule ID, and the maintainer
  decided on 2026-12-26 that they stay listed.
- **Name the bash ADR by its identifier** — what an earlier ADR did. But v0.17.0 deletes its file,
  and `docs/adr-refs` then fails each mention as `unmatched`.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But this ADR names the bash ADR as what `nuc` reads, and the moved text would say what
  `nuc` does not do.
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **Keep the fallback to the bash ADR** — a tree whose base was edited back to the old ADR would
  still pass `traceability/sensor-tests`. But `docs/base-blobs` fails that tree already, and the
  fallback keeps a branch for a record no release ships.
- **A text that cites `NUC-checks-run-by-nuc §6` for every script** — one form for every message.
  But clause 6 binds the scripts of the skills and the adapter alone. A message on a project's own
  script would cite a clause that does not bind it.

## Sources / Prior art

- API-floor-at-v0-16-0, which this ADR restates.
- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- `NUC-checks-run-by-nuc` of template release v0.17.0, read at its tag, and its clause 6 on the
  scripts it binds.
- OPS-nuc-minor-names-its-floor §1 and §4, on the minor that names the floor and a rise past
  several minors.
- DEV-own-clauses-change-by-supersession §1, on a change of a clause of this repository.
- The maintainer's decisions of 2027-01-01: the floor at v0.19.0, everything before it dropped, the
  refusals naming 0.16.15, and the floor in `nuc` 0.19.0 after 0.16.15.
- `src/placement.rs`, `src/gate/lists.rs`, and the refusals of the floor, at fe6be2c5 of `main`.
- The grep of `docs/adr/` for v0.16.0, v0.17.0, and v0.18.0 on 2027-01-01.

## Consequences

- Positive: `nuc` keeps no list, row, branch, copy, or fixture for v0.16.0 to v0.18.0. The take-up
  keeps no branch for a release that holds the budget ADR.
- Positive: a project on v0.16.0 to v0.18.0 learns the way, the take-up with 0.16.15, rather than
  reading a wrong verdict.
- Negative / trade-offs: a project on v0.16.0 to v0.18.0 that moves its pin to 0.19.0 gets refusals,
  from its hooks too, until it takes up v0.19.0 with 0.16.15. The release notes of 0.19.0 name the
  floor and this ADR.
- Negative / trade-offs: a project on v0.15.x or with a runner reads 0.16.15 in the refusal. 0.16.15
  refuses its tree too and names 0.15.0, so such a project takes two steps.
- Negative / trade-offs: a message on a project's own script names an ADR of nuc-tools, which the
  project's record lacks. The project reads it in this repository.
- Negative / trade-offs: the clauses that clause 10 voids stay in the record until a normalization
  drops them.
- Follow-ups: the successors whose words change for v0.19.0. API-gate-runs-lists-at-floor holds
  the lists of `nuc gate`, and API-upgrade-takes-up-from-floor the take-up of `nuc upgrade`.
  API-citations-name-homes-in-force holds the citations of moved clauses, and
  API-blob-lists-pinned-at-floor the table of the hooks' blobs. The floor moves again when no
  project carries v0.19.0.

## Enforcement

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` refuse a tree
  of v0.18.0 and one of v0.15.2 with the keys of clause 1, naming `nuc` 0.16.15, whichever rules
  are turned on;
- each of them refuses a tree with `scripts/check-all.sh` whose README names v0.19.0 or
  `unreleased`;
- `nuc check` decides a tree of v0.19.0 and one of v0.20.0;
- a rule checks a tree of v0.19.0 as the copied tables of the last runner say. A case listed as
  decided by an ADR is the exception;
- the `nuc explain` text of `shell/mode` cites API-shell-mode-holds-adapter-scripts §2 for a
  project's own script, and no text of `nuc` cites the bash ADR;
- `docs/adr-refs` reports nothing on a line that names an ADR the tree lacks, in a file the hooks'
  pin holds or `.gitattributes` marks `linguist-generated`. The same line in a file that is neither
  still fails as `unmatched`.

`tests/bash_cases.rs` must cite this ADR. It fails on a list under `tests/bash_cases/` frozen at a
release before v0.15.0.
