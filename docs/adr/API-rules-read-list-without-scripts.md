# API-rules-read-list-without-scripts: On a template release without scripts, each rule that read the runner or the scripts reads what takes their place

- **Status:** ⚪ superseded by API-rules-read-the-carried-list
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl
- **Applies to:** the rules `docs/check-lists`, `github/check-lists`, `budget/list`, `budget/size`, and `traceability/coverage` on a template release whose list `nuc` carries, the review-binding sensor's reading of the budget list there, the list of `NUC-` ADRs `nuc` carries per such release as cited by its own tests, and the test that holds that list to this repository's markers

## Context

Template release v0.15.0 ships no `scripts/` (issue #203). Four rules of `nuc check` read the
runner or the scripts, and they would fail on every tree of that release:

- `docs/check-lists` holds `scripts/check-all.sh` to run every script under `scripts/`. It reports
  `absent` without the runner.
- `github/check-lists` compares the workflows with the runner's list. It reports `absent` without
  the runner.
- `budget/list` reads the baseline `scripts/budget.txt`. It reports `absent` without the file.
  `budget/size` and the review-binding sensor read the same file.
- `traceability/coverage` fails on each accepted ADR that no `Verifies:` marker cites. At the
  template's `main` of 2026-12-23 (e3be5dd2), every marker that cites one of its fifteen accepted
  `NUC-` ADRs stands in a file under `scripts/`. Without the scripts, all fifteen lose every
  citation, in the template and in every project that takes the release up.

API-gate-runs-runner-lists §13 leaves these rules open, and DEV-checks-change-here-after-bash has
an ADR of this repository decide them. The maintainer decided each on 2026-12-23:

- the template moves the baseline to `docs/budget.txt` in the same release;
- `docs/check-lists` has nothing to compare without a runner;
- the tests of `nuc` cite the `NUC-` ADRs whose decisions they verify. A project's coverage counts
  them where its `NUC-` ADR is the template's.

The drop list in issue #203 of 2026-12-24 holds `budget/list` to serve the template alone. A
derived project adds no `NUC-` file. A second comment of that day shows that `nuc.toml` cannot keep
the rule to the template. A take-up hands the template's `nuc.toml` to each project that left its
file, and the budget rules with it.

`budget/list` tells the template already, by `TEMPLATE-SETUP.md`, as its bash does. In a project
it holds the form of the list alone. `budget/size` counts each item a line names, in a project too.
A skill of the template that the project changed then fails it. The base is the template's in every
project (NUC-base-is-fixed). So the maintainer decided on 2026-12-24 that `budget/size` counts only
the base in a project.

## Decision

We will have each rule that read the runner or the scripts read what takes their place on a
template release whose list `nuc` carries.

1. **The releases.** Each clause below holds on a tree whose list's release is one `nuc` carries a
   list for (API-gate-runs-runner-lists §13). On every other tree, each rule decides as before.
2. **`docs/check-lists`.** The rule reports nothing on such a tree.
3. **`github/check-lists`.** The rule compares the workflows with the labels of the list `nuc`
   carries, in place of the runner's list. A gate step that runs `nuc gate --ci` counts for every
   entry. Each other finding stays as the rule's ADRs and its table copy decide.
4. **The budget list.** `budget/list`, `budget/size`, and the review-binding sensor read the
   baseline at `docs/budget.txt`, in place of `scripts/budget.txt`.
   - The format, the findings, and their keys stay.
   - A tree that still has `scripts/budget.txt` and no `docs/budget.txt` gets `budget/list` with
     the reason `absent`, as a tree without the file does today.
   - On a tree without `TEMPLATE-SETUP.md`, `budget/size` counts only the items of the base:
     `AGENTS.md` and each `NUC-` ADR. It skips a line that names another item, such as a skill.
     `budget/list` holds the form of the list alone there, as before.
   - A project in its setup still has `TEMPLATE-SETUP.md`. Both rules read it as the template until
     the setup removes the file, as its bash reads it. Its own skill is then
     `budget/list:missing`, and a skill of the template it changed counts in full. The case is
     accepted, since the setup ends it.
5. **The citations of `nuc`.** `nuc` must carry, for each such release, the set of `NUC-` ADRs that
   a `Verifies:` marker in this repository's tests cites.
   - `traceability/coverage` counts an accepted `NUC-` ADR of the tree as cited where two things
     hold. The set holds it. Its file's blob is the one `docs/adr/NUC.blobs` lists for it.
   - A `NUC-` ADR whose file differs from that blob counts only by a marker of the tree.
   - A test of this repository must hold the set to the markers of its tests. It fails where a
     `NUC-` ADR stands in the set that no marker cites, or one that a marker cites stands outside
     it.
   - The other clauses of `traceability/coverage` stay. A marker of the tree still counts.

**Out of scope:**

- the move of the baseline and of the files in the template, which its maintainer makes;
- the sensors, which the successor of API-sensors-ported-by-git decides;
- a release after v0.15.0 that moves another file;
- the adequacy of a test that cites a `NUC-` ADR, which stays with review
  (NUC-decisions-cite-tests).

## Latitude

None.

## Alternatives considered

- **Each rule reports nothing without the scripts** — simple, but `github/check-lists` would stop
  catching a workflow that skips the gate, and the budget of the rule text would go unchecked.
- **`docs/check-lists` binds each script under `scripts/` to a check `nuc.toml` declares** — it
  catches a project's script that no check runs, but it needs a new mark for a script that runs on
  instruction. The maintainer chose to report nothing.
- **The `NUC-` ADRs are exempt from coverage on such a release** — the simplest. But no test then
  stands behind a base ADR, and the exemption would hold for a project that changed one.
- **The template ships a file of markers without a test** — no change in `nuc`, but each marker
  would cite no test, against the sense of NUC-decisions-cite-tests.
- **`nuc.toml` keeps the budget rules to the template** — no test in `nuc`, but a take-up hands the
  template's file to each project that left its own, and the rules with it.
- **`nuc upgrade` leaves the budget rules out of a project's `nuc.toml`** — one fixed exception in
  the take-up. But a project's own edit of the file could still turn them on.
- **A part of the template's `nuc.toml` that a take-up leaves out** — more general, but a new form
  of the file for one rule.
- **The notes of v0.15.0 ask each project to turn the rules off** — no change in `nuc`, but a step
  by hand in every take-up.
- **`nuc` carries the budget baseline per release** — no file to move, but the template itself has
  to edit the baseline when its rule text changes. So the file must stay in a tree.

## Sources / Prior art

- The template's tree at e3be5dd2, `git grep 'Verifies:'`: each of its 32 files with a marker that
  [NUC-decisions-cite-tests §2](NUC-decisions-cite-tests.md) counts lies under `scripts/`. The other
  hits are Markdown, which that clause does not count, and one pattern in
  `.agents/skills/normalize/remap.sh`, which is no marker.
- This repository's tests at 166e0c5b cite six of the fifteen `NUC-` ADRs.
- The maintainer's answers of 2026-12-23.

## Consequences

- Positive: the rules keep their sense on a release without scripts. `github/check-lists` still
  catches a workflow that does not gate, and the budget still holds (Q-1).
- Positive: a base ADR stays covered by a real test, the one in the repository that decides it
  (DEV-checks-change-here-after-bash).
- Negative: this repository's tests must cite each `NUC-` ADR whose decision they verify. Nine of
  the fifteen carry no such marker yet. The ported tests of the bash self-tests are where they go.
- Negative: a project's coverage depends on the release of `nuc` it runs. A `nuc` without the set
  fails a project of that release.
- Negative: four rules and a sensor read the release, and each needs a test on a tree with and
  without the scripts.
- Positive: a project that takes up the template's `nuc.toml` keeps the budget rules green, since
  its base is the template's.
- Negative: in a project, a change of a skill of the template goes uncounted.
- Follow-ups: how the template's `NUC-` texts name the tests of `nuc`, decided in the template.

## Enforcement

`src/rules/traceability_coverage.rs` must cite this ADR with
`Verifies: API-rules-read-list-without-scripts` in its unit tests. They must check:

- on a tree of a release with a list, an accepted `NUC-` ADR without a marker passes. The set
  holds it, and its blob is the listed one;
- it fails where its blob differs, or where the set does not hold it;
- on a tree of v0.14.5, it fails as before.

`tests/releases.rs` must cite it too, and hold the set to the `NUC-` identifiers of this
repository's `Verifies:` markers under `src/` and `tests/`.

The unit tests of `docs/check-lists`, `github/check-lists`, `budget/list`, and `budget/size` must
cite it. They must check each rule on a tree of a release with a list, with and without the
scripts. The unit tests of `budget/size` must check such a tree without `TEMPLATE-SETUP.md`. There
a line of a skill is skipped, and a line of the base still counts. The unit tests of both rules
must pin a project in its setup. It has a skill of its own and a changed skill of the template. The
unit
tests of the review-binding sensor must check that it reads `docs/budget.txt` there.
