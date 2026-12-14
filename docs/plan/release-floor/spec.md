# Spec: `nuc` decides template releases from v0.11.0 on

## Problem

The parity check is the slowest check of this repository, about 800 to 1000 seconds on every push.
It runs the bash and `nuc` on nineteen pinned trees, eleven of them on template releases v0.5.0 to
v0.10.0, and runs the scenarios of the sensors, the hooks, and the branch commands on each template
tree among them. No project runs the checks, sensors, or hooks of `nuc` on those releases: projects
run them from template release v0.12.0 on, and a project on an older release runs the template's
own bash scripts. Its one use of `nuc` is `nuc upgrade`, which takes up v0.12.0 from v0.9.0 to
v0.11.1. Still every rule, sensor, and hook of `nuc` carries a branch, unit tests, and variants for
each release at which a bash check changed since v0.5.0. A contributor who ports a template change
reads, tests, and keeps all of them.

The table of the rules per release that `nuc gate` needs (ticket 02 of the plan of `nuc gate`) has
a row for each of those releases as long as `nuc` decides them.

## Solution

`nuc check`, `nuc sense`, and `nuc branch` decide a tree of template release v0.11.0 or later. A
tree of an earlier release is not decided, exit 2, whichever rules are turned on, where today the
floor is v0.5.0. `nuc hook`
decides such a tree as v0.11.0 and refuses nothing for its release. The parity corpus pins the
template from v0.11.0 on and the derived repositories at current commits of their `main`, all on
v0.11.0 or later. Each rule, sensor, and hook keeps one behaviour below v0.12.0, and the code and
tests of the releases before go. `nuc upgrade` keeps its own bound, v0.9.0: it reads the old
release by its blobs and has no branch per release.

This work lands before ticket 02 of the plan of `nuc gate`, so that the table of that ticket starts
at v0.11.0. The plan of `nuc gate` is not changed by this work; this spec names the order.

## Existing behaviour

- `nuc check` refuses a tree whose README names a release before v0.5.0, exit 2, only when a rule
  turned on reads the release. Its contract and release tests pin it, and so does the parity
  self-test, which refuses a corpus entry before v0.5.0.
- `nuc sense` and `nuc branch` refuse a tree whose release has no such sensor or script: before
  v0.5.0 for most, before v0.8.0 for two sensors, before v0.11.0 for `nuc branch ready`; three
  sensors decide every release from v0.1.0 on. Their contract tests pin each refusal.
- `nuc hook` decides a release before v0.5.0 as v0.5.0. Its unit tests and the hook scenarios pin
  its answers per release: `pre-commit` answers 4 off `main` from v0.9.0 and 0 before, the draft
  notice is worded per release, and a merge on a `feat/` branch is decided from v0.11.0.
- The rules switch behaviour at v0.6.0, v0.6.1, v0.7.0, v0.8.0, v0.9.0, v0.10.0, and v0.12.0. Every
  rule checks v0.11.0 and v0.11.1 as v0.10.0, which the parity corpus shows on their trees.
- Three rules, `docs/adr-numbering`, `docs/inherited-adrs`, and `docs/no-draft-on-main`, report
  nothing from v0.9.0 on, since the bash of that release dropped their checks with the numbered
  record. The configuration of v0.12.0 still turns them on, so their IDs stay known (Q-6).
- What must stay: every finding, exit, and report on a tree of v0.11.0 or later, as the parity
  harness, the copies of the template's fixture tables, and the contract tests show today. A
  ticket that removes a branch removes only tests of releases before v0.11.0. Each test it changes
  or removes names its reason.

## Goals served

- Q-2: the parity harness keeps comparing every release a project runs `nuc` on, and runs fast
  enough to stay in every push.
- Q-6: no project that runs `nuc` turns red; each is on v0.12.0 or later.
- Q-1: a tree of a release `nuc` no longer decides stops it with exit 2.
- G-1, G-2, G-9: their criteria name the floor once the specification takes it up (ticket 01).

## User stories

1. As the maintainer, I want the parity check to run on the releases projects run `nuc` on only, so
   that a push waits minutes less.
2. As the maintainer, I want `nuc check` on a tree before v0.11.0 to stop with exit 2 and a message
   naming the floor, so that nobody reads a pass where `nuc` did not decide.
3. As a contributor porting a template release, I want each rule to have one behaviour below
   v0.12.0, so that a port reads and tests one branch, not seven.
4. As the author of `nuc gate`'s table of rules per release, I want two rows, v0.11.x and v0.12.0
   on, so that the table stays small and checkable.
5. As a contributor, I want the derived repositories of the corpus pinned at their current `main`,
   so that parity is shown on the trees projects carry today.
6. As a project on v0.12.0 or later, I want nothing to change, so that a new `nuc` keeps my gates
   green.
7. As a project on v0.11.x taking up v0.12.0, I want `nuc upgrade` and `nuc check` to work on my
   tree, so that the take-up runs on `nuc`.

## Implementation decisions

- The floor is one value in the shell and the rules: the release table of the rules starts at
  v0.11.0, the behaviour v0.10.0 introduced, and `nuc sense` and `nuc branch` refuse below it as
  `nuc check` does. `nuc check` refuses such a tree whichever rules are turned on, not only when a
  rule turned on reads the release, as today. A sensor's or a script's own later start, as `nuc
  branch ready` at v0.11.0, stays.
- The refusal keeps its key and wording form; it names v0.11.0 as the earliest release.
- `nuc hook` maps a release before v0.11.0 to v0.11.0, as it maps one before v0.5.0 to v0.5.0 today.
  Until the hook ticket, the hooks keep mapping by v0.5.0 through a constant of their own, so that
  the tracer changes no hook answer. Their branches for v0.9.0 and v0.11.0 go only once the
  proposed successor of the hook contract drops the answer 0 of `pre-commit` before v0.9.0 (see ADR
  impact).
- The three rules the numbered record retired, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, stay known and report nothing on any tree, as long as the configuration
  of a release `nuc` decides lists them (Q-6); the maintainer decided so on 2026-12-13. Their
  checks of the numbered record go, with the support of numbered ADR names in the record's reader
  where nothing else uses it.
- The corpus: the template pins of v0.5.0, v0.6.0, v0.6.1, v0.6.2, v0.7.0, v0.8.0, v0.8.1, v0.9.0,
  v0.9.1, and v0.10.0, and this repository's pin on v0.7.0, go. The template pins of v0.11.0,
  v0.11.1, and v0.12.0 and this repository's pins on v0.11.0 and v0.12.0 stay. The pins of
  hivevm/nectar, hivevm/ocelli, and mbrigl/opamp-fleet move from v0.6.1 to a current commit of
  their `main`, read when the ticket runs, in a ticket of their own before the tracer, while the
  floor of the harness still admits both. The maintainer checked their releases on 2026-12-13:
  v0.11.0, v0.11.0, and v0.11.1.
- The variants: each variant that names only trees that go is deleted; the lists of the others
  lose those trees. Each ported rule keeps a variant on a tree that stays; the Project Layout rule
  needs a new one, since both of its variants are for trees that go. The rows of the normalization
  table that map only messages of releases before v0.11.0 go, the three retired rules' among them.
- The table of the releases at which a check changed names v0.11.0 as the earliest pinned
  release; rows and reasons for earlier releases go.
- The cases of the template's fixture tables that `nuc` decides otherwise keep their status and
  ADR; their reasons say "refuses" where they said "checks as v0.x".
- The copies of the bash self-tests of v0.8.1 go, and the unit tests that cite their cases with
  them. The inline cases of the hooks pin check of v0.12.0 stay.
- `nuc upgrade` is not changed. Its bound and its take-up replays stay; every replayed take-up
  starts at v0.11.0 or later already.

## Testing decisions

- The seams stay: the contract tests and the release tests for the refusal, the unit tests of each
  rule and sensor for the behaviour, the parity harness and its self-test for the corpus, the
  runner of the fixture tables for the template's cases.
- The tracer proves the floor end to end first: a fixture of v0.10.0 refused by `nuc check`,
  `nuc sense`, and `nuc branch`, one of v0.11.0 decided, and a parity run green on the trimmed
  corpus. It records the parity time before and after in its hand-off.
- Each removal ticket shows the parity harness and the table runner green, unchanged in what they
  compare on the trees that stay.

## Out of scope

- The bound of `nuc upgrade`, and its take-ups from v0.9.0 or v0.10.0.
- Dropping the three rule IDs the numbered record retired; the configuration of v0.12.0 lists them.
- Speeding up the parity harness by other means, such as fewer variants per tree.
- The tickets of the plan of `nuc gate`, and the successors of the hook contract proposed for it.
- Template releases after v0.12.0 the corpus does not pin yet.

## ADR impact

- Bind this work: TEST-parity-corpus-from-v0-11, API-version-coupling-hook-defaults,
  TEST-template-tables-alone, TEST-hook-scenarios-on-bash-hooks, API-hook-contract-keyed-shims,
  API-sensor-cores-ask-the-shell, API-branch-commands-keep-remote-hooks,
  ARCH-rules-hooks-and-command-plans, TEST-copies-keep-old-identifiers,
  OPS-coverage-names-unrun-lines, NUC-checks-are-bash, NUC-large-work-is-planned, as the sensor of
  binding ADRs lists them for the paths the tickets touch.
- Proposed before implementation, each superseding one accepted ADR and restating the rest:
  - TEST-parity-corpus-from-v0-11 supersedes TEST-parity-harness: the corpus starts at v0.11.0.
  - API-releases-decided-from-v0-11 supersedes API-version-coupling-hook-defaults: `nuc check`,
    `nuc sense`, and `nuc branch` refuse a release before v0.11.0; `nuc hook` decides it as
    v0.11.0.
  - TEST-template-tables-alone supersedes TEST-template-table-cases: no copy of a self-test of a
    release before v0.11.0 stays.
- The proposed API-gate-runs-check-all-list names v0.11.0 in its example of a release `nuc check`
  cannot place.
- Follow the floor through their references, no successor: API-sensor-cores-ask-the-shell, whose
  sensors report "as the rules do", and API-branch-commands-keep-remote-hooks, whose commands act
  "as `nuc sense` does". The maintainer decided so on 2026-12-13. Two clauses of the sensor ADR
  read "from v0.11.0 on" under the floor: the table of releases names the releases at which each
  sensor changed, and the corpus pins a tree of each such release. The tracer and the sensor
  ticket drop the rows and pins of earlier releases under that reading.
- Acceptance: the human accepts TEST-parity-corpus-from-v0-11 with the tracer and
  TEST-template-tables-alone with the ticket that removes the copies of v0.8.1.
  API-releases-decided-from-v0-11 is accepted with the hook ticket, once the hooks fulfil its hook
  clause and no rule or sensor keeps a behaviour before v0.11.0, so that no code contradicts an
  accepted ADR. Until then the tickets implement it while it is proposed.
- Not changed: TEST-hook-scenarios-on-bash-hooks, whose decision holds on the trees of v0.11.0 and
  v0.11.1; API-upgrade-by-blob-toml-optional, whose bound stays.
- The hook contract: API-hook-contract-keyed-shims, in force, has `pre-commit` answer 0 off `main`
  on a tree before v0.9.0, and its enforcement names that test. Under
  API-releases-decided-from-v0-11 no hook decides such a release. Its proposed successor, which has
  the shims run `nuc gate`, restates the clause. The maintainer decided on 2026-12-13 that the pull
  request of that successor drops the clause and its test, after the pull request of this plan
  merges. This plan
  proposes no successor of the hook contract; the hook ticket waits for that change.
- The specification is the maintainer's: ticket 01 drafts its change.
