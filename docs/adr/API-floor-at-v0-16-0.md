# API-floor-at-v0-16-0: `nuc` decides the template releases from v0.16.0 on, refuses every other tree naming `nuc` 0.15.0, places a tree at the newest release it knows at or before the tree's, and takes `NUC-checks-run-by-nuc` as the ADR of the checks

- **Status:** ⚪ superseded by API-floor-at-v0-19-0
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the earliest release `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` decide, the list of the releases `nuc` knows in `src/placement.rs`, the release a rule and a sensor check a tree as, the blobs of the template's scripts `nuc` carries, the rows of `tests/releases.tsv`, the releases of the copies of the template's tables under `tests/tables/`, every message, refusal, `nuc explain` text, and shim that cites the ADR of the checks, and what `docs/adr-refs` reads of a pinned or generated file

## Context

G-1 asks that a derived project get the findings of the checks of its own release, Q-1 that nothing
pass when it could not decide, and Q-6 that an update of `nuc` alone turn no green project red.

Up to template release v0.15.0, the template shipped its checks in bash. `nuc` ported them, and a
parity harness held each port to the bash of the pinned trees. Template release v0.15.0 ships no
runner, and v0.16.0 ships no bash at all. v0.16.0 supersedes the template's ADR that kept the checks
in bash by `NUC-checks-run-by-nuc`, so its record and every later one carry the successor as the ADR
of the checks. The copied tables of the last runner of v0.15.0 are the record of the bash
(TEST-copied-tables-record-the-bash).

On 2026-12-26 the template's table on nuc-tools#240 showed each derived project on v0.15.0 or
later. The template and scout carried v0.17.0, forager and brood v0.16.0. nuc-tools, ocelli, comb,
and nectar carried v0.15.0. `nuc` 0.15.0 takes each of them up to v0.16.0 or v0.17.0. The template's
first release that uses `nuc` 0.16.0 is v0.18.0, which raises `minimum` to `"0.16.0"`. The
maintainer decided that day that `nuc` 0.16.0 decides only v0.16.0 and later, with the same keys as
the floor of 0.15.0.

This ADR names the template's ADR that kept the checks in bash by topic, as *the bash ADR*, and not
by its identifier. v0.17.0 deletes its file. From then on, `docs/adr-refs` fails each mention of
its identifier as `unmatched`, and `docs/links` each link to its file. Neither reads a superseded
ADR. This ADR names the bash ADR as what `nuc` reads or writes, not as a rule it relies on. A move
of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would make its sentences false.
The maintainer decided on 2026-12-28 to name it by topic.

## Decision

We will have `nuc` decide the template releases from v0.16.0 on and refuse every other tree. Each
clause of the record that decides only an earlier release, or only a record in which the bash ADR
is in force, is void. The bash ADR is the template's ADR that kept the checks in bash, which
`NUC-checks-run-by-nuc` supersedes. This ADR means its identifier wherever it speaks of a citation
of it in a tree, a table, or a text.

1. **The floor.** v0.16.0 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` must refuse
     every tree whose README names an earlier release, whichever rules `nuc.toml` turns on. The
     hooks refuse too: they fail closed (Q-1).
   - They must refuse a tree that has `scripts/check-all.sh`, whatever its README names. A runner
     is a release before v0.15.0.
   - Each refusal names `nuc` 0.15.0 as the release that takes the tree up to v0.16.0. `nuc check`,
     `nuc sense`, `nuc branch`, and `nuc gate` exit 2. A hook refuses as its refusals do.
   - Each refusal ends in the key of its command, with the keys of the floor of `nuc` 0.15.0:
     `[check/run:floor]`, `[gate/run:floor]`, `[hook/run:floor]`, `[sense/<name>:floor]`, and
     `[branch/<name>:floor]`.
   - `nuc upgrade` ends its refusal in `[upgrade/run:old]` where the README names an earlier
     release, and in `[upgrade/run:floor]` where the tree has the runner.
2. **The behaviour.** A rule knows the releases from v0.16.0 on at which its check changed, by an
   ADR of this repository (DEV-checks-change-here-against-copies). It checks a tree as the latest of
   them at or before the release the tree carries. It checks a tree of v0.16.0 as the last runner
   of v0.15.0 checked a tree, as the copied tables hold it. An ADR of this repository may change
   the check.
3. **A later release.** `nuc` checks a release newer than any it knows as the newest one it knows.
   `nuc` 0.16.0 knows v0.16.0 and v0.17.0, and no release before v0.16.0. The list of v0.16.0 is
   the list `nuc` 0.15.0 carried for v0.15.0. The `nuc.toml` of a release that changes a check
   raises its minimum to a `nuc` that carries the change.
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
7. **The blobs.** `nuc` carries no blob of a template script. A release from v0.16.0 on ships none
   that `nuc` ports.
8. **The parity harness.** `nuc` has none: no corpus, no pinned tree, no row of it, and no hook
   scenario, as TEST-copied-tables-record-the-bash decides.
9. **The copies of the tables.** The copies are those of the last runner of v0.15.0. They stay as
   the record of the bash, and the rules are held to them as a tree of v0.16.0. No copy of the cases
   of a bash self-test of an earlier release stays.
10. **The record.** A clause of another ADR in force holds no longer where it decides only one of
    these:
    - a tree before v0.16.0;
    - a tree with a runner;
    - a record in which the bash ADR is in force.

    Such a clause is no obligation: no tree, blob, copy, scenario, branch, or comparison is kept for
    it. Each clause that decides v0.16.0 and later stays as it reads. A normalization of the record
    drops the void clauses. A clause whose words would have to change for v0.16.0 is not voided
    here: an ADR that supersedes its ADR changes it. The take-up, the sensor tests, the shims, the
    gate's lists, and the rules' lists were changed so. Their ADRs are now
    API-upgrade-merges-rules-and-setup, API-sensor-tests-cite-checks-adr,
    API-pre-push-names-uncommitted-paths, API-gate-runs-lists-per-release, and
    API-check-lists-hold-every-gate.
11. **The texts.** Every message, refusal, and `nuc explain` text of `nuc` cites
    `NUC-checks-run-by-nuc` where it cited the bash ADR.
    - Each cites the clause of `NUC-checks-run-by-nuc` that binds the path it names.
    - Where no clause of it binds the path, the text cites the ADR of nuc-tools that holds the path,
      named as one of nuc-tools. Such is a project's own script under `scripts/`, which `shell/mode`
      holds: its text cites API-shell-mode-holds-adapter-scripts §2 of nuc-tools.
12. **The checks it changes.** Clause 11 changes the checks of a release without bash, as
    DEV-checks-change-here-against-copies §2 asks to name.
    - The rule is `shell/mode`. The first release it decides is v0.16.0. The changes of
      `traceability/sensor-tests` and of the shims' refusals are those of
      API-sensor-tests-cite-checks-adr and API-pre-push-names-uncommitted-paths.
    - `traceability/coverage` keeps its verdicts: the set of `NUC-` ADRs `nuc` carries follows the
      markers of this repository's tests, and a superseded ADR counts on no tree.
    - On a tree of v0.16.0 or later whose base is the template's, the verdicts stay. The base
      carries `NUC-checks-run-by-nuc` there, and `docs/base-blobs` fails an edited base.
    - Each case of the copied tables of `shell/mode` that expects a citation of the bash ADR
      moves. Each such case is listed in `tests/tables.cases` as decided by this ADR, with its
      cause. Such are the cases of `shell/mode` in `check-shell` that name clause 9 of the bash ADR.
13. **The files a release may outlive.** A later release deletes the file of the bash ADR, as
    v0.17.0 does. A file that keeps the words of another tree must still pass `docs/adr-refs` then.
    - `docs/adr-refs` reports nothing on a file `.githooks/nuc.blobs` pins, or a file that
      `.gitattributes` marks `linguist-generated`. This holds for every reason, `unmatched`
      included.
    - Such a file is the hooks the pin holds, or a copy a project keeps as a record, as
      TEST-copied-tables-record-the-bash keeps the tables.
    - The change is one of `docs/adr-refs`, and the first release it decides is v0.16.0. Before it,
      on trees `nuc` now refuses, the mark exempted a file from `inactive` only. No case of the
      copied tables moves for it, since no copy marks a file.

**Out of scope:**

- what `nuc.toml` holds and the default state of a rule, which API-toml-minimum-rules-workflows
  decides;
- what `nuc upgrade` takes up beyond its earliest release, which
  API-upgrade-merges-rules-and-setup decides;
- how the copies of the tables are taken and run, which TEST-copied-tables-record-the-bash decides;
- the keys no run can reach after the floor, which API-command-line-explains-clauses §6 keeps
  listed.

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.14.2, with the parity harness and the blobs of the template's scripts** —
  what an earlier ADR decided. It held each release from v0.14.2 on
  to its pinned bash. But no project that runs `nuc` carries a release before v0.15.0, and the
  harness, the corpus, and the blobs stayed for trees no project has.
- **A scenario harness that runs each hook against the bash hooks of the pinned trees** — what
  an earlier ADR decided. But every release from v0.12.0 on
  runs the shims of `nuc`, which the hooks' contract tests hold, and no tree of the floor has a bash
  hook to compare.
- **Keep the floor at v0.15.0** — what an earlier ADR decided. No
  project would have to take up a release first. But the branches for the bash ADR, the take-up from
  v0.15.0, and the parity harness stay for four projects that `nuc` 0.15.0 takes up to v0.16.0
  anyway.
- **The floor at v0.17.0** — the template and scout carry it. But forager and brood carry v0.16.0,
  and v0.17.0 changes no check, so the floor would refuse them for nothing.
- **Name the bash ADR by its identifier** — what an earlier ADR did. But v0.17.0 deletes its file,
  and `docs/adr-refs` then fails each mention as `unmatched`.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But this ADR names the bash ADR as what `nuc` reads, and the moved text would say what
  `nuc` does not do.
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **A successor of each ADR whose clauses decide only v0.15.x** — each carrying every other clause
  word for word, with their `Verifies:` markers moved. The maintainer chose one ADR that voids such
  clauses, and a normalization that drops them.
- **Void the clauses whose words change too** — what the first draft of this decision did for the
  take-up, `traceability/sensor-tests`, and the shims. But such a clause still binds v0.16.0 in
  other words, and NUC-decisions-are-proposed-then-accepted §6 has a project change an ADR in force
  only by superseding it. The maintainer decided on 2026-12-27 that those ADRs are superseded.
- **Drop the keys no run can reach after the floor** — a shorter list of keys. But
  API-command-line-explains-clauses §6 keeps a key as stable as a rule ID, and the maintainer
  decided on 2026-12-26 that they stay listed.
- **Keep the fallback to the bash ADR** — a tree of v0.16.0 whose base was edited back to the
  old ADR would still pass `traceability/sensor-tests`. But `docs/base-blobs` fails that tree
  already, and the fallback keeps a branch for a record no release ships.
- **A text that cites `NUC-checks-run-by-nuc §6` for every script** — one form for every message.
  But clause 6 binds the scripts of the skills and the adapter alone. A message on a project's own
  script would cite a clause that does not bind it.

## Sources / Prior art

- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- The template's table on nuc-tools#240, with each project's README, `minimum`, and Feature lock,
  read on `main` on 2026-12-26.
- The maintainer's answers of 2026-12-26: the floor at v0.16.0, refusing v0.15.x with the keys of
  0.15.0, naming 0.15.0, and the keys kept listed.
- `NUC-checks-run-by-nuc` of template release v0.17.0, read at its tag, and its clause 6 on the
  scripts it binds.
- `src/placement.rs`, `src/upgrade.rs`, and the refusals of the floor as they stood on
  2026-12-26.

## Consequences

- Positive: `nuc` keeps no branch for the bash ADR, no take-up from v0.15.0, and no parity harness.
  Each text names the ADR every supported release has.
- Positive: a project on v0.15.x learns the way, the take-up with 0.15.0, rather than reading a
  wrong verdict.
- Negative / trade-offs: a project on v0.15.x that moves its pin to 0.16.0 gets refusals, from its
  hooks too, until it takes up v0.16.0 with 0.15.0. The release notes of 0.16.0 named the floor and
  this ADR.
- Negative / trade-offs: a message on a project's own script names an ADR of nuc-tools, which the
  project's record lacks. The project reads it in this repository.
- Follow-ups: the floor moves again when no project carries v0.16.0.

## Enforcement

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` refuse a tree
  of v0.15.0 with the keys of clause 1, naming `nuc` 0.15.0, whichever rules are turned on;
- each of them refuses a tree with `scripts/check-all.sh` whose README names v0.16.0 or
  `unreleased`;
- `nuc check` decides a tree of v0.16.0 and one of v0.17.0;
- a rule checks a tree of v0.16.0 as the copied tables of the last runner say. A case listed as
  decided by an ADR is the exception;
- the `nuc explain` text of `shell/mode` cites API-shell-mode-holds-adapter-scripts §2 for a
  project's own script, and no text of `nuc` cites the bash ADR;
- `docs/adr-refs` reports nothing on a line that names an ADR the tree lacks, in a file the hooks'
  pin holds or `.gitattributes` marks `linguist-generated`. The same line in a file that is neither
  still fails as `unmatched`.

`tests/bash_cases.rs` must cite this ADR. It fails on a list under `tests/bash_cases/` frozen at a
release before v0.15.0.
