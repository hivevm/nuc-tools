# API-sensors-ported-to-the-list: `nuc sense <name>` ports each sensor of the template from the release at which it needs only git, the rule-load and red-commits sensors among them, prints its report byte for byte as the bash does, exits as every `nuc` command does, and a sensor's core may ask the shell only where gathering its inputs up front would read more than its bash and no value it returns first could tell the shell what to read; the rule-load sensor tells the template's scripts by the blobs of the latest release `nuc` knows at or before the tree's, and compares none on a release whose list `nuc` carries; red-commits runs that list in-process on each commit, in a worktree inside the git directory

- **Status:** 🟡 proposed
- **Date:** 2026-12-23
- **Deciders:** Markus Brigl
- **Applies to:** which sensors of the template `nuc` ports and from which release, the `nuc sense` command, its source in the shell and in the core, the names of the sensors it knows, its exit codes against the bash's, the comparison of the sensors in the parity harness, the traits and callbacks through which a sensor's core asks the shell, and the worktrees `nuc sense red-commits` adds and removes inside the git directory
- **Supersedes:** [API-sensors-ported-by-git](API-sensors-ported-by-git.md)

## Context

This ADR carries every clause of API-sensors-ported-by-git and changes three: the port of
`red-commits`, the rule-load sensor on a template release without scripts, and the tests of both.

Template release v0.15.0 ships no `scripts/` (issue #203). Two sensors meet the cut:

- The rule-load sensor holds the tree's `scripts/sensor-binding-adrs.sh` to its blob, and exits 2
  where the file is missing. On such a release, no tree has the file. The blob guarded against a
  binding ADRs sensor the project changed. Without the script, `nuc`'s own port is the binding ADRs
  sensor, and nothing is left to compare.
- `red-commits` ran `scripts/check-all.sh` of each commit in a temporary worktree. No release
  without scripts has a runner to run. API-sensors-ported-by-git left it unported, and rejected a
  port that runs the runner, against Q-7. The maintainer decided on 2026-12-23 to port it as a run
  of the list `nuc gate` plans, in-process, in a worktree inside the git directory, which Q-8
  allows. Then it runs no content of the repository, and starts no bash.

`nuc`'s rules read the working tree, not git's objects. So each commit needs a checkout. A
worktree inside the git directory gives one without a write outside the repository. `git worktree
add` runs the `post-checkout` hook of the repository, so the port must run no hook.

The rest of this section is the context of API-sensors-ported-by-git, as it stood.

`nuc sense <name>` first ported the template's eight sensors that need only git. It named four
sensors as not ported, and refused each as an unknown sensor:

- `sensor-red-commits.sh` runs `scripts/check-all.sh` of each commit it reads;
- `sensor-repo-settings.sh`, `sensor-work-measures.sh`, and `sensor-release-notes.sh` called `gh`
  and `jq`.

The rule for a later sensor was that it joins the ported or the not ported by whether it needs only
git. The *Names* and *Not ported* clauses of that first decision, though, listed the sensors by
name.

The template changed three of them:

- From v0.13.1 on, `sensor-work-measures.sh` and `sensor-release-notes.sh` read git alone. Each
  reads the hand-off of a merged branch from its hand-off commit, which `find_handoff` of
  `scripts/lib/git.sh` finds, and no longer from the pull request through `gh`. `check-all.sh`
  runs both on every run.
- v0.13.2 adds `sensor-rule-load.sh`. It counts the words of `AGENTS.md`, of each skill's
  `SKILL.md`, and of what the binding ADRs sensor prints for a path no ADR names. It runs that
  sensor of the tree by bash.
- v0.13.1 moves `sensor-action-refs.sh` to `scripts/host/github/`. Its report stays.

`sensor-repo-settings.sh` still asks `gh` and runs on a human's instruction. `sensor-red-commits.sh`
still runs the checks of every commit.

The maintainer decided on 2026-12-16 to port work-measures, release-notes, and rule-load before
`nuc` 0.4.0, and to leave repo-settings to the bash. The *Not ported* clause refused two of them by
name until then. So this ADR keeps every clause that still holds and changes which sensors `nuc`
ports, and from which release.

Before v0.13.1, the two sensors need `gh`. `nuc` must not ask the host there, for the constraint
on runtime dependencies and Q-11. The sensor of such a release is one `nuc` cannot report as.

The rule-load sensor runs a script of the tree. `nuc` executes no repository content outside
`nuc gate` (Q-7). Its port can take the binding ADRs report from `nuc`'s own port of that sensor
instead. The report then equals the bash's wherever the tree's binding ADRs sensor is the
template's of its release, or the command exits 2 where `nuc`'s port of that sensor refuses the
tree. The template's binding ADRs sensor fails on no tree that is a git repository, so the bash
then reports a figure that `nuc` cannot tell. Where the tree's binding ADRs sensor is not the
template's, `nuc` cannot tell the bash's figure either, so G-9 has it stop with exit 2. The
maintainer decided so on 2026-12-16.
[API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) runs the rule-load
sensor in-process only there, since it counts a script the template's script runs as a library.

The rule-load sensor first compared those blobs at the very release the tree carries. `nuc` 0.9.0
carries none for template release v0.14.3, which changes no script, so `nuc sense rule-load` exited
2 on every tree of it. [API-releases-nuc-knows §7](API-releases-nuc-knows.md) names the release
the gate compares at. The sensor compares at the same one. Otherwise the gate would run it
in-process where it refuses.

## Decision

We will port each sensor of the template as `nuc sense <name>` from the release at which it needs
only git.

- **Names:** `<name>` is the part of the script's name after `sensor-` and before `.sh`, such as
  `revision-due`, wherever the script lies under `scripts/`.
  - `nuc sense` knows `action-refs`, `backlog`, `binding-adrs`, `plain-rules`, `plan-frontier`,
    `red-commits`, `release-notes`, `review-binding`, `revision-due`, `rule-load`, `tests-kept`,
    and `work-measures`.
- **Not ported:** `repo-settings`, which asks the host. `nuc sense` must refuse it as an unknown
  sensor, with exit 2. The template keeps it in its bash.
- **From the release that needs only git:** a release whose sensor asks the host's CLI or the
  network is not decided for it. Such a sensor needs more than git, in the words of G-9.
  - `release-notes` and `work-measures` report from v0.13.1 on.
  - `rule-load` reports from v0.13.2 on, the release that brings it.
  - `red-commits` reports from v0.14.2 on, the earliest release `nuc` decides. It needs only git
    there, since it runs the list in-process.
  - Before such a release, `nuc sense` must exit 2 with the key `[sense/<name>:release]`.
- **The rule-load sensor:** its core must take the report of the binding ADRs sensor as a value.
  - The shell computes that report with `nuc`'s own port, as
    `nuc sense binding-adrs --sections --path <path>` reports it for the release the tree carries.
  - `nuc sense` must not run the tree's binding ADRs sensor, nor any other script.
  - Where the port refuses, `nuc sense rule-load` must exit 2 with the key
    `[sense/rule-load:binding]`, and its message must carry the port's refusal. `nuc` must never
    print the bash's line of a failed binding ADRs sensor. Inside the rule-load sensor, the
    template's binding ADRs sensor fails on no tree that is a git repository. So that line would
    differ from the bash's figure, and exit 2 fails closed.
  - `nuc sense rule-load` must exit 2 with the key `[sense/rule-load:blob]` where the tree's
    `scripts/sensor-binding-adrs.sh` is not the template's file of the compared release, by its
    blob. The same holds for each library under `scripts/lib/` that file sources.
  - The compared release and the blobs are those of
    [API-releases-nuc-knows §7](API-releases-nuc-knows.md).
  - Where `nuc` carries no blob of the file at that release, or git cannot hash a file,
    `nuc sense rule-load` exits 2 the same way.
  - On a tree whose list's release is one `nuc` carries a list for
    (API-gate-runs-runner-lists §13), `nuc sense rule-load` compares no blob. It reports with
    `nuc`'s port of the binding ADRs sensor, whether or not the tree has
    `scripts/sensor-binding-adrs.sh`.
- **The red-commits sensor:** `nuc sense red-commits` reads the merges the bash reads. It judges
  each commit of each merge's branch as the bash does, by a run of the checks of that commit.
  - It reads the newest ten first-parent merges of `origin/main`, or of `main` where the remote
    has none. For each merge, it reads the commits of `merge^1..merge^2` that are no merge.
  - For each commit, it adds a worktree inside the git directory, at the commit, detached. It
    removes the worktree before it reads the next commit, and on every exit.
  - The worktree is added under the guards of SEC-git-transport-on-users-route and
    SEC-repository-commands-neutralized-in-submodules. No hook of the repository runs.
  - In the worktree, it runs the list `nuc gate` plans for the commit's tree, in-process, as
    API-gate-runs-runner-lists decides. It runs no declared check, no script, and no bash.
  - A commit is red alone where an entry of that list fails.
  - A commit is not decided where its tree cannot be decided. It is not decided either where no
    entry fails, but an entry is a script of a runner that `nuc` does not run in-process.
  - A commit whose worktree cannot be added is not run.
  - Its report takes the bash's lines and its exit codes, byte for byte where the bash decides a
    commit the same way. A declared check of a commit is named once, as not run.
  - The parity harness compares it with the bash in scenarios of its own. Each builds a
    repository with merges whose runners have a port for every script they run.
- **Arguments:** `nuc sense` must take the arguments the bash sensor takes, `--require` and
  `--since` among them, with the same meaning. It must take `--repo <path>` in place of
  `--root <dir>`, as every `nuc` command does, and must refuse `--root`.
- **Standard output:** `nuc sense` must write the report on the standard output, byte for byte as
  the bash sensor writes it there.
- **Core:** each sensor must be a function of the library outside `src/shell/`. It takes the
  values the shell gathered, or asks the shell where the next item allows. It returns its report
  or a refusal. The shell prints the report or the refusal and exits. A sensor reads no file and
  runs no process, as a rule does.
  - **Asking the shell:** a sensor's core may ask the shell for its inputs instead of taking them
    as values, where two things hold.
    - First, gathering every input its bash may read, up front, would read more than the bash. It
      would make a git call the bash does not make, or refuse where the bash reads nothing.
    - Second, no value the core returns first can tell the shell what to read.
      `binding_adrs::reads_adrs` is such a value: it tells the shell whether to read the ADRs.
      Where each read depends on the answer to the one before, no such value exists.
  - Such a core must ask through a trait or a callback that it declares and only the shell
    implements. The same trait may carry the sensor's questions that the bash asks on every run.
  - A trait the sensors' core declares must not be implemented in the core outside its test code.
    The test code is a `tests.rs` or a `#[cfg(test)]` module, where a fake answers it.
  - The shell must answer each question through `shell::git` or the `Tree` of `shell::tree`, under
    the guards of [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md),
    [SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md),
    and `Tree::resolve`, as it gathers a value.
  - A sensor for which the two things do not hold must take its inputs as values.
  - review-binding asks through the trait `review_binding::Repo`. plain-rules asks through the
    trait `plain_rules::History`, since the two things hold for the history of a project ADR.
    revision-due asks through the trait `revision_due::History` from v0.13.0 on, since the two
    things hold for the history of the closed specs.
    The finder of the hand-off commit, `change::find_handoff`, asks through the trait
    `change::Log` for the trailers of each commit. The two things hold, since it stops at the first
    hand-off commit it meets. `change::handoff` asks for the merge base and the commits of the
    range through the trait `change::Merges`, which extends `change::Log`, and then runs the
    finder. `review_binding::Repo` extends `change::Merges`, and review-binding uses the finder
    from v0.13.1 on. work-measures and release-notes ask through the traits
    `work_measures::History` and `release_notes::History`, which extend `change::Merges`. The two
    things hold for them, since they find the hand-off commit of each merge's branch with the
    finder.
    binding-adrs takes as values the diffs of the paths `binding_adrs::checked_paths` names and
    the files of the ADRs `binding_adrs::superseded` names, which the shell reads first.
- **Release:** `nuc sense` reports as the sensor of the release the tree carries, as
  [API-releases-nuc-knows §6](API-releases-nuc-knows.md) decides.
- **Configuration:** `nuc sense` must read `nuc.toml` as `nuc check` does and refuse where
  `nuc check` refuses, so that G-5 holds for it. It must not read the `rules` key for a choice of
  its own.
- **Exit codes and keys:** [API-command-line-and-exits](API-command-line-and-exits.md) decides
  them for `nuc sense`, and this ADR repeats none of them.
- **Parity:** the parity harness must run each ported sensor and `nuc sense` on every tree and
  variant of the corpus where `nuc sense` decides the sensor.
  - A table beside the harness must name the arguments and the git state of each run.
  - The harness must compare the standard output byte for byte and the exit status, and fail on
    any difference.
  - A second table must list each bash exit that differs from `nuc`'s by this ADR, with the
    release and the cause. The harness must fail on a difference no row lists.
  - The corpus must pin a tree of each release at which a ported sensor changed.

**Out of scope:**

- the wording of a refusal on the standard error;
- a sensor the template adds later, which joins the ported or the not ported by the rule above;
- when the template switches its sensors to `nuc sense`;
- an output format other than the bash's;
- a port of a host's sensor that asks the host, such as `repo-settings`.

## Latitude

Whether a core that asks declares a trait or takes a callback is the implementer's: a callback for
one question, a trait for several.

## Alternatives considered

- **The blobs of the carried release alone** — what an earlier record decided. The
  sensor then refuses every tree of a template release newer than `nuc`, where the bash reports.
- **The four sensors left to the bash** — what this record decided on 2026-11-21, with every other
  clause of this one. Since v0.13.1 two of them read git alone, and `check-all.sh` runs them on
  every run. Leaving them to the bash keeps bash in every local gate.
- **Port work-measures and release-notes at every release, asking `gh` before v0.13.1** — one
  rule for all releases, but a second process beside git breaks the constraint on runtime
  dependencies, and the network breaks Q-11.
- **Report a release before v0.13.1 as v0.13.1** — no refusal, but the bash of that release asks
  the pull request, so the reports would differ where a hand-off lives only there.
- **The rule-load sensor runs the tree's binding ADRs sensor, as its bash does** — exact on every
  tree, but `nuc sense` would execute repository content, against Q-7, and need bash (Q-4).
- **`nuc sense rule-load` reports `nuc`'s own figure on every tree** — no blob to compare, but on a
  tree whose binding ADRs sensor the project changed it would report another figure than the
  bash, where G-9 asks for the bash's report or exit 2.
- **Where the port refuses, the run ends with the port's own key, such as
  `[sense/binding-adrs:name]`** — no new key, but a key of another sensor would end a run of
  rule-load, and a reader that branches on the sensor's keys would miss it. The rule-load key
  carries the port's key in its message instead.
- **Where the port refuses, the report says that the binding ADRs sensor failed** — the bash's
  own line, decided on 2026-12-16. Inside the rule-load sensor the template's binding ADRs sensor
  fails on no git repository, so on such a tree, such as one with an ADR whose name holds a
  space, the bash reports a figure and the line would differ from it, against G-9.
- **The rule-load sensor left to the bash** — no approximation at all, but the local gate keeps
  bash for a sensor whose every input is a file or git. `nuc gate` runs it in-process only where
  the tree's binding ADRs sensor is the template's, so the gate's report stays the runner's.
- **The sensors as rules of `nuc check`** — one command, but a report is not a finding with a rule
  ID and a line, and `nuc.toml` would have to turn on what a session runs by hand.
- **Only the two `--require` modes as rules, the reports under `nuc sense`** — the checks in the
  finding format, but one sensor then has two outputs to keep at parity, and two places decide the
  same text.
- **Also the sensors that call `gh`** — the whole set, but a second process beside git breaks the
  constraint on runtime dependencies, and the network breaks Q-11 for a command a gate runs.
- **`red-commits` with a run of `check-all.sh`** — the bash's behaviour, but `nuc` would execute
  repository content, against Q-7, as
  [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) rejects for the rules.
- **`red-commits` left unported** — what API-sensors-ported-by-git decided. But the template drops
  its bash at v0.15.0, and the sensor would be lost to every project.
- **`red-commits` reads each commit from git's objects** — no write at all. But every rule reads
  the working tree through the shell's `Tree`, and a second source of files is a larger change
  than a worktree inside the git directory, which Q-8 allows.
- **`red-commits` with a worktree in the system's temporary directory, as the bash does** — the
  bash's place, but a write outside the repository and its git directory, against Q-8.
- **`red-commits` runs the declared checks too** — the commit's full gate, but it would run
  content of each commit, a past one among them, against Q-7.
- **The rule-load sensor still compares the blob on a release without scripts** — no new clause,
  but it would exit 2 on every tree of such a release, where no script is left to differ.
- **Exit codes as the bash's** — strict parity, but `nuc sense` would answer 1 for "cannot decide"
  where every other command answers 2, and a gate could no longer tell a failed `--require` from an
  unreadable tree.
- **`--root` as the bash names it** — a call copied from the bash runs unchanged, but `nuc` would
  name the repository two ways, and `--repo` is what every command of `nuc` takes.
- **A decision of its own for the shape of the core** — a third kind of decision, a report, beside
  the outcome and the answer of ARCH-rules-hooks-plans-with-findings. That ADR leaves the sensors'
  cores open, and `nuc measure` already returns a kind of its own under it. Its structural test
  holds the sensors to no effect outside the shell as it stands.
- **Gather, then decide** — the shell drives the bash's order of questions and hands the core only
  the answers, and every core stays a function of values. But the logic of which question comes
  next, the sensor's own, moves into the shell, and the unit tests of the order of the questions are
  lost. Only the parity harness would still hold it.
- **Gather every input the bash may read, up front** — what this record decided first. The cores
  stay functions of values without logic in the shell. But `nuc` reads more than the bash. It makes
  git calls the bash does not make, and refuses where the bash reads nothing, as for a blob a
  partial clone lacks or a path under a diff driver (G-9, Q-2).
- **A value the core returns first, which tells the shell what to read, for review-binding too** —
  binding-adrs does so with `reads_adrs`, `reads_index`, and `checked_paths`, and its core takes
  values. It fits where one answer decides the reads. review-binding asks a chain, each question
  decided by the answer before: the shell would call the core once per answer, the trait in another
  form.
- **binding-adrs keeps its callback `diffed`** — no change of code, but its reads are known before
  any diff, so a value names them, and the condition of this ADR would not hold for it.
- **Let every sensor ask the shell** — one rule for all, but the form of values becomes the
  exception, and a review can no longer tell whether a trait was needed.
- **Review alone, no test** — no test to keep, but a reviewer would have to search the core for
  every sensor that asks, where the test names each by its implementation in `src/shell/`.
- **The bash sensor's report on a tree of a release without it** — the newest sensor would report on
  an old tree, which no bash of that release does, and parity has nothing to compare.
- **Parity of the counts only, not the wording** — looser to keep, but `check-all.sh` shows the
  first line, and a session reads the report as the bash wrote it.
- **Parity on the template's self-test fixtures only** — no corpus run, but the corpus is where the
  rules showed differences the fixtures missed.
- **One pilot sensor, the pattern decided per sensor** — less up front, but each later port would
  reopen the command, the exit codes, and the parity.

## Sources / Prior art

- `scripts/sensor-work-measures.sh` and `scripts/sensor-release-notes.sh` of template releases
  v0.13.0 and v0.13.1: before, the pull request's description through `gh`; after, the hand-off
  commit through `find_handoff`.
- `scripts/sensor-rule-load.sh` of v0.13.2 and its self-test.
- `scripts/host/github/sensor-repo-settings.sh` of v0.13.1, which still asks `gh`.
- The template's sensors under `scripts/` and their self-tests `scripts/test-sensor-*.sh`, at the
  release this repository carries.
- `scripts/check-all.sh`, which tells a sensor from a check by `--require`.
- The hand-off and both reviews of ticket 07 of `sensors-under-nuc-sense`, and ticket 01 of the
  design revision of 2026-11-20.
- The catalogue of `propose-adr`: *Functional core, imperative shell* and *Ports and adapters*. Gary
  Bernhardt, *Functional Core, Imperative Shell* and *Boundaries*, on the core of values, which this
  ADR keeps as the rule and leaves for a question only by an earlier answer.
- [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md),
  [API-command-line-and-exits](API-command-line-and-exits.md),
  [ARCH-rules-hooks-plans-with-findings](ARCH-rules-hooks-plans-with-findings.md), `src/measure.rs`,
  and [TEST-parity-corpus-pinned](TEST-parity-corpus-pinned.md), whose patterns this ADR
  carries over to the sensors.
- The specification: *Problem*, *Strategy*, *Constraints*, *Non-Goals*, G-5, G-9, Q-2, Q-4, Q-7, and
  Q-11.

## Consequences

- Positive: three more sensors run without bash, so the local gate of a tree of v0.13.2 needs no
  bash for any sensor `check-all.sh` runs (Q-4).
- Positive: a session reads the reports of work-measures, release-notes, and rule-load from `nuc`
  byte for byte as the bash writes them (G-9, Q-2).
- Negative: `nuc sense rule-load` exits 2 on a tree whose binding ADRs sensor, or a library of it,
  the project changed, where the bash reports. `nuc gate` runs the bash there.
- Negative: `nuc sense rule-load` exits 2 on a tree whose ADRs `nuc`'s port of the binding ADRs
  sensor refuses, such as one with an ADR whose name holds a space, where the bash reports a
  figure.
- Positive: `nuc sense rule-load` reports on a template release newer than `nuc` where that release
  changes neither the binding ADRs sensor nor a library of it.
- Negative: on a release that changes one of them, it reports only once the blob list of `nuc`
  carries the change.
- Negative: `nuc sense work-measures` and `release-notes` exit 2 on trees before v0.13.1, where
  their bash still runs.
- Negative: `nuc` copies three more reports, and every change of their wording in a template
  release is a change of `nuc`.
- Negative: the parity of the sensors needs scenarios with arguments and git state and an exit
  table, and a core that asks needs fakes in its unit tests.
- Positive: on a release without scripts, `nuc sense rule-load` reports, and `red-commits`
  survives the cut without bash (Q-4).
- Negative: `nuc sense red-commits` writes worktrees inside the git directory. A run that is
  killed may leave one, which `git worktree prune` removes.
- Negative: `red-commits` judges a commit whose runner has a script without a port as not
  decided, where the bash judged it.
- Follow-ups: a port of a host's sensor, should the constraint on runtime dependencies move.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-sensors-ported-to-the-list`. It must
check the following:

- `nuc sense` with `repo-settings` exits 2, with the key `[sense/unknown:name]`.
- `nuc sense red-commits` names a commit that fails the list alone as red alone. It names a
  commit whose worktree cannot be added as not run.
- A canary script in the runner of a commit stays unrun. A canary `post-checkout` hook stays
  unrun. No file outside the repository and its git directory is written. No worktree is left
  after the run.
- `nuc sense rule-load` reports on a tree of a release whose list `nuc` carries, without
  `scripts/sensor-binding-adrs.sh`.
- `nuc sense release-notes` and `nuc sense work-measures` on a tree of v0.13.0 exit 2, with the
  key `[sense/<name>:release]`. So does `nuc sense rule-load` on a tree of v0.13.1.
- `nuc sense rule-load` runs no script of the tree: a canary script in place of the tree's binding
  ADRs sensor stays unrun, and the command exits 2 with `[sense/rule-load:blob]`.
- `nuc sense rule-load` exits 2 with that key where a library the binding ADRs sensor sources
  differs from the template's.
- The next two cases hold on a tree of a release past the blob list. `nuc sense rule-load` reports
  where the binding ADRs sensor and its libraries are the newest known release's. It exits 2 with
  that key where one of them differs.
- The test of the blob list holds that each library a line names has a line of its own.
- `nuc sense rule-load` exits 2 with the key `[sense/rule-load:binding]` where the port of the
  binding ADRs sensor refuses the tree, the port's key in its message. The tree's binding ADRs
  sensor and its libraries are the template's copies, whose blobs `nuc` carries.
- With a `nuc.toml` above the running version, `nuc sense` exits 2 as too old before it judges the
  name.
- `nuc sense` with `--root` exits 2.
- A sensor that cannot read its input exits 2, and a failed `--require` exits 1.

`tests/releases.rs` holds each row `sense/<name>` to the template's trees, as it holds the rows of
the rules, under [API-releases-nuc-knows](API-releases-nuc-knows.md). `tests/functional_core.rs`
must cite this ADR and hold the
sensors' modules to no effect outside the shell. It must also check that each trait declared in
`src/sense.rs` or under `src/sense/` is implemented only in `src/shell/` or in the core's test
code.

**Not mechanically decidable:** five parts.

- Whether the two things hold for a sensor whose core asks.
- Whether the shell's answers keep the guards.
- Whether a sensor that does not ask takes all its inputs as values.
- A callback, and a trait another module of the core declares outside `src/sense/`, which the
  test does not search.
- A trait the test tells only by its name. One implemented under a renamed import escapes it.
  One of the same name declared elsewhere is held as the core's.

The reviewer of the change decides each against the bash sensor, and the maintainer who merges it
confirms.

The self-test of the parity harness, `scripts/test-check-parity.sh`, must cite it the same way. It
must check that each of the following fails:

- a pair of sensor outputs that differ in one byte;
- a pair that differs in an exit status no row of the exit table lists.
