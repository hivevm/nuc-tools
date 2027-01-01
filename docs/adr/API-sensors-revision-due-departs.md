# API-sensors-revision-due-departs: `nuc sense <name>` ports each template sensor that needs only git, red-commits aside, and repo-settings through `gh`, prints its report as the bash did but for the commits review-binding passes and the changes revision-due leaves out of a merge that deletes a ticket file, lets a sensor's core ask the shell only where values gathered up front would read more, and runs sensors of `nuc`'s own, the citations sensor first, a further sensor or option of `nuc`'s own joining by an ADR of its own

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** which sensors of the template `nuc` ports, the `nuc sense` command, its source in the shell and in the core, the names of the sensors it knows, its exit codes against the bash's, the traits and callbacks through which a sensor's core asks the shell, the sensors of `nuc`'s own, the options of `nuc`'s own on a ported sensor, the citations sensor and its report, and the repository settings sensor, what it asks `gh`, and its report, the report of the review-binding sensor where it passes a removal of a `NUC-` ADR or a take-up, and the report of the revision-due sensor where it leaves out the changes of a merge that deletes a ticket file
- **Supersedes:** [API-sensors-join-by-own-adrs](API-sensors-join-by-own-adrs.md)

## Context

The template's sensors were bash scripts under `scripts/`. They report what a session should see,
such as whether a design revision is due, and fail no gate unless `--require` asks them to. Each
reads files and git. A few asked the host's CLI, and one ran the checks of every commit.

`nuc sense <name>` ports them, so that a local gate needs no bash for a sensor (Q-4). A session
reads the reports as the bash wrote them, and a gate that asks with `--require` decides as the bash
decided (G-9, Q-2). The ported set was closed to the sensors that need only git, and one stays out.
`red-commits` ran the checks of each commit it read. The drop list of issue #203 found one catch and
one defect for it in three derived projects. The maintainer decided on 2026-12-24 to leave it
unported. CI on `main` shows a red merge.

`repo-settings` asks the host through `gh`, and stayed out up to `nuc` 0.16.6. From the floor on,
the template ships it as `.github/scripts/sensor-repo-settings.sh`, the GitHub adapter's, with the
same blob at v0.16.0, v0.17.0, and v0.18.0. Its self-test runs it on answers a stand-in for `gh`
prints. The template's NUC-template-bash-moves-into-nuc asks for a command of `nuc` in place of each
script it still ships, which keeps what the skill or the document that runs it reads
(nuc-tools#288). `CONTRIBUTING.md` and the skill `normalize` run the sensor on a maintainer's
instruction, and no gate runs it (NUC-checks-run-by-nuc §5). So Q-11 does not hold it. The
maintainer decided on 2026-12-30 to port it, with `gh` as its process beside git (G-12). Each call
of the script asks `gh` with an expression for `--jq`, and reads the lines `gh` prints. The template
proposed in its comment on nuc-tools#288 that `nuc` hands `gh` the same expressions and reads no
JSON itself.

API-sensors-ported-settings-through-gh named the ways the sensor differs from the script and said
there were no others. Its review on 2026-12-30 found two it did not name. The script sorts the
required checks by `sort -u`, under the caller's locale, and `nuc` sorts them by their bytes. The
script reads `CONTRIBUTING.md` through a link that leads outside the repository, and `nuc` does not
(Q-12). The maintainer decided on 2026-12-30 to name both, and to keep the code as it was.

`nuc` decides template releases from v0.16.0 on (API-floor-at-v0-16-0). Those releases ship no
bash and no template script `nuc` ports. So every tree `nuc` decides has each ported sensor, and
the rule-load sensor has no script of the tree left to compare. The record of each bash sensor is
the copy of its table from the last runner of v0.15.0 (TEST-copied-tables-record-the-bash).

The rule-load sensor counts the words of `AGENTS.md`, of each skill's `SKILL.md`, and of what the
binding ADRs sensor prints for a path no ADR names. Its bash ran the binding ADRs sensor of the
tree. `nuc` executes no repository content outside `nuc gate` (Q-7), so it takes that report from
its own port.

A sensor's core is a function of the library, as a rule's is
(ARCH-rules-hooks-plans-with-findings). Some sensors ask git a chain of questions, each decided by
the answer before. Gathering every input up front would read more than the bash read. Those cores
ask the shell through a trait only the shell implements.

Issue #236, point 2, asked for a sensor the template never had: for each accepted ADR, the files
that cite it. A reviewer then sees which decision rests on a single file. traceability/coverage
reads the same markers, but names only an ADR no file cites, and fails the run on it. With no bash
left to port such a sensor from, the maintainer decided on 2026-12-28 to keep the ported set closed.
A second class opens beside it: the sensors of `nuc`'s own. `citations` is the first of them.

API-sensors-ported-settings-read-inside decided all of the above on 2026-12-30. Its item
*Standard output* kept each report byte for byte as the bash wrote it. On 2026-12-31,
API-review-binding-passes-adr-removal set that item aside for `review-binding`, in its Context. The
sensor no longer listed the template's removal of a `NUC-` ADR as a mixed commit.

A take-up of v0.19.0 in a derived project then filed hivevm/nuc#215. The sensor listed the take-up
as a commit that mixes ADR text with other paths. The maintainer decided on 2027-01-01, in
decision 2 of `docs/plan/take-up-findings-v0-19-0/spec.md`, that the sensor passes a take-up.
API-review-binding-passes-take-ups decides that pass. So the report of `review-binding` departs
from the bash's once more.

DEV-own-clauses-change-by-supersession holds the maintainer's ruling of 2026-12-31. No later ADR
sets aside an item of another ADR of this repository. API-release-notes-sum-the-budget and
API-review-binding-passes-adr-removal did so, and they stand until the next normalization. So
API-review-binding-passes-take-ups sets nothing aside. API-sensors-ported-pass-take-ups superseded
API-sensors-ported-settings-read-inside instead. Its item *Standard output* names the case of
`review-binding` itself. API-release-notes-sum-the-budget still sets the item aside for
`release-notes`, until the next normalization.

Issue #332 surveyed the bash of the eleven repositories with a `nuc.toml` on 2027-01-01. It found
seven governance checks that two or more projects wrote, or that close a blind spot of `nuc`. Four
of them touch the sensors:

- a sensor of `nuc`'s own that holds the text of an accepted ADR;
- options of `nuc`'s own on `action-refs`: a form per workflow, an allowlist of owners, a first
  party by major tag, the version comment of a SHA, and the Dependabot entry;
- a `--require` of `nuc`'s own on `review-binding`;
- two points of the Dependabot settings in the report of `repo-settings`, which #325 asked for.

API-sensors-ported-pass-take-ups let a further sensor of `nuc`'s own join only by a successor of
its own. It named no option of `nuc`'s own on a ported sensor but the two of
API-binding-adrs-prints-compact. Its item *Standard output* kept every other report byte for byte.
And its *Out of scope* named the Dependabot settings. So each of the four would need one more
successor of that long record, or all four one successor together.

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`, that the four ship in
`nuc` 0.16.15. The decisions of the plan give each check an ADR of its own. This ADR lets each of
them join by naming this ADR, or an ADR it supersedes, in its *Decision*. A later sensor or option
of `nuc`'s own then needs no further successor of this record.

API-sensors-join-by-own-adrs restated API-sensors-ported-pass-take-ups whole. It changed three
parts alone:

- a sensor of `nuc`'s own, and an option of `nuc`'s own on a ported sensor, join by an ADR of
  their own that names the sensors' record in its *Decision*;
- the report of `repo-settings` carries the points such an ADR adds, after the script's;
- its *Out of scope* no longer names the Dependabot settings.

Ticket 06 of the design revision of 2027-01-01 found that `nuc sense revision-due` counts the
changes of a `feat/` branch that gathered the tickets of a closed spec. The maintainer chose on
2027-01-01 that the sensor leaves them out. API-revision-due-reads-ticket-merges decides which
changes. That change of the count is no option of `nuc`'s own. It changes the report the bash
wrote, which the item *Standard output* of API-sensors-join-by-own-adrs keeps byte for byte.

This ADR restates API-sensors-join-by-own-adrs whole, as DEV-own-clauses-change-by-supersession §1
asks. It changes two parts alone, with the *Consequences* and the *Enforcement* they touch:

- the item *Standard output* names the count of `revision-due` that
  API-revision-due-reads-ticket-merges decides;
- a sensor or an option of `nuc`'s own joins by an ADR that names this ADR, or an ADR it
  supersedes. So the ADRs that joined by API-sensors-join-by-own-adrs stay joined.

Every item keeps its name and its place.

## Decision

We will port each template sensor as `nuc sense <name>` from the release where it needs only git,
beside sensors of `nuc`'s own.

- **Names:** `<name>` is the part of the script's name after `sensor-` and before `.sh`, such as
  `revision-due`, wherever the script lay under `scripts/`.
  - `nuc sense` ports `action-refs`, `backlog`, `binding-adrs`, `plain-rules`, `plan-frontier`,
    `release-notes`, `repo-settings`, `review-binding`, `revision-due`, `rule-load`, `tests-kept`,
    and `work-measures`.
- **Not ported:** `red-commits`, which runs the checks of each commit it reads. `nuc sense` must
  refuse it as an unknown sensor, with exit 2.
- **From the release that needs only git:** a release whose sensor asks the host's CLI or the
  network is not decided for it. Such a sensor needs more than git, in the words of G-9.
  `repo-settings` is the one exception, as the next item decides.
  - Where the tree's release has no such sensor, `nuc sense` must exit 2 with the key
    `[sense/<name>:release]`, as API-floor-at-v0-16-0 §6 decides.
  - `release-notes` and `work-measures` report from v0.13.1 on, and `rule-load` from v0.13.2 on.
    These releases lie below the floor v0.16.0, which `nuc` refuses. So this item decides no tree
    `nuc` decides.
- **The repository settings sensor:** `nuc sense repo-settings` reports as the script of v0.18.0
  reported. It reports on every tree `nuc` decides, since each release from the floor on ships the
  same script.
  - It asks `gh` what the script asked: `gh repo view --json nameWithOwner --jq .nameWithOwner`,
    then `gh api --paginate repos/<repo>/rules/branches/main`, `gh api repos/<repo>`, and
    `gh api repos/<repo>/private-vulnerability-reporting`. It hands `gh` each with the script's
    expression for `--jq`, byte for byte.
  - It asks `gh` the further calls of each point that an ADR that joins this one adds, after the
    script's calls.
  - It reads only the lines `gh` prints on its standard output, and no JSON of its own. A call that
    fails counts as a setting it cannot read, as the script counted it.
  - It reads the required checks between the markers `required-checks begin` and `end` of
    `CONTRIBUTING.md`, by the script's pattern. A tree without `CONTRIBUTING.md` names none, and so
    does one whose `CONTRIBUTING.md` the script's `sed` cannot read, such as a directory.
  - It sorts the names it reads by their bytes and drops each repeat, as `sort -u` does under the C
    locale, whatever locale the caller set.
  - Where `CONTRIBUTING.md` resolves outside the repository, it reads none of it and exits 2 with
    the key `[sense/repo-settings:file]`, since no command of `nuc` reads outside (Q-12).
  - It spawns `gh` as SEC-checks-and-gh-spawned-directly §12 decides.
  - Its core takes the answers of `gh` and the text of `CONTRIBUTING.md` as values. The script asks
    every call once `gh` has resolved the repository, so no answer decides what to ask next.
  - Its report, its points, and their order are the script's, on the standard output. It exits 0
    where it reported, whatever the points.
  - The points that an ADR that joins this one adds follow the script's points, in the order of
    that ADR. The headline counts them with the script's points.
  - Where the `PATH` holds no `gh`, it exits 2 with the key `[sense/repo-settings:gh]`. Where `gh`
    resolves no repository, it exits 2 with the key `[sense/repo-settings:repo]`.
  - On a tree without `.github/`, it spawns no `gh`, writes no report, and exits 0. It writes one
    note on the standard error that the tree has no GitHub adapter, as
    API-tree-without-adapter-reports-nothing §4 writes it for the rules.
  - It takes no `--require`, since the script takes none, and refuses it as a usage error.
  - It differs from the script in these ways alone. It takes `--repo` in place of `--root`, as the
    item *Arguments* decides. It reads no variable `GH`. It runs every call of `gh` from the root of
    the repository, without git's repository variables. Its refusals carry the keys of `nuc`. It
    reports nothing on a tree without `.github/`. It sorts by bytes, not by the caller's locale. It
    refuses a `CONTRIBUTING.md` that resolves outside the repository. And it reports the points
    that an ADR that joins this one adds.
- **The rule-load sensor:** its core must take the report of the binding ADRs sensor as a value.
  - The shell computes that report with `nuc`'s own port, as
    `nuc sense binding-adrs --sections --path <path>` reports it for the release the tree carries.
  - `nuc sense` must not run the tree's binding ADRs sensor, nor any other script.
  - Where the port refuses, `nuc sense rule-load` must exit 2 with the key
    `[sense/rule-load:binding]`, and its message must carry the port's refusal.
  - `nuc` must never print the bash's line of a failed binding ADRs sensor. Inside the rule-load
    sensor, the template's binding ADRs sensor failed on no tree that is a git repository. So that
    line would differ from the bash's figure, and exit 2 fails closed.
  - `nuc sense rule-load` compares no blob. It reports with `nuc`'s port of the binding ADRs sensor
    whether or not the tree has `scripts/sensor-binding-adrs.sh`. Every release it decides has a
    list `nuc` carries (API-gate-runs-lists-per-release §1).
  - The comparison of the tree's `scripts/sensor-binding-adrs.sh` and its libraries with the
    template's blobs, with the key `[sense/rule-load:blob]`, decided only releases with scripts.
    Those lie below the floor, and `nuc` carries no such blob (API-floor-at-v0-16-0 §7).
- **Arguments:** `nuc sense` must take the arguments the bash sensor takes, `--require` and
  `--since` among them, with the same meaning. It must take `--repo <path>` in place of
  `--root <dir>`, as every `nuc` command does, and must refuse `--root`.
  - An option of `nuc`'s own on a ported sensor joins only by an ADR of its own. That ADR names
    this ADR, or an ADR it supersedes, in its *Decision*. It names the option, its syntax, and what
    it changes.
  - Without such an option, the sensor reports and exits as without the ADR.
- **Standard output:** `nuc sense` must write the report on the standard output, byte for byte as
  the bash sensor wrote it there.
  - The options `--compact` and `--adr` of `nuc sense binding-adrs` are `nuc`'s own. They print
    what API-binding-adrs-prints-compact decides, and no bash holds them.
  - An option of `nuc`'s own that an ADR that joins this one decides prints what that ADR decides.
  - The report of `nuc sense review-binding` leaves out of its list of mixed commits each commit
    that clauses 1 to 3 or clause 6 of API-review-binding-passes-take-ups pass.
  - For such a commit, the report changes only as that ADR's clause 4 says. Its entry goes, and
    the headline of mixed commits counts one fewer. Where no mixed commit remains, that headline
    goes, and the first headline counts one finding fewer.
  - Every other line of that report keeps the bash's bytes.
  - The count of `nuc sense revision-due` leaves out the changes that
    API-revision-due-reads-ticket-merges adds to a closed spec.
  - With such a change, the report reads as the bash's would read, had the bash left out each
    such change.
  - On a history without such a change, that report keeps the bash's bytes.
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
    revision-due asks through the trait `revision_due::History`, since the two things hold for the
    history of the closed specs.
    The finder of the hand-off commit, `change::find_handoff`, asks through the trait
    `change::Log` for the trailers of each commit. The two things hold, since it stops at the first
    hand-off commit it meets. `change::handoff` asks for the merge base and the commits of the
    range through the trait `change::Merges`, which extends `change::Log`, and then runs the
    finder. `review_binding::Repo` extends `change::Merges`, and review-binding uses the finder.
    work-measures and release-notes ask through the traits `work_measures::History` and
    `release_notes::History`, which extend `change::Merges`. The two things hold for them, since
    they find the hand-off commit of each merge's branch with the finder.
    binding-adrs takes as values the diffs of the paths `binding_adrs::checked_paths` names and
    the files of the ADRs `binding_adrs::superseded` names, which the shell reads first.
- **Release:** `nuc sense` reports as the sensor of the release the tree carries, as
  [API-floor-at-v0-16-0 §6](API-floor-at-v0-16-0.md) decides.
- **Configuration:** `nuc sense` must read `nuc.toml` as `nuc check` does and refuse where
  `nuc check` refuses, so that G-5 holds for it. It must not read the `rules` key for a choice of
  its own.
- **Exit codes and keys:** [API-command-line-explains-clauses](API-command-line-explains-clauses.md)
  decides them for `nuc sense`, and this ADR repeats none of them.
- **Parity:** the record of each ported sensor's bash is the copy of its table, where it keeps
  one, held as TEST-copied-tables-record-the-bash decides.
  - The parity harness that ran each bash sensor beside `nuc sense` on a corpus is retired there.
    Its tables of runs and of differing exits, and its corpus, go with it. This item binds nothing
    beyond that ADR.
- **Sensors of `nuc`'s own:** `nuc sense` runs `citations`, which no template release ships.
  - A sensor of `nuc`'s own runs no bash and no script. It has no row `sense/<name>` of a
    template's sensor, and no byte-for-byte parity holds it. Its name is no name of a sensor the
    template ships.
  - It reports on every tree `nuc` decides, from the floor on. It has no key
    `[sense/<name>:release]`.
  - The clauses *Arguments*, *Standard output*, *Core*, *Configuration*, and *Exit codes and keys*
    hold for it as for a ported sensor, but for what the bash does. Its report has no bash to equal.
  - A further sensor of `nuc`'s own joins only by an ADR of its own. That ADR names this ADR, or an
    ADR it supersedes, in its *Decision*. It names the sensor, its arguments, its report, and its
    `--require`, where it takes one.
- **The citations sensor:** `nuc sense citations` writes one line for each accepted ADR of the
  tree.
  - The line names the ADR and each file whose `Verifies:` markers cite it. It reads the markers
    alone, as traceability/coverage reads them, and no other mention of the ADR.
  - An ADR cited by exactly one file is marked `(1 file)`.
  - An ADR whose Enforcement carries the exemption `**Not mechanically decidable:**` is shown as
    not mechanically decidable.
  - A `NUC-` ADR that traceability/coverage counts as cited by the tests of `nuc` is shown as
    cited by nuc. That holds on a derived tree, where no file of the tree cites it.
  - It fails nothing. It takes no `--require`, and exits 0 where it printed its report.
  - Its report stands on the standard output and nothing else there, as clause 5 of
    API-command-line-explains-clauses decides.
  - Its core takes the markers and the ADRs as values, as traceability/coverage does.

**Out of scope:**

- the wording of a refusal on the standard error;
- a sensor the template adds later, which joins the ported or the not ported by the rule above;
- when the template switches its sensors to `nuc sense`;
- an output format other than the bash's, beyond the two options of API-binding-adrs-prints-compact;
- a port of a further sensor that asks the host;
- the wording of the citations sensor's lines, beyond the mark `(1 file)` and what each line names.

## Latitude

Whether a core that asks declares a trait or takes a callback is the implementer's: a callback for
one question, a trait for several.

## Alternatives considered

- **Each sensor and option of `nuc`'s own joins by a successor of this record, as its predecessor
  decided** — one record reads every sensor. But each of the four checks of #332 would restate
  this long record. The four would land as a chain, each successor restating the one before.
- **One successor that decides all four checks inside it** — one record still. But the plan gives
  each check an ADR of its own, which the human accepts or rejects alone.
- **An option of `nuc`'s own decided by its ADR alone, without a word here** — no change of this
  record. But the item *Standard output* keeps every other report byte for byte, and this record
  would then contradict each new option.
- **The item *Standard output* set aside by API-review-binding-passes-take-ups, as its
  predecessor did** — no restatement of this long record. But the maintainer ruled on 2026-12-31
  that no later ADR sets aside an item of another.
- **The count of `revision-due` decided by API-revision-due-reads-ticket-merges alone** — no
  restatement of this long record. But the item *Standard output* would keep the bash's bytes for
  a report that no longer has them, and the maintainer ruled on 2026-12-31 that no later ADR sets
  aside an item of another.
- **The cases of `release-notes` and `tests-kept` folded into the item too** — one item for every
  departure. But API-release-notes-sum-the-budget and API-tests-kept-skips-the-plan keep deciding
  those reports until the next normalization, which folds them.
- **`repo-settings` left unported** — what this record decided up to `nuc` 0.16.6. No second
  process. But every project keeps bash and `.agents/lib/` for one sensor, and the template can
  remove neither (NUC-template-bash-moves-into-nuc).
- **`repo-settings` reads the JSON itself, `gh` asked without `--jq`** — `nuc` would parse with a
  crate of its own. But it would need a JSON reader for one sensor, and could read the answers
  otherwise than `gh`'s `jq` reads them. The template proposed the script's expressions.
- **`repo-settings` writes a report of its own form** — no parity to keep. But a skill and
  `CONTRIBUTING.md` read the script's report, which NUC-template-bash-moves-into-nuc §2 keeps.
- **`repo-settings` exits 1 where a point differs** — a gate could use it. But the script exits 0,
  and no gate runs the sensor.
- **`repo-settings` asks `gh` on a tree without `.github/`** — the script's behaviour, had it been
  there. But such a tree carries no GitHub adapter and no settings of GitHub to hold, as the rules
  of the adapter report nothing there.
- **`repo-settings` sorts under the caller's locale, as `sort -u` does** — the order of the script
  under every locale. But `nuc` would need the collation of each locale, which the standard library
  of Rust does not carry, and the order would change with the caller's settings.
- **`repo-settings` reads `CONTRIBUTING.md` through a link outside the repository** — the script's
  behaviour. But Q-12 lets no command of `nuc` read outside the repository, and a guide that leads
  there is no setting of this repository.
- **The two differences left unnamed** — no new record. But the list of differences said there were
  no others, so the code met the record only where it did not run into them.
- **`repo-settings` under `--root`, as the script names it** — a call copied from the script runs.
  But the item *Arguments* keeps `--repo` for every sensor, and a skill that runs the script is
  rewritten by the template's release anyway.
- **The citations as a rule of `nuc check`** — one command for what reads the markers. But a list
  of the files of each ADR is a report, not a finding with a line, and it fails nothing.
- **The citations in the summary of traceability/coverage** — no new sensor. But the summary of a
  rule names pending work, and a list of every accepted ADR would crowd it on each run.
- **Every mention of an ADR, not the markers alone** — more files found. But a mention is no test,
  and the sensor would say an ADR rests on files that decide nothing of it.
- **A port of a template sensor first** — the class stays closed. But from the floor on the
  template ships no bash, so the sensor would wait for a script no release will carry.
- **A parity row with an expected report of `nuc`'s own** — one table for every sensor. But a row
  compared `nuc` with a bash, and here there is none to run.
- **The sensors of `nuc`'s own open to any later name, without a successor** — no ADR per sensor.
  But the set of sensors would no longer be read from one record, as the ported ones are.
- **A parity harness that runs each bash sensor beside `nuc sense` on a pinned corpus** — what
  two earlier ADRs decided. From the floor on no release ships a bash sensor to run.
  TEST-copied-tables-record-the-bash retired the harness and keeps the tables as the record.
- **The rule-load sensor compares the tree's binding ADRs sensor with the template's blob** — what
  an earlier ADR decided, first at the carried release alone, then at the latest
  release `nuc` knew at or before the tree's. It guarded against a binding ADRs sensor the project
  changed. No release `nuc` decides ships that script, so nothing is left to compare.
- **The blobs of the carried release alone** — what an earlier record decided. The sensor then
  refused every tree of a template release newer than `nuc`, where the bash reported.
- **The four sensors left to the bash** — what the first record of the sensors decided on
  2026-11-21. Since v0.13.1 two of them read git alone, and leaving them to the bash kept bash in
  every local gate.
- **Port work-measures and release-notes at every release, asking `gh` before v0.13.1** — one
  rule for all releases, but a second process beside git breaks the constraint on runtime
  dependencies, and the network breaks Q-11.
- **Report a release before v0.13.1 as v0.13.1** — no refusal, but the bash of that release asked
  the pull request, so the reports would differ where a hand-off lived only there.
- **The rule-load sensor runs the tree's binding ADRs sensor, as its bash did** — exact on every
  tree, but `nuc sense` would execute repository content, against Q-7, and need bash (Q-4).
- **Where the port refuses, the run ends with the port's own key, such as
  `[sense/binding-adrs:name]`** — no new key, but a key of another sensor would end a run of
  rule-load, and a reader that branches on the sensor's keys would miss it. The rule-load key
  carries the port's key in its message instead.
- **Where the port refuses, the report says that the binding ADRs sensor failed** — the bash's
  own line, decided on 2026-12-16. Inside the rule-load sensor the template's binding ADRs sensor
  failed on no git repository. On such a tree, such as one with an ADR whose name holds a space,
  the bash reported a figure, and the line would differ from it, against G-9.
- **The rule-load sensor left to the bash** — no approximation at all, but the local gate keeps
  bash for a sensor whose every input is a file or git.
- **The sensors as rules of `nuc check`** — one command, but a report is not a finding with a rule
  ID and a line, and `nuc.toml` would have to turn on what a session runs by hand.
- **Only the two `--require` modes as rules, the reports under `nuc sense`** — the checks in the
  finding format, but one sensor then has two outputs to keep equal to the bash, and two places
  decide the same text.
- **Also the sensors that call `gh` before v0.13.1** — the whole set. But a second process beside
  git breaks the constraint on runtime dependencies, and the network breaks Q-11 for a command a
  gate runs. `repo-settings` alone runs on instruction, and no gate runs it.
- **`red-commits` with a run of the checks of each commit** — the bash's behaviour, but `nuc` would
  execute repository content, against Q-7, as ARCH-rules-ported-gh-for-settings rejects for the
  rules.
- **`red-commits` as a run of the list `nuc gate` plans, in a worktree inside the git directory**
  — what the maintainer decided on 2026-12-23. It runs no content of the repository, and Q-8
  allows the write. But the drop list of issue #203 found one catch in three projects, against a
  port, its worktrees, and scenarios of its own.
- **The rule-load sensor for the template alone, by a test of whether a tree is the template** —
  what the drop list proposed. But `nuc` has no such test, and the sensor fails no gate anywhere.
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
  next, the sensor's own, moves into the shell, and the unit tests of the order of the questions
  are lost.
- **Gather every input the bash may read, up front** — what the first record of the sensors
  decided. The cores stay functions of values without logic in the shell. But `nuc` reads more
  than the bash. It makes git calls the bash does not make, and refuses where the bash reads
  nothing, as for a blob a partial clone lacks or a path under a diff driver (G-9, Q-2).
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
- **The bash sensor's report on a tree of a release without it** — the newest sensor would report
  on an old tree, which no bash of that release did.
- **Parity of the counts only, not the wording** — looser to keep, but a session reads the report
  as the bash wrote it.
- **Parity on the template's self-test fixtures only** — no corpus run, but the corpus was where
  the rules showed differences the fixtures missed.
- **One pilot sensor, the pattern decided per sensor** — less up front, but each later port would
  reopen the command, the exit codes, and the parity.

## Sources / Prior art

- The template's sensors under `scripts/` and their self-tests `scripts/test-sensor-*.sh`, up to
  the last runner of v0.15.0. `sensor-work-measures.sh` and `sensor-release-notes.sh` read the
  pull request through `gh` before v0.13.1 and the hand-off commit after.
  `sensor-rule-load.sh` came with v0.13.2. `scripts/host/github/sensor-repo-settings.sh` still
  asked `gh`.
- The hand-off and both reviews of ticket 07 of `sensors-under-nuc-sense`, and ticket 01 of the
  design revision of 2026-11-20.
- The drop list of issue #203 of 2026-12-24.
- The catalogue of `propose-adr`: *Functional core, imperative shell* and *Ports and adapters*.
  Gary Bernhardt, *Functional Core, Imperative Shell* and *Boundaries*, on the core of values,
  which this ADR keeps as the rule and leaves for a question only by an earlier answer.
- Issue #236, point 2, and the maintainer's answers of 2026-12-28.
- hivevm/nuc#215, and decision 2 of `docs/plan/take-up-findings-v0-19-0/spec.md`.
- Ticket 06 of the design revision of 2027-01-01, #324, and the maintainer's answer of 2027-01-01.
- The maintainer's ruling of 2026-12-31 in DEV-own-clauses-change-by-supersession, that no later
  ADR sets aside an item of another.
- Issue #288 with the template's comment of 2026-12-30, and the maintainer's answers of that day.
- Issue #332, its survey of 2027-01-01, issue #325, and the plan `docs/plan/nuc-0-16-15/spec.md`
  with the maintainer's decisions of 2027-01-01.
- The template's `.github/scripts/sensor-repo-settings.sh` and
  `.github/scripts/test-sensor-repo-settings.sh` at v0.18.0, the same blobs at v0.16.0 and v0.17.0.
- `src/traceability.rs` and `src/rules/traceability_coverage.rs`, how the markers are read and
  which `NUC-` ADRs count as cited by the tests of `nuc`.
- [ARCH-rules-ported-gh-for-settings](ARCH-rules-ported-gh-for-settings.md),
  [API-command-line-explains-clauses](API-command-line-explains-clauses.md),
  [ARCH-rules-hooks-plans-with-findings](ARCH-rules-hooks-plans-with-findings.md), `src/measure.rs`,
  and [TEST-copied-tables-record-the-bash](TEST-copied-tables-record-the-bash.md), whose patterns
  this ADR carries over to the sensors.
- The specification: *Problem*, *Strategy*, *Constraints*, *Non-Goals*, G-5, G-9, G-12, Q-2, Q-4,
  Q-7, and Q-11.

## Consequences

- Positive: no sensor a local gate runs needs bash (Q-4).
- Positive: a session reads the reports of the ported sensors from `nuc` byte for byte as the bash
  wrote them (G-9, Q-2).
- Positive: `nuc sense rule-load` reports on every tree `nuc` decides, with no script of the tree
  run and no blob compared.
- Negative: `nuc sense rule-load` exits 2 on a tree whose ADRs `nuc`'s port of the binding ADRs
  sensor refuses, such as one with an ADR whose name holds a space, where the bash reported a
  figure.
- Negative: `nuc` keeps copies of the bash's reports, and their wording is `nuc`'s to keep.
- Negative: a core that asks needs fakes in its unit tests.
- Negative: no project has a sensor of the commits that were red alone. CI on `main` shows a red
  merge, but not which commit of its branch was red.
- Positive: a project runs the repository settings sensor without bash, and the template can drop
  the script and its library (G-12).
- Negative: `nuc sense repo-settings` needs `gh` and the network. It is the one sensor that cannot
  report offline.
- Negative: the sensor's tests stand in for `gh`, and only the comparison with the script on a real
  repository holds its calls against GitHub.
- Positive: a reviewer sees which accepted ADR rests on a single file, and which `NUC-` ADR rests
  on the tests of `nuc` alone.
- Negative: no parity holds the citations sensor. Its contract tests alone decide its report.
- Positive: a further sensor or option of `nuc`'s own needs an ADR of its own, and no successor of
  this record.
- Negative: a reader of this ADR does not see the sensors and options of `nuc`'s own that later
  ADRs add. Each of them names this ADR, or an ADR it supersedes, in its *Decision*, where a
  search of the record finds it.
- Positive: the item *Standard output* names the departure of `review-binding` itself. A reader
  of this ADR sees it without the ADR that decides the pass.
- Positive: the item *Standard output* names the departure of the count of `revision-due`. A
  reader of this ADR sees it without API-revision-due-reads-ticket-merges.
- Negative: the item still reads as if `release-notes` and `tests-kept` printed the bash's report.
  API-release-notes-sum-the-budget and API-tests-kept-skips-the-plan decide those reports until the
  next normalization.
- Follow-ups: a port of `red-commits`, should a project miss it.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-sensors-revision-due-departs`. It must
check the following:

- `nuc sense citations` on a tree with an ADR that one self-test cites names that file on the
  ADR's line, marked `(1 file)`.
- It names no file that mentions the ADR without a `Verifies:` marker.
- An ADR with the exemption `**Not mechanically decidable:**` is shown as such.
- On a derived tree, a `NUC-` ADR that traceability/coverage counts as cited by the tests of `nuc`
  is shown as cited by nuc.
- It exits 0 with an ADR no file cites, and writes nothing but the report on the standard output.
- `nuc sense citations --require` exits 2 as a usage error.
- `nuc sense` with `red-commits` exits 2, with the key `[sense/unknown:name]`.
- `nuc sense repo-settings` reports, on a stand-in `gh` first on the `PATH`, each case of the
  script's self-test of v0.18.0, byte for byte. Its stand-in checks the arguments and the `--jq`
  expressions of each call. It answers each call of a point that an ADR that joins this one adds
  as a setting that matches.
- `nuc sense repo-settings` exits 2 with `[sense/repo-settings:gh]` where the `PATH` holds no `gh`,
  and with `[sense/repo-settings:repo]` where `gh` resolves no repository.
- On a tree without `.github/`, it spawns no `gh`, prints nothing on the standard output, and exits
  0.
- A `CONTRIBUTING.md` that is a directory reports as a missing one does, exit 0. One that is a link
  outside the repository exits 2 with `[sense/repo-settings:file]`.
- `nuc sense rule-load` reports on a tree of a release whose list `nuc` carries, with a changed
  `scripts/sensor-binding-adrs.sh` and without one, and runs neither.
- `nuc sense rule-load` exits 2 with the key `[sense/rule-load:binding]` where the port of the
  binding ADRs sensor refuses the tree, the port's key in its message.
- With a `nuc.toml` above the running version, `nuc sense` exits 2 as too old before it judges the
  name.
- `nuc sense` with `--root` exits 2.
- A sensor that cannot read its input exits 2, and a failed `--require` exits 1.

The unit tests of `review-binding` in `src/sense/review_binding/tests.rs` and its test in
`tests/git_cli.rs` must carry the marker
`Verifies: API-review-binding-passes-take-ups, API-sensors-revision-due-departs`. They hold the
item *Standard output* for that sensor. They check the cases of that ADR's *Enforcement* that
count `<n>` and `<k>`. They check that each case of the existing test of a correction keeps its
bytes, but the case that clause 6 of that ADR passes.

The test `revision_due_leaves_out_a_merge_that_deletes_a_ticket_file` in `tests/contract.rs`
must carry the marker
`Verifies: API-revision-due-reads-ticket-merges, API-sensors-revision-due-departs`. It holds the
item *Standard output* for the count of that sensor. The other tests of `revision-due` in
`tests/contract.rs` hold that the report keeps the bash's bytes on a history without such a change.

The unit tests of the core of `repo-settings` cite this ADR. They hold each point of the report to
the answers that give it, and the names between the markers to their order by bytes.
`tests/releases.rs` holds each row `sense/<name>` to the template's trees, as it holds the rows of
the rules, under API-floor-at-v0-16-0. It holds that a sensor of `nuc`'s own has no such row.
`tests/functional_core.rs` must cite this ADR and hold the sensors' modules to no effect outside the
shell. It must also check that each trait declared in `src/sense.rs` or under `src/sense/` is
implemented only in `src/shell/` or in the core's test code.

**Not mechanically decidable:** six parts.

- Whether the two things hold for a sensor whose core asks.
- Whether the shell's answers keep the guards.
- Whether a sensor that does not ask takes all its inputs as values.
- A callback, and a trait another module of the core declares outside `src/sense/`, which the
  test does not search.
- A trait the test tells only by its name. One implemented under a renamed import escapes it.
  One of the same name declared elsewhere is held as the core's.
- Whether each sensor and option of `nuc`'s own stands in an ADR that names this one, or an ADR
  it supersedes, in its *Decision*.

The reviewer of the change decides each against the bash sensor, and the maintainer who merges it
confirms.
