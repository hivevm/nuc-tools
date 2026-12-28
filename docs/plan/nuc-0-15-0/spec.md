# Spec: nuc 0.15.0, the floor at template v0.15.0 and NUC-checks-run-by-nuc

## Problem

Template release v0.16.0 supersedes
NUC-checks-are-bash (now NUC-checks-run-by-nuc) with `NUC-checks-run-by-nuc`. `nuc` 0.14.0
has the old ADR built in at several places (#229):

- `traceability/sensor-tests` asks the self-test of each sensor script to cite the old ADR, and two
  other rules fail that citation once the ADR is superseded, so a project's own sensor has no
  green tree;
- `budget/list` asks `docs/budget.txt` for a line of each `NUC-` ADR, superseded ones included,
  and `docs/adr-refs` fails the line of a superseded one;
- the refusals of the shims, messages, and `nuc explain` texts cite the old ADR by clause, or name
  scripts under `scripts/` that a release from v0.15.0 no longer ships;
- `shell/mode` does not hold `.github/scripts/*.sh`, which `NUC-checks-run-by-nuc §6` binds;
- the pinned shims carry comments a project may not change: they describe the runner, and one line
  is wider than 100 columns;
- the tests of the shims are this repository's duty from v0.16.0 on, by clause 6 of
  NUC-hooks-run-nuc as v0.16.0 has it.

The template's next release, v0.17.0, waits for a `nuc` that knows this.

`nuc upgrade` also writes the template's own plan and backlog into a project (#231). A `[[check]]`
table with `files` passes a tracked file deleted in
the work tree to its program, which then fails on a file that is not there.

Every project that runs `nuc` is on template v0.15.0 or later, but two: brood on v0.14.5 and scout
on v0.14.3. Yet `nuc` still carries what reads a tree of v0.14.2 to v0.14.5: the behaviour of each
rule under the bash of those releases, `nuc upgrade` across the cut, and a parity harness whose
corpus is those releases. The harness is the slowest check of every push, 20 to 28 minutes.

## Solution

A project on template v0.15.0 or v0.16.0 that moves to `nuc` 0.15.0 gets the following:

- its own sensors pass with a self-test that cites `NUC-checks-run-by-nuc`;
- `docs/budget.txt` holds a line of each `NUC-` ADR in force, and no superseded one;
- the shims, messages, and `nuc explain` texts cite `NUC-checks-run-by-nuc` and name what holds on a
  tree without the runner;
- `shell/mode` holds `.github/scripts/*.sh`;
- `nuc upgrade` writes nothing under `docs/plan/` or `docs/backlog/` and lists each such path;
- a declared check with `files` gets only the files the work tree has.

A tree of a release before v0.15.0 is refused, with the advice to take up v0.15.0 with `nuc`
0.14.0 first. `nuc` 0.15.0 no longer carries the behaviour of those releases, `nuc upgrade` across
the cut, or the parity trees of those releases.

## Existing behaviour

- **The floor.** API-releases-from-v0-15-0 (now API-releases-from-v0-16-0) has `nuc` decide each
  release from v0.14.2 on. A rule
  decides a tree up to v0.14.5 as that release's bash does, and the parity harness compares it
  with that bash on the pinned trees of its corpus. A tree held to the list, v0.15.0 on, is
  decided as the last runner of v0.15.0 decided it. That last part must stay: every verdict on
  a tree of v0.15.0 or later, which the copied tables of
  TEST-tables-copied-from-last-runner (now TEST-copied-tables-record-the-bash) and the
  parity tree of the last runner pin.
- **`nuc upgrade`.** It takes a tree across the cut, v0.14.x to v0.15.0, by
  the ADRs of the upgrade from v0.15.0 and from v0.16.0, then
  API-upgrade-reads-no-pinned-hook, now API-upgrade-keeps-sourced-libraries, and from v0.15.0 to
  a later release by the paths the release changes.
  It writes each path the release adds, `docs/plan/` and `docs/backlog/` included. Its tests and
  the replay of this repository's take-up pin it.
- **The rules that #229 changes.** `traceability/sensor-tests`, `budget/list`, and `shell/mode`
  decide a tree held to the list as the last runner did. Each change is a change of a check of a
  release without bash, so it needs an ADR
  (DEV-checks-change-here-after-bash §2 (now DEV-checks-change-here-against-copies)).
- **The shims** are pinned by their blobs in each project. A new shim reaches a project only
  through a new `nuc` and a template release that takes it up.
- **What must stay:** every verdict on a tree of v0.15.0 or later that no ADR of this plan
  changes, every `nuc.toml` that reads today, and every rule ID a `nuc.toml` may name, even one
  that holds nothing.

A project on v0.15.0 or later moves by updating `nuc`. A project before v0.15.0 stays on `nuc`
0.14.0 until it has taken up v0.15.0. The release notes of 0.15.0 name the floor and each changed
check with its ADR.

## Goals served

- G-1, G-9, and Q-2, through
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies): the checks of a
  release without
  bash change only by an ADR of this repository.
- G-4: `nuc upgrade` writes what a project takes up, and nothing of the template's own work.
- G-11: the gate runs the declared checks as their tables ask, `files` by what the work tree has.
- Q-1: a sensor of a project is held to its self-test again, under the successor.
- Q-6: a tree of v0.15.0 or later that is green today stays green, except where an ADR of this plan
  names the change.

## User stories

1. As the maintainer of a derived project on v0.16.0, I want my sensors to pass with a self-test
   that cites `NUC-checks-run-by-nuc`, so that I need not rename them past a rule.
2. As the maintainer, I want `docs/budget.txt` to need no line for a superseded ADR, so that I drop
   the `linguist-generated` workaround.
3. As the maintainer, I want the shims and the messages of `nuc` to cite the ADR in force and the
   paths my tree has, so that my own citation check does not fail on a file I may not change.
4. As the maintainer, I want `shell/mode` to hold `.github/scripts/*.sh`, so that the clause that
   binds those scripts has its check.
5. As the template's maintainer, I want the shims tested in nuc-tools for each refusal and warning,
   with `nuc` and without it, so that the template can stop testing pinned files.
6. As the maintainer taking up a release, I want `nuc upgrade` to leave the template's plan and
   backlog out and list them, so that I delete nothing by hand.
7. As the maintainer, I want a declared check with `files` to skip a file I deleted and did not
   stage, so that the gate does not fail on a file that is not there.
8. As the maintainer of a project before v0.15.0, I want `nuc` 0.15.0 to tell me to take up v0.15.0
   with 0.14.0, so that I know the way rather than read a wrong verdict.
9. As the maintainer of nuc-tools, I want the code, the tests, and the parity trees of the releases
    before v0.15.0 gone, so that each push waits minutes, not half an hour.

## Implementation decisions

- **The order.** One ticket proposes every ADR of the plan first. No ticket that implements an ADR
  starts before the human has accepted it. The floor comes next, as the tracer: every later ticket
  then reads no release before v0.15.0, and its pushes wait for one parity tree, not the corpus.
  Tickets that follow each other and share a seam are one ticket: #231 with the three changed
  checks, and the texts with the shims and their tests.
- **The floor.** The decisions of the maintainer of 2026-12-26:
  - `nuc` 0.15.0 decides template releases from v0.15.0 on, v0.16.0 among them.
  - A tree of an earlier release is refused, by each command that decides a tree, the git hooks
    included: they fail closed (Q-1), since a project's lock pins the `nuc` it runs. The refusal
    names `nuc` 0.14.0 as the release that takes it up to v0.15.0.
  - `nuc upgrade` across the cut goes. It takes a tree from v0.15.0 on to a later release only.
  - The behaviour of each rule under a release up to v0.14.5 goes, and with it each table, case,
    and constant that only those releases need.
  - The parity harness keeps the tree of the last runner of v0.15.0 alone. Its hook scenarios on the
    bash hooks of v0.11.1 and the trees of v0.14.x and of derived projects go.
- **`traceability/sensor-tests`** accepts a self-test that cites `NUC-checks-run-by-nuc` where the
  tree's
  NUC-checks-are-bash (now NUC-checks-run-by-nuc)
  reads superseded by it, and the old ADR where it is in force.
- **`budget/list`** asks a line only of each `NUC-` ADR in force.
- **`shell/mode`** holds `.github/scripts/*.sh` too, beside `scripts/*.sh` and the skills' scripts.
- **The texts.** Each message, refusal, and `nuc explain` text that cites
  NUC-checks-are-bash (now NUC-checks-run-by-nuc) moves
  to the successor by the map of v0.16.0: clauses 1, 2, and 9 to clause 6; clauses 3, 5, and 6 to
  clause 3; clause 4 to clause 4; clause 7 to clause 5; clause 8 has none. Each that names a script
  under `scripts/` that a release from v0.15.0 does not ship leads with what holds on a tree without
  the runner. The `boundary/core` message names the
  directory of the adapter.
- **`docs/check-lists` and `docs/check-tables`** stay known by their IDs, so that each `nuc.toml`
  that names them still reads. On a tree without the runner `docs/check-lists` holds nothing, and
  `docs/check-tables` holds only the checks a project writes itself; their `nuc explain` texts say
  so.
- **The shims** of 0.15.0:
  - their comments name `nuc gate` and `nuc check`, not the runner;
  - their four refusals cite `NUC-checks-run-by-nuc §3` where the tree has that ADR as a file, and
    NUC-checks-are-bash §6 (now NUC-checks-run-by-nuc)
    otherwise, as API-shims-cite-adr-in-force (now API-shims-cite-one-adr) decides;
  - each comment line is within 100 columns.
- **The tests of the shims** assert each refusal and each warning of every shim by its exit code
  and its key, with `nuc` and without it, as clause 6 of NUC-hooks-run-nuc at v0.16.0
  asks.
- **`files`** expands to the paths git lists that the work tree has as a file.
- **`nuc upgrade`** writes no path under `docs/plan/` or `docs/backlog/` of a template release,
  whether the release adds, changes, or deletes it. It lists each with the key
  `upgrade/file:template`. The template preferred this form on #231, since clauses 2 and 7 of
  NUC-large-work-is-planned fix both places.

## Testing decisions

- **The rules.** Each changed rule is tested at its rule seam, with a case in the copied tables
  under the status "decided by <ADR>" for each case that moves.
- **The floor:**
  - a contract test that each command refuses a tree of v0.14.5 and names 0.14.0;
  - the copied tables and the parity tree of the last runner keep every verdict of v0.15.0;
  - the tests that only read a release before v0.15.0 go with their code, each named in the
    hand-off with the reason.
- **`nuc upgrade`** is tested at the upgrade module's seam, with a release that adds a plan, a
  backlog entry, and an ADR: the ADR is written, the other two are listed.
- **The shims** are tested in the hooks' contract tests, one case per refusal and warning, with a
  stand-in `nuc` and without one.
- **`files`** is tested at the seam of `nuc gate`, with a tracked file removed from the work tree.
- **The release** is proven by `nuc gate` on this tree, by the template's run of `nuc gate` and
  `nuc upgrade` with a branch of 0.15.0 (#229), and by the parity of the last runner.

## Out of scope

- The split of the declared checks across gate jobs (#227), in the next release, 0.16.0, with its
  own ADR. The template's v0.17.0 does not wait for it.
- Point 8 of #229, a tree without `.github/` whose gate is red. It needs an ADR on how `nuc` finds
  another host's CI file, in a later release.
- The wish of hivevm/nuc#168, a rule that fails a path under `scripts/` that the tree does not have.
- The take-up of template v0.16.0 by this repository, a branch of its own after the release.
- A port of the shell lint beyond ShellCheck (#218).
- The removal of the rule IDs `docs/check-lists` and `docs/check-tables`.
- Relabelling the gate entries `github: check-github.sh` and `github: sensor-action-refs.sh`, which
  API-gate-runs-runner-lists §13 (now API-gate-runs-the-carried-list §1) fixes; nuc 0.16.0 takes it
  up with a narrowing of that clause.
- Any work in the template repository, and in brood and scout.

## ADR impact

Ticket 01 proposes these through `propose-adr`, and the human accepts each:

- **The floor:**
  - a successor of API-releases-from-v0-15-0 (now API-releases-from-v0-16-0), at v0.15.0, which
    knows v0.16.0 and refuses an earlier
    tree naming 0.14.0;
  - with it, the supersession or the narrowing of each accepted ADR that decides only the releases
    before v0.15.0. Candidates:
    the ADRs of the upgrade from v0.15.0 and from v0.16.0, then
    API-upgrade-reads-no-pinned-hook, now API-upgrade-keeps-sourced-libraries,
    API-hook-fixups-v0-14-2,
    API-releases-from-v0-15-0 (now API-releases-from-v0-16-0),
    TEST-parity-runs-as-declared-check (now TEST-copied-tables-record-the-bash), and the parts of
    DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies),
    ARCH-rules-git-gate-runs-bash, API-gate-runs-runner-lists (now API-gate-runs-the-carried-list),
    and API-hook-checks-without-runner (later API-shims-cite-adr-in-force, API-shims-cite-one-adr)
    that read the bash of a release. The ticket names the final set and the clause table.
- **Under DEV-checks-change-here-after-bash §2 (now DEV-checks-change-here-against-copies):** one
  ADR each for `traceability/sensor-tests`,
  `budget/list`, and `shell/mode`, each with its rule ID and first release, v0.16.0 for the first,
  v0.15.0 for the others.
- **`nuc upgrade`:** an ADR, or a successor of the one in force, for the paths of the template's own
  work, with the set read from the release as its rejected alternative.
- **`files`:** whether skipping a path with no file is within the ADR of declared checks
  (SEC-gate-runs-checks-on-files, now SEC-gate-jobs-split-declared-checks) ("the files git
  lists") or needs its successor; the ticket says which.
- **The shims' red refusal:** API-shims-cite-adr-in-force (now API-shims-cite-one-adr) supersedes
  API-hook-checks-without-runner (then API-shims-cite-adr-in-force, now API-shims-cite-one-adr),
  whose clause on what the shim runs fixes the citation of
  NUC-checks-are-bash §6 (now NUC-checks-run-by-nuc). The review of
  ticket 04 found it, and ticket 04 proposes it, not ticket 01.

The texts, the other lines of the shims, and their tests need no ADR: they follow the map of
v0.16.0 and clause 6 of NUC-hooks-run-nuc at v0.16.0.

The binding ADRs also include API-sensors-ported-to-the-list,
API-rules-read-list-without-scripts (now API-rules-read-the-carried-list),
API-toml-rules-and-hooks, NUC-hooks-run-nuc, NUC-releases-are-semver-tags,
OPS-nuc-version-by-change (now OPS-nuc-minor-names-its-floor),
TEST-tables-copied-from-last-runner (now TEST-copied-tables-record-the-bash), and
TEST-copies-keep-foreign-identifiers.
