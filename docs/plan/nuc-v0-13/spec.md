# Spec: `nuc` learns template releases v0.13.0, v0.13.1, and v0.13.2

## Problem

The template released v0.13.0, v0.13.1, and v0.13.2 of NUC. No derived project has taken them up
yet, and `nuc` 0.3.1 knows none of them:

- **`nuc gate` refuses every runner from v0.13.1 on.** The runner passes three arrays as arguments
  and finds the scripts of a host's adapter under its own subdirectory by a loop. `nuc gate` reads
  neither and exits 2. `nuc hook` takes a runner `nuc gate` cannot read as one that carries the
  documentation check. So in a tree of v0.13.1 or later, the shims of `nuc` 0.3.0 and later refuse
  every commit and every merge. The template cannot take up those shims, and no project can take
  up v0.13.1 with them.
- **`nuc check` checks a tree of v0.13.x as v0.12.x.** On the template's own trees of v0.13.1 and
  v0.13.2 it reports 47 and 49 findings the bash does not: the check lists against a CI of one job,
  and the issue-opener forms in the fixture table of the GitHub adapter. It misses what v0.13.0
  added: a citation of an ADR that is no longer in force, the rule that every keyed check has a
  table its self-test reads, and a marker of identifiers split over two lines.
- **`nuc sense` reports as v0.12.x.** The review-binding sensor reads a hand-off commit with
  trailers from v0.13.1 on and no longer takes a hand-off file. The revision-due, binding ADRs,
  and plain-rules sensors changed at v0.13.0 or v0.13.1. The action references sensor moved into
  the GitHub adapter.
- **The local gate needs bash for new scripts.** The runner of v0.13.2 runs the fixups, budget,
  and boundary checks, the check of the GitHub adapter, and three sensors that now need only git:
  rule load, work measures, and release notes. `nuc` ports none of them.
- **Two requests wait.** Issue #144 asks a hook to refuse the push of a fixup bound for `main`, one
  round of CI before the template's fixups check fails it. Issue #147 asks `nuc measure` to count
  each request toward the branch of its own message, to name a `--branch` that matches nothing,
  and to print the tokens as fresh and cached.

## Solution

A project on template release v0.13.0, v0.13.1, or v0.13.2 runs `nuc` 0.4.0 as it runs `nuc` 0.3.1
on v0.12.x:

- `nuc gate` reads the runner of each of the three releases and runs its list. The host scripts
  run in their place, in-process where `nuc` ports them, and their self-tests leave the local
  gate with them. The shims keep working.
- `nuc check` reports what the bash checks of the release report, the new rules included:
  `docs/check-tables`, `budget/list` and `budget/size`, `boundary/core`, and the three rules of the
  GitHub adapter `github/check-lists`, `github/template-identity`, and `github/opens-no-issue`.
- `nuc gate` passes the fixups check without bash, as its bash passes on every tree without the
  pull request CI hands it.
- `nuc sense` reports as the sensors of the release, byte for byte, rule load, work measures, and
  release notes included.
- `nuc hook pre-push` refuses a fixup on a branch bound for `main`, on a tree of v0.13.0 or later
  whose `nuc.toml` lists the rule. The rule ships off, without `nuc.toml` too.
- `nuc measure` counts each request toward the branch its message names, names a `--branch` that
  selects nothing, and prints the split of fresh and cached tokens on request.

The parity harness holds all of it on pinned trees of the three releases. Once every port has
landed, `nuc` carries the blobs of the three releases, and `nuc gate` runs their scripts
in-process. A tree of v0.13.x on a `nuc` that lacks a port runs the script as bash until then,
never the rules of v0.12.x.

## Existing behaviour

- `nuc gate` reads the `run` lines of the runner with plain words as arguments, and exits 2 on any
  other line. It tells a self-test and a sensor by their path under the scripts directory. Its
  contract tests, its unit tests, and the gate scenarios of the parity harness pin it.
- `nuc hook` answers the documentation check where the runner's list carries its label, and
  takes a list `nuc gate` cannot read as one that carries it. The hook tests pin it.
- `nuc check` decides every release from v0.11.0 on and checks a newer one as the newest it knows,
  v0.12.x. The parity harness pins it on the pinned trees of v0.11.0, v0.11.1, and v0.12.0 and on
  their variants. The copies of the fixture tables of v0.12.0 pin it as well.
- `nuc sense` knows eight sensors and refuses `red-commits`, `release-notes`, `repo-settings`, and
  `work-measures` as unknown. The contract tests and the sensor scenarios pin it.
- `nuc measure` selects each request by the branch on the first of its lines, and exits 2 where
  no request is selected. Its unit tests and its process tests pin it.
- `nuc branch ready` ends its message in `gh pr ready`, as the readiness script of v0.11.0 to
  v0.13.0 does. The branch scenarios pin it.
- What must stay: every finding, exit, and report on a tree of v0.11.0 to v0.12.3, as the parity
  harness, the copies of the tables, and the contract tests show today. A ticket that changes an
  existing test names the reason.

How a project gets there: it takes up `nuc` 0.4.0 through its Feature and its `nuc.toml`. A template
release of v0.13.x turns the new rules on by listing them. Until it does, each new rule is off,
and the gate runs its script as bash (Q-6). The new sensors and the fixups check's pass need no
listing: the gate runs them in-process wherever the script is the template's, as it runs every
ported sensor today, and their verdicts are the bash's.

## Goals served

- G-1: `nuc check` reports as the bash checks of v0.13.0 to v0.13.2, the new rules included.
- G-2: the shims of `nuc` decide on trees of v0.13.x as before. The new refusal of a fixup is
  not claimed under G-2: no bash hook refuses a fixup, so the rule departs from G-2 as it is
  written. The maintainer changes G-2 on their own.
- G-6: each new rule has a stable ID, a key, and an explanation.
- G-8: `nuc measure` counts the requests made on the branch, message by message.
- G-9: `nuc sense` reports as the sensors of v0.13.0 to v0.13.2, three more of them included.
- G-11: `nuc gate` runs the runner's list of v0.13.1 and v0.13.2 and passes or fails as it does.
- Q-1: a form of the runner it does not know, or a library of the host loop that differs, stops
  `nuc gate` with exit 2. A script of v0.13.x runs as bash until every rule of it is ported.
- Q-2: the corpus pins the template at v0.13.0, v0.13.1, and v0.13.2, and the harness compares
  every ported rule, sensor, and runner there.
- Q-4: on a tree of v0.13.2 the local gate needs bash only for the shell lint, the self-tests it
  runs, and the scripts of the project's own.
- Q-6: every new rule ships off, and the new hook rule refuses only where `nuc.toml` lists it.
- Q-7: the rule-load sensor of `nuc` runs no script of the tree. Where the tree's binding ADRs
  sensor is not the template's, it exits 2 instead of guessing (G-9).

## User stories

1. As a maintainer of a derived project, I want to take up template v0.13.2 with the shims of
   `nuc`, so that commits and merges keep passing through the hooks.
2. As a contributor on v0.13.x, I want `nuc gate` to run the scripts of the GitHub adapter as the
   runner does, so that a green push still predicts a green pull request.
3. As a contributor on macOS, I want the fixups, budget, boundary, and GitHub checks and the three
   new git-only sensors to run without bash, so that the local gate needs bash only where the
   template still does.
4. As a maintainer, I want `nuc check` to report no finding the bash of the release does not, so
   that switching a project's checks to `nuc` stays safe.
5. As a maintainer, I want the new checks named by rule IDs with keys and `nuc explain`, so that a
   finding is as stable as every other.
6. As a session, I want `nuc sense review-binding` to read the hand-off commit of v0.13.1, so that
   it tells me what a review saw as the bash does.
7. As a session, I want `nuc sense work-measures`, `release-notes`, and `rule-load`, so that I read
   their reports without bash.
8. As a contributor, I want the push of a fixup on a branch bound for `main` refused at the push,
   so that I fold it before CI fails it.
9. As a contributor on a ticket's branch or a `feat/` branch, I want my fixups left alone, so that
   a review's fixes stay commits of their own until the rebuild.
10. As a maintainer who measures a session that moved between branches, I want each request
    counted toward the branch of its own message, so that a ticket's figure holds only its work.
11. As a maintainer who names a gathered branch, I want a name that selects nothing reported, so
    that a typo does not pass as zero work.
12. As a maintainer writing a hand-off, I want the tokens split into fresh and cached, so that I
    paste one line.
13. As the release manager, I want the version 0.4.0 and the README's range v0.11.0 to v0.13.2, so
    that a project reads what `nuc` decides.

## Implementation decisions

- **The order.** The runner first, then the tables, then the rules and sensors of the template
  that `nuc` ports already with the readiness message, then the corpus, then the new ports, then
  the blobs that turn the gate on. `nuc measure` depends on none of these. The hook rule waits
  only for the first port of the rules, which brings the release v0.13.0 it reads. Both may run at
  any time before the finish. Each ticket names its blockers.
  - The pins follow the ports. A pinned tree shows each function that changed at its release.
    The table of releases must then list that release, and the rule must read it.
  - The ports come before their pins. Each lists its releases as ahead of the corpus, and the
    copies of the tables hold it meanwhile.
  - The new ports follow the pins, since each brings a variant on a tree of its release.
- **The runner.** `nuc gate` reads the runner as API-gate-reads-closed-runner-forms decides:
  - the three range arrays as no argument, since `nuc gate` takes no `--ci`;
  - the host loop by its four lines, rebuilt as the scripts it finds, each labelled
    `<host>: <file>`;
  - a sensor and a self-test by the name of the file.

  The tracer lands this before anything else. Until the blob lines land last, every script of a
  tree of v0.13.x runs as bash, which agrees with the runner by construction.
- **The release constants.** The rules and sensors learn v0.13.0, v0.13.1, and v0.13.2, the
  releases at which a ported check or sensor changed. Each port adds the releases its rule reads,
  with its row in the table of releases. v0.13.2 comes with the boundary check, whose `cli`
  message changes there, and the work-measures and rule-load sensors read it too.
  - The unit test of the gate's blob list holds the newest release of the blob list no older than
    the last release the rules know. The blob lines of v0.13.x land last, so the first port that
    adds a release relaxes the test. It names v0.13.0 to v0.13.2 as ahead of the blob list and
    compares with the last release outside that list. The finish empties the list. No release of
    `nuc` ships between, as the maintainer decided on 2026-12-16.
  - Until the finish, a tree without a release line places a sensor at v0.12.3 for its blobs,
    while `nuc sense` reports as v0.13.x. The relaxed test accepts that gap on the branch alone.
- **The rules nuc ports already.** Each changes as its bash did:
  - `docs/adr-refs` gains the reason `inactive` (v0.13.0);
  - `docs/check-lists` loses the comparisons that moved to the GitHub adapter and counts the
    scripts the host loop finds (v0.13.1);
  - `docs/template-identity` and `docs/opens-no-issue` stop reading what moved to the adapter
    (v0.13.1);
  - `docs/prose-width` changes only inside its function, so its row gives the reason; the
    functions of `docs/adr-header`, `docs/adr-index`, and `docs/adr-supersessions` stay as they
    were, and their rows stay;
  - `traceability/citations` gains the reason `split` (v0.13.0);
  - `traceability/sensor-tests` and `shell/mode` hold the scripts of a host's subdirectory
    (v0.13.1).
- **The new rule `docs/check-tables`** (v0.13.0, host directories from v0.13.1): every keyed check
  has a table its self-test reads, with the reasons `absent`, `untested`, and `unread`. It joins the
  rules of the documentation check in the gate's table from v0.13.0 on.
- **The sensors nuc ports already.** plain-rules and binding-adrs change at v0.13.0 and v0.13.1,
  revision-due at v0.13.0 and v0.13.1, and review-binding at v0.13.0 and in a redesign at v0.13.1.
  The redesign reads the hand-off commit with the trailers `Reviewed-tree:` and `Reviewed-base:`
  and takes no hand-off file. Its finder of the hand-off commit is shared with work measures and
  release notes.
- **The fixups check** (v0.13.0) is no rule of `nuc check`. `nuc check` takes no pull request,
  and without one the bash passes on every tree, so no edit could make a rule fire. The gate maps
  its line without arguments to that pass, as API-gate-reads-closed-runner-forms decides. The
  hook rule judges fixups at the push instead.
- **The new checks.** Each is a rule of `nuc check` from the release that brings it, with its
  bash's keys:
  - `budget/list` and `budget/size` (v0.13.1), with words counted as the bash's `wc -w` counts
    them.
  - `boundary/core` (v0.13.1), with the reasons `cli` and `adapter`.
  - `github/check-lists`, `github/template-identity`, and `github/opens-no-issue` (v0.13.1), the
    rules of the GitHub adapter's check. Much of their reading moves over from the rules of the
    documentation check.

  Each brings a copy of its table, its parity row, its variant, its rule keys, and its
  explanation. The gate's table names it with its release in the last ticket.
- **The new sensors**, as API-sensors-ported-while-git-only decides: work measures and release
  notes from v0.13.1, rule load from v0.13.2. The rule-load sensor takes the binding ADRs report
  from `nuc`'s own port and runs no script. It exits 2 by blob where the tree's binding ADRs
  sensor, or a library of it, is not the template's file, as the maintainer decided on
  2026-12-16. Its blobs are the gate's, so the harness compares it from the finish on.
- **The hook rule** `hook/push-fixups`, as API-hook-refuses-fixups-for-main decides. It ships
  off, with or without `nuc.toml`, and refuses only where `nuc.toml` lists it (Q-6), as
  API-releases-decided-new-hooks-off decides for a `hook/` rule added after the port of the bash
  hooks. This repository's guide gets its row in Part B, when this repository lists the rule.
- **`nuc measure`** (#147):
  - a request counts toward the branch its message names, each line by its own `gitBranch`;
  - a `--branch` that selects no request is named on the standard error, and the run goes on where
    another branch selects some;
  - a new option prints `tokens <fresh> + <cache reads> cached` before the last line, fresh being
    the input, cache written, and output tokens. The last line stays `tokens <n>`, as
    API-command-line-declares-checks decides.

  `nuc measure` reads no Measures line. The template's line of v0.13.2 carries no tokens, and
  nothing changes for it.
- **The readiness message.** `nuc branch ready` words its last line as the readiness script of the
  tree's release: from v0.13.1 on, it says to mark the pull request ready on the host. Its rebase
  keeps an empty hand-off commit, as the script's does. A ticket of its own lands it before the
  pins, whose branch scenarios compare it.
- **The finish, fail closed.** The blob lines of v0.13.0, v0.13.1, and v0.13.2 land last, with the
  gate's table, its release constants, and the moved action references sensor. A blob line before
  the ports would run the rules of v0.12.x in-process on a tree of v0.13.x, which fails open.
  - Each entry of the gate's table gets a first release, and a last one where the template moved
    or dropped its file: a sensor from the release whose runner runs it, by a `run` line or the
    host loop; the fixups pass from v0.13.0; the action references sensor at its old path up to
    v0.13.0 and at the host's from v0.13.1. Today a sensor's entry carries no release.
  - So the blob-list unit test asks a blob of each entry exactly between its first and last
    release: it fails on a missing blob in the range and on a blob outside it. The tickets that
    add such entries name that change of the existing test, with its reason. A sensor's line on
    a tree before its first release runs as bash, never in-process.
- **The documents.** The README names the releases `nuc` decides, v0.11.0 to v0.13.2, and the new
  rules and sensors. The overview names the host scripts and the new modules. The specification
  changes only in the release range and the names of newly ported checks, in a commit of its
  own, as the maintainer granted on 2026-12-16.
- **The version.** 0.4.0, a minor: new rules, a new hook rule, an option, and three template
  releases `nuc` now ports (OPS-nuc-version-by-change §2). Nothing is removed or given another
  meaning. The release runs after the `feat/` branch merges, as 0.3.1 did.

## Testing decisions

- The process seam of the contract tests, on fixture repositories through the real git CLI with a
  home of their own, for `nuc gate` on runners of each form, `nuc sense` on the new sensors and
  release refusals, and `nuc check` on the new rules. The prior art is the gate's and the sensors'
  contract tests.
- The copies of the template's tables at v0.13.2, with their new steps, for every rule `nuc` ports
  and for plain-rules. A case that does not agree yet is listed as pending on the ticket that ports
  it.
- The parity harness on pinned trees of v0.13.0, v0.13.1, and v0.13.2: the rules, the sensors on
  their scenarios, the branch scenarios, and the gate scenarios against the runner of v0.13.2.
  New keys get variants. The new checks run beside the five bash checks the harness runs today.
- The hook rule in the hook tests, its cases those of the fixups table that judge a pull request
  into `main`. The hook scenarios stay on the bash hooks up to v0.11.1, which the rule never
  reaches.
- `nuc measure` in its unit tests of the selection and its process tests on fixture transcripts.
- Each test names how it was seen to fail before the change.

## Out of scope

- The take-up of v0.13.2 in this repository, its CI of one job, its `nuc.toml`, and the move of its
  gate to 0.4.0: a later spec, Part B.
- `--ci` for `nuc gate`, and running `nuc gate` in CI.
- The sensors red commits and repository settings, the shell lint, and the readiness and drop
  scripts beyond the message.
- `nuc upgrade` flagging removed clauses, and issue #148.
- The template's listing of the new rules in its `nuc.toml`.
- Any change to an ADR in force, and to the specification beyond the grant above. Four texts of
  the specification are the maintainer's, outside the grant:
  - G-2 holds a hook to its bash hook, and the new hook rule has none;
  - G-8 counts the tokens "as the Measures line counts them", and the template's line has carried
    no tokens since v0.13.0;
  - Q-7 names "the scripts of the runner's list", and the list now holds the host scripts the loop
    finds;
  - Q-12 names `nuc sense review-binding --hand-off`, which v0.13.1 drops; it still holds for the
    trees before.

## ADR impact

Bind this work, as the binding ADRs sensor lists them for the gate, the hooks, the sensors, the
rules, `nuc measure`, the parity harness, and the documents:

- NUC-checks-are-bash, NUC-hooks-run-nuc, NUC-main-only-via-pr, NUC-releases-are-semver-tags,
  NUC-decisions-cite-tests, NUC-documents-are-fixed, NUC-design-is-revised;
- API-command-line-declares-checks, API-config-refusals-keyed, API-releases-decided-new-hooks-off,
  API-hook-contract-runs-gate, API-reads-outside-without-repo-links,
  API-output-formats-carry-reason, API-branch-commands-keep-remote-hooks;
- ARCH-rules-git-gate-runs-bash, ARCH-rules-hooks-plans-with-findings,
  ARCH-branch-cores-act-through-shell;
- SEC-gate-runs-declared-commands, SEC-gates-switch-per-check, SEC-git-transport-on-users-route,
  SEC-repository-commands-neutralized-in-submodules;
- TEST-parity-corpus-from-v0-11, TEST-template-tables-alone, TEST-hook-scenarios-on-bash-hooks,
  TEST-fixtures-with-own-home, TEST-copies-keep-old-identifiers;
- OPS-nuc-version-by-change, OPS-coverage-names-unrun-lines, DEV-one-agent-one-ticket.

Four ADRs go with this plan, each in a commit of ADRs only:

- API-gate-reads-closed-runner-forms, the successor of API-gate-runs-check-all-list: the closed
  forms of the runner, the host loop, a script the template's script runs counted as a library,
  and the fixups check's pass. The tracer implements its reading of the runner.
- API-sensors-ported-while-git-only, the successor of API-sensor-cores-ask-the-shell: its *Not
  ported* clause refuses two of the sensors the maintainer chose to port, by name.
- API-hook-refuses-fixups-for-main: the new hook rule, and the branch prefixes it relies on.
- API-releases-decided-new-hooks-off, the successor of API-releases-decided-from-v0-11: its
  clause 11 turned every `hook/` rule on without `nuc.toml`, which would turn the new hook rule on
  with an update of `nuc` alone. The successor keeps a `hook/` rule added later off until
  `nuc.toml` lists it, and restates every other clause.

The ports of the existing and the new checks need no ADR of their own. The rules that need only
git are ported under ARCH-rules-git-gate-runs-bash. A rule checks a tree as the bash of its
release under API-releases-decided-new-hooks-off, so a new rule reports nothing before its release.
Their rows, variants, and pins follow TEST-parity-corpus-from-v0-11, their tables
TEST-template-tables-alone, and their place in the gate API-gate-reads-closed-runner-forms.
`nuc measure` keeps its last line, so API-command-line-declares-checks holds for #147 as it
stands.

The maintainer flips each of the four once the tickets that implement it are implemented, reviewed,
and green: the gate's and the sensors' successors after the finish, which brings the blob lines rule
load's parity needs, and the two of the hook rule after ticket 19. The flip of a successor moves the
citations of its predecessor.
