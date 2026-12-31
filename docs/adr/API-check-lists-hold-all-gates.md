# API-check-lists-hold-all-gates: Each rule that read the runner or the scripts reads what takes their place, and `github/check-lists` holds each entry of the list `nuc` carries to a gate job and each script of a workflow that is no gate to a check

- **Status:** 🟢 accepted
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the rules `docs/check-lists`, `github/check-lists`, `budget/list`, `budget/size`, and `traceability/coverage` on a template release whose list `nuc` carries, the reasons `missed`, `label`, and `unrun` of `github/check-lists`, the scripts it reads of the workflows `not_gates` of `nuc.toml` names, the review-binding sensor's reading of the budget list there, the list of `NUC-` ADRs `nuc` carries per such release as cited by its own tests, the test that holds that list to this repository's markers, and the cases of `tests/tables.cases` these rules move
- **Supersedes:** [API-check-lists-hold-every-gate](API-check-lists-hold-every-gate.md)

## Context

No template release from v0.15.0 on ships `scripts/` (issue #203), and `nuc` decides the releases
from v0.16.0 on (API-floor-at-v0-16-0). Five rules of `nuc check` read the runner or the scripts.
They would fail on every tree `nuc` decides:

- `docs/check-lists` held `scripts/check-all.sh` to run every script under `scripts/`. It reported
  `absent` without the runner.
- `github/check-lists` compared the workflows with the runner's list. It reported `absent` without
  the runner.
- `budget/list` read the baseline `scripts/budget.txt`. It reported `absent` without the file.
  `budget/size` and the review-binding sensor read the same file.
- `traceability/coverage` fails on each accepted ADR that no `Verifies:` marker cites. At the
  template's `main` of 2026-12-23 (e3be5dd2), every marker that cites one of its fifteen accepted
  `NUC-` ADRs stands in a file under `scripts/`. Without the scripts, all fifteen lose every
  citation, in the template and in every project that takes the release up.

A change of what a check decides is this repository's to make
(DEV-checks-change-here-against-copies). The maintainer decided each on 2026-12-23:

- the template moves the baseline to `docs/budget.txt` in the same release;
- `docs/check-lists` has nothing to compare without a runner;
- the tests of `nuc` cite the `NUC-` ADRs whose decisions they verify. A project's coverage counts
  them where its `NUC-` ADR is the template's.

The drop list in issue #203 of 2026-12-24 holds `budget/list` to serve the template alone. A
derived project adds no `NUC-` file. A second comment of that day shows that `nuc.toml` cannot keep
the rule to the template. A take-up hands the template's `nuc.toml` to each project that left its
file, and the budget rules with it.

`budget/list` tells the template by `TEMPLATE-SETUP.md`, as its bash did. In a project it holds the
form of the list alone. `budget/size` counts each item a line names, in a project too. A skill of
the template that the project changed then fails it. The base is the template's in every project
(NUC-base-is-fixed). So the maintainer decided on 2026-12-24 that `budget/size` counts only the
base in a project.

Issue #227 asks to split the declared checks between gate jobs, each running
`nuc gate --ci … --only <label>`. The maintainer decided on 2026-12-26 that each entry of the list
must run in some job. On 2026-12-27 they decided that under `--ci` every job runs
`github/check-lists`, whatever `--only` selects (SEC-gate-jobs-split-declared-checks §10). So a
step with `--only` counts only for the entries it names, and the rule has the reasons `missed` and
`label`.

Up to template release v0.14.5, a workflow that is no gate stood on a `# Not a gate:` line of
`scripts/check-all.sh`. Such a workflow may run its own commands. `github/check-lists` held each
script it runs to a `run` line of the runner, with the reason `unrun`. So a script that only a
release workflow runs was still run by the local gate. API-toml-minimum-rules-workflows moves those
workflows into `not_gates` of `nuc.toml`. Without a further hold, a workflow under `not_gates` may
run any script (nuc-tools#220).

The derived project's scenario: `release.yml` stands under `not_gates` and runs
`scripts/release.sh`. A change renames or drops the `[[check]]` table that runs that script.
`nuc check` passes. The release workflow then runs a script the gate no longer runs, and nobody sees
it until a release fails.

API-check-lists-hold-every-gate decided all of the above. On 2026-12-31 the maintainer decided that
a derived tree gets no budget finding at all (API-budget-silent-on-derived-trees). The budget clause
of API-check-lists-hold-every-gate, clause 4, decided otherwise there. So did a sentence of its
Enforcement. An ADR's text does not change once a human has flipped its status
(NUC-decisions-are-proposed-then-accepted §6). So this ADR restates it whole, every clause under its
number. It changes only the derived tree of clause 4 and that sentence. The plan is ticket 06 of
`docs/plan/template-governance/`, after hivevm/nuc-tools#300.

## Decision

We will have each rule that read the runner or the scripts read what replaces them, and
`github/check-lists` hold every gate.

1. **The releases.** Each clause below holds on a tree whose list's release is one `nuc` carries a
   list for (API-gate-runs-lists-per-release §1). `nuc` decides no other tree.
2. **`docs/check-lists`.** The rule reports nothing on such a tree.
3. **`github/check-lists`.** The rule compares the workflows with the labels of the list `nuc`
   carries, in place of the runner's list.
   - A gate step of SEC-gate-jobs-split-declared-checks §8 without `--only` counts for every entry.
     One with `--only` counts for the entries its labels name, and for no other.
   - Each entry of the list must run in some job of `checks.yml`, by the whole list or by its
     label. The rule fails an entry that no job runs, with the reason `missed`. An entry whose
     rules `nuc.toml` all leaves off needs no job.
   - The rule fails a label of `--only` that names no check of the list and none `nuc.toml`
     declares, with the reason `label`.
   - On a tree without `.github/`, the rule reports nothing, as
     API-tree-without-adapter-reports-nothing decides.
   - Each other finding stays as the rule's ADRs and its table copy decide.
   - The change of this clause decides on every release `nuc` decides. It changes a check of a
     release without bash, as DEV-checks-change-here-against-copies §2 asks to name. A tree that
     was green stays green, since a step without `--only` counts as before. The case
     `nuc gate --ci that runs one check by --only` of the copy `check-github` moves: its label
     `docs` names no check, so the rule fails it with `label`, not `inline`, and every entry with
     `missed`. It is listed in `tests/tables.cases` as decided by this ADR, and so is each other
     case the change moves.
4. **The budget list.** `budget/list`, `budget/size`, and the review-binding sensor read the
   baseline at `docs/budget.txt`, in place of `scripts/budget.txt`.
   - The format, the findings, and their keys stay.
   - A tree that still has `scripts/budget.txt` and no `docs/budget.txt` gets `budget/list` with
     the reason `absent`, as a tree without the file does.
   - On a tree without `TEMPLATE-SETUP.md`, a derived project, this clause does not decide the two
     rules, the bullets above included. What `budget/list` and `budget/size` report there is
     decided by API-budget-silent-on-derived-trees.
   - A project in its setup still has `TEMPLATE-SETUP.md`. Both rules read it as the template until
     the setup removes the file, as its bash read it. Its own skill is then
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
6. **The scripts of a workflow that is no gate.** `github/check-lists` holds, on every tree `nuc`
   decides, each script that a workflow under `not_gates` runs to a check `nuc gate` runs.
   - The rule reads the scripts of a workflow under `not_gates` as it read them of a
     `# Not a gate:` workflow of the runner.
   - A script is held where either of two names it. One is a `[[check]]` table of `nuc.toml`, by a
     string of its `run`. The other is an entry of the list `nuc` carries for the release, by the
     script the entry ports.
   - A script that neither holds is a finding at `nuc.toml`, with the reason `unrun`. Its message
     names the script and says that CI and the local gate disagree, as the runner's finding did.
   - A tree of a release up to v0.14.5, which its bash decided, is refused, as
     API-floor-at-v0-16-0 §1 decides.
   - A case of `tests/tables.cases` that the change moves is listed as decided by this ADR, with
     its cause.

**Out of scope:**

- the move of the baseline and of the files in the template, which its maintainer makes;
- the sensors, which API-sensors-ported-or-own decides;
- a release after v0.15.0 that moves another file;
- how gate jobs split the declared checks, which SEC-gate-jobs-split-declared-checks decides;
- the adequacy of a test that cites a `NUC-` ADR, which stays with review
  (NUC-decisions-cite-tests);
- the commands of a workflow that is no gate that are no script;
- which workflows are no gate, which API-toml-minimum-rules-workflows decides;
- the releases with bash, which `nuc` refuses (API-floor-at-v0-16-0).

## Latitude

None.

## Alternatives considered

- **Leave clause 4 as it stood, and let the newer ADR prevail** — no restatement. But two ADRs in
  force would then decide one tree two ways, and a reader could not tell which binds.
- **Each rule decides as before on a tree whose list `nuc` does not carry** — what
  an earlier ADR in its clause 1 decided. It did not
  stand: `nuc` decides no such tree (API-floor-at-v0-16-0).
- **A gate step with `--only` counts for every entry** — what an earlier ADR in its clause 3
  decided. No new reason. But a split where every job
  names its checks would leave an entry no job runs, and CI green (Q-1).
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
- **Leave the hold of a script of a workflow that is no gate to review** — no change. But a
  project's ADR then keeps a guarantee the runner kept by a check, and a release fails late.
- **A new key of `nuc.toml` listing the scripts of each workflow** — explicit, but a second list
  to keep beside the tables, which drifts from them as the runner's lines would.
- **A reason of its own for such a script** — but the cause is the one `unrun` names. A second word
  for one cause would split a key a reader already branches on.
- **The finding at the workflow's line** — it points at the step, but the runner's finding stood at
  the runner, the list that lacks the script. Here that list is `nuc.toml`.

## Sources / Prior art

- The template's tree at e3be5dd2, `git grep 'Verifies:'`: each of its 32 files with a marker that
  [NUC-decisions-cite-tests §2](NUC-decisions-cite-tests.md) counts lies under `scripts/`. The other
  hits are Markdown, which that clause does not count, and one pattern in
  `.agents/skills/normalize/remap.sh`, which is no marker.
- This repository's tests at 166e0c5b cite six of the fifteen `NUC-` ADRs.
- The maintainer's answers of 2026-12-23, 2026-12-24, 2026-12-26, and 2026-12-27.
- The maintainer's answers of 2026-12-31 on ticket 06 of `docs/plan/template-governance/`.
- nuc-tools#220, and the backlog entry of nuc-tools that recorded it on 2026-12-25.
- `src/rules/github_check_lists.rs` as it stands on 2026-12-26: the scripts a workflow that is no
  gate runs, held to the runner's `run` lines with the reason `unrun`.

## Consequences

- Positive: the rules keep their sense on a release without scripts. `github/check-lists` still
  catches a workflow that does not gate, and the budget still holds (Q-1).
- Positive: a base ADR stays covered by a real test, the one in the repository that decides it
  (DEV-checks-change-here-against-copies).
- Positive: a project that takes up the template's `nuc.toml` keeps the budget rules green, since
  they report nothing on its tree (API-budget-silent-on-derived-trees).
- Positive: a split of the gate leaves no entry of the list unrun in silence (Q-1).
- Positive: a script only a workflow that is no gate runs is run by the local gate too, as it was
  under the runner (Q-1).
- Negative: this repository's tests must cite each `NUC-` ADR whose decision they verify.
- Negative: a project's coverage depends on the release of `nuc` it runs. A `nuc` without the set
  fails a project of that release.
- Negative: four rules and a sensor read the release, and each needs a test on a tree with and
  without the scripts.
- Negative: in a project, no change of the template's rule text is counted
  (API-budget-silent-on-derived-trees).
- Negative: a project that splits its gate names each entry of the list in some job, or keeps one
  job without `--only`.
- Negative: a tree whose release workflow runs a script no table runs turns red under 0.14.0. The
  release notes of 0.14.0 name the rule (DEV-checks-change-here-against-copies §4).
- Follow-ups: how the template's `NUC-` texts name the tests of `nuc`, decided in the template.

## Enforcement

`src/rules/traceability_coverage.rs` must cite this ADR with
`Verifies: API-check-lists-hold-all-gates` in its unit tests. They must check:

- on a tree of a release with a list, an accepted `NUC-` ADR without a marker passes. The set
  holds it, and its blob is the listed one;
- it fails where its blob differs, or where the set does not hold it.

`tests/releases.rs` must cite it too, and hold the set to the `NUC-` identifiers of this
repository's `Verifies:` markers under `src/` and `tests/`.

The unit tests of `docs/check-lists`, `github/check-lists`, `budget/list`, and `budget/size` must
cite it. They must check each rule on a tree of a release with a list, with and without the
scripts. On a tree without `TEMPLATE-SETUP.md`, what the unit tests of `budget/list` and
`budget/size` check is decided by API-budget-silent-on-derived-trees. The unit tests of both rules
must pin a project in its setup. It has a skill of its own and a changed skill of the template. The
unit tests of the review-binding sensor must check that it reads `docs/budget.txt` there.

The unit tests of `github/check-lists` must check clause 3:

- a step with `--only` counts for the entries it names, and one without it for every entry;
- an entry no job runs fails with `missed`, and one whose rules are all off passes without a job;
- a label that names no check fails with `label`.

The unit tests of `github/check-lists` must check clause 6:

- `release.yml` under `not_gates` runs `scripts/release.sh`, and no table runs it: the rule fails
  at `nuc.toml` with `unrun`;
- a table whose `run` names `scripts/release.sh` passes it;
- a script an entry of the list `nuc` carries ports passes.
