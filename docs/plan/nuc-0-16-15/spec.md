# Spec: nuc 0.16.15, the governance checks projects wrote, and this repository's own bash

## Decisions

The maintainer decided these on 2027-01-01. Ticket 01 and ticket 02 draft the ADRs they call for.
The other tickets read them as given.

1. **Order.** This plan lands through its own pull request first. Then every ticket gathers on one
   branch `feat/nuc-0-16-15`, one at a time, in one pull request, which the maintainer merges.
   The release chain of nuc 0.16.15 follows. It is a patch: the floor stays v0.16.0
   (OPS-nuc-minor-names-its-floor).
2. **The seven checks of hivevm/nuc-tools#332.** All seven ship in nuc 0.16.15. #325 is the
   seventh. The notes list, per project, the scripts each may delete. Each part of a project's
   script that nuc does not take gets a reason in the notes.
3. **The revision tickets.** Tickets 01 and 04 of the design revision of 2027-01-01 join this
   work. Ticket 06 of this spec replaces the first, and ticket 11 the second. The plan commit
   deletes both old files.

Where the issues left a choice, the plan took the simplest form a test decides. Each such choice
names its alternatives under *Implementation decisions*, and the open questions list them.

## Problem

A survey of the eleven repositories with a `nuc.toml` counted 318 bash scripts (#332). Seven
governance checks were written by two or more projects, or close a blind spot of `nuc`:

- `nuc sense binding-adrs` reads a path of *Applies to* only in backticks. A bare path hides its
  ADR from every session that asks the sensor.
- A test that an ADR's *Enforcement* names may be missing, or may lack its `Verifies:` marker. The
  template's old traceability check held the first, and the port dropped it.
- An ADR's text may change after it was accepted. Only two projects check it, each in its own form.
- A document may cite a commit that a rebase rewrote. The citation then names an object no branch
  holds.
- Five projects hold the form of their action references in scripts of their own. The sensor
  `action-refs` takes one form for every workflow and knows no owner.
- `nuc sense review-binding` reports a stale review, but fails nothing. One project wrapped it in a
  check.
- `nuc sense repo-settings` does not read Dependabot alerts or security updates (#325).

This repository carries its own bash too (#331). The header of one library names two scripts that
are gone. The build script runs a fixed list of cargo commands, one of which the gate already runs
as a table. Three sensors have run since December; whether each earned its place was not asked.

Two findings of the design revision of 2027-01-01 touch the same ground. Two `Verifies:` markers of
one test may name one identifier twice, and the gate passes. The short-lines sensor prevented
nothing since it was added.

## Solution

A derived project takes up nuc 0.16.15 and turns on what it wants:

- three rules, each off until its `nuc.toml` names it: the paths of *Applies to* in backticks, the
  named tests and their markers, and the commits the documents cite;
- one sensor of `nuc`'s own, `adr-text`, that reports each change of an accepted ADR's text and
  fails under `--require`;
- options of `action-refs` that hold a form per workflow, an allowlist of owners, a first party by
  major tag, the version comment of a SHA, and the Dependabot entry;
- `nuc sense review-binding --require`, which fails where the review no longer binds the head;
- `nuc sense repo-settings`, which reports the two Dependabot settings.

The project then deletes the scripts the notes list for it. This repository deletes the
short-lines sensor and its build script, and keeps two sensors that caused changes. Once 0.16.15
is its gate, the new sensor replaces its ADR-text check.

## Existing behaviour

- **The rules** (ARCH-rules-hooks-plans-with-findings, API-clause-citations-name-held-clauses). A
  rule off by default runs only where the `rules` array of `nuc.toml` names it. No template release
  names it, so no case of the copied tables moves. `docs/adr-clauses` is the prior art; its tests
  in the check suite pin that form. The key list beside the contract test holds every key.
- **`traceability/citations`**
  (API-citations-refuse-a-repeated-identifier, now API-citations-refuse-repeats-per-block). It fails
  a marker that names one identifier twice on its own line, as `repeated`. It passes two markers of
  one test that each name an identifier once. Its tests in the check suite and the copied
  traceability table pin this.
- **The ported sensors** (`API-sensors-ported-pass-take-ups`, now
  `API-sensors-join-by-own-adrs`, now API-sensors-revision-due-departs).
  `action-refs` takes `--require sha` or `--require major-tag` and reads every workflow.
  `review-binding` takes no `--require`. `repo-settings` asks `gh` the script's four calls and
  reports its three points. A further sensor of `nuc`'s own joins only by an ADR that supersedes
  that ADR. Their contract tests and unit tests pin every line, and every default report keeps its
  bytes.
- **The gate of this repository** runs a released `nuc`
  (SEC-gates-run-a-released-nuc, now SEC-gates-never-run-their-build). So this tree can name a new
  rule or sensor only once the release that carries it is pinned.
- **This repository's own bash.**
  - The build script runs format, lint, build, and tests
    (OPS-toolchain-checks-held-without-parity, now OPS-toolchain-checks-held-as-tables). The gate,
    the portability job on Linux arm64 and Windows, and the macOS build of a release and of its test
    run it. Its test of the macOS step pins that.
  - The ADR-text check and its self-test with a fixture table hold accepted ADR text and the
    status words of added lines. `docs/CONVENTIONS.md` and the overview name it.
  - The sensors of unrun lines, surviving mutants, and short lines, each with a self-test.
- Every message of `nuc check`, the hooks, `nuc gate`, and `nuc sense` stays byte for byte
  without a new rule or option (Q-6). Two exceptions
  are named: `repo-settings` reports two more points, and `traceability/citations` fails the case
  of ticket 06. Each is named by its ADR.

## Goals served

- G-6: each new rule and the new sensor name a stable key, and `nuc explain` gives the reason.
- G-9: every ported sensor keeps the report its contract test expects without the new options.
- G-12: `repo-settings` reports the Dependabot settings. G-12 names the v0.18.0 script's report
  today, so ticket 01 drafts its change for the human.
- Q-1: a rule that cannot decide, such as a cited commit in a shallow clone, never passes.
- Q-6: every new check ships off. The two changes of a default output are named by their ADRs.
- The seven checks serve no further criterion directly. They serve the survey's aim: the projects
  delete about 30 scripts.

## User stories

1. As a project maintainer, I want a rule to fail a bare path in a draft's *Applies to*, so that
   `binding-adrs` finds the ADR.
2. As a project maintainer, I want a rule to fail a named test that no file defines, so that the
   record names no test that is gone.
3. As a project maintainer, I want that rule to fail a named test without the ADR's marker, so
   that the citations sensor counts it.
4. As a project maintainer, I want the gate to fail a change of accepted ADR text, so that only a
   successor or a normalization changes a decision.
5. As a project maintainer, I want a rule to fail a citation of a commit `HEAD` lacks, so that a
   rebase leaves no dead citation.
6. As a project maintainer, I want one sensor to hold a form per workflow, so that I delete my
   wrapper script.
7. As a project maintainer, I want `action-refs` to fail an owner I did not allow, so that a new
   supplier needs a decision.
8. As a project maintainer, I want `action-refs` to ask a version comment beside each SHA, so
   that a reader knows the release.
9. As a project maintainer, I want `review-binding --require` to fail a stale review, so that CI
   refuses what the review did not see.
10. As a project maintainer, I want `repo-settings` to report the two Dependabot settings, so
    that a setting turned off is seen.
11. As a project maintainer, I want the notes to list my scripts to delete and the parts nuc
    left, so that I keep a script knowingly.
12. As a session writing tests, I want the markers of one test to name each identifier once, so
    that a map leaves no double marker.
13. As the maintainer of nuc-tools, I want the bash this repository no longer needs gone, so that
    the gate runs what prevents a mistake.

## Implementation decisions

- **One ADR per check, and one successor per old ADR.** Ticket 01 drafts seven new ADRs. It also
  drafts the successor that lets four of them join the ported sensors. Ticket 02 drafts the four
  successors of the cleanup. The working titles stand under *ADR impact*.
- **Check 1, `docs/adr-applies-paths`**, a rule off by default. It reads the *Applies to* of each
  project ADR whose status is `proposed`. A word outside a code span that is a path fails, with the
  reason `bare`. A path holds a `/`, or is a file name with an extension, or names a tracked file.
  - Why the proposed ADRs: an accepted ADR changes only by a successor, which is proposed first. So
    the rule reads the tree alone and needs no range.
  - Alternative: read each ADR a range adds or changes, as the project's script does. It needs a
    base, which a rule of `nuc check` does not take.
- **Check 2, `traceability/named-tests`**, a rule off by default. It reads the *Enforcement* of
  each accepted project ADR. A name in backticks of lower-case words joined by three or more
  underscores is a named test.
  - Reason `undefined`: no file defines the name as a function or a field.
  - Reason `elsewhere`: the text names the test's file, and that file does not define it.
  - Reason `unmarked`: a Rust test of that name carries no `Verifies:` marker that cites the ADR.
  - The rule reads names and files as the project's two scripts read them, with their fixtures as
    its cases.
  - Alternative: two rules, one per script. One rule reads the names once.
  - Alternative: markers in every language. The project's script reads Rust alone, and no other
    project asked.
- **Check 3, `nuc sense adr-text`**, a sensor of `nuc`'s own. It ports this repository's ADR-text
  check whole, both parts: the text of an accepted project ADR, and the status words of an added
  line. It reads the commits of the range, by default from the merge base with `origin/main`. It
  passes a commit whose message holds a line `ADR map:` alone.
  - It fails nothing. Under `--require` it exits 1 on a finding.
  - Its cases are the fixture table of this repository's self-test.
  - The project variant reads a merge by its remerge diff, and a base from a variable. It also
    checks a step of the template's skill. nuc takes none of them, and the notes say why.
  - Alternative: a rule beside `docs/base-blobs`, as #332 suggests. A rule reads the tree, not a
    range of commits.
  - Alternative: only the first part. This repository could then not delete its script.
- **Check 4, `docs/cited-commits`**, a rule off by default. It reads every file under `docs/` but
  the `NUC-` ADRs. A word of 7 to 40 lower-case hex digits that names a commit fails as
  `unreachable` where `HEAD` does not reach it. A word that names no object, or another object,
  passes.
  - The shell asks git for each word's object and its ancestry, and the core takes the answers as
    values.
  - In a shallow clone a commit not found to be an ancestor fails as `shallow`, since the rule
    cannot decide (Q-1).
  - Alternative: pass it with a note, as the project's script does. That passes what it could not
    decide.
- **Check 5, the options of `action-refs`.** Each is opt-in, so a declared check keeps its result.
  - `--files <pattern>`, repeated, reads only the workflows the patterns name, in the syntax of a
    table's `files`. A form per workflow is then two declared checks.
  - `--owners <owner>[,<owner>]` fails a reference of another owner.
  - `--first-party <owner>[,<owner>]`, with `--require sha`, asks a major tag of those owners.
  - `--version-comment`, with `--require sha`, fails a SHA without a comment `# v<version>`.
  - `--dependabot`, with `--require sha`, fails a `.github/dependabot.yml` without a
    `github-actions` entry, as `--require major-tag` does.
  - Alternative: a table in `nuc.toml`. That widens its contract for one sensor.
  - Alternative: the version comment and the Dependabot entry always under `--require sha`. That
    turns a green project red (Q-6).
- **Check 6, `nuc sense review-binding --require`.** It exits 1 where the report finds no hand-off
  commit. It exits 1 too on a commit that changes the tree after the reviewed one. The report
  keeps its bytes.
  - A pull request into a branch other than `main`, and one of Dependabot, are the host's events.
    The project's workflow decides when the step runs. The notes say so.
  - This repository does not declare it, since its hooks run the gate before each hand-off.
- **Check 7, `repo-settings`.** It asks `gh` two more calls: the vulnerability alerts and the
  automated security fixes of the repository. It reports each as a point, expected on, after the
  three points of today. A call that fails counts as a setting it cannot read, as today.
  - `CONTRIBUTING.md` of this repository names both under *Repository settings*.
  - The settings walk of the `normalize` skill is the template's; this plan does not change it.
  - Alternative: read the expectation from a line of `CONTRIBUTING.md`. No other point does.
- **Revision ticket 01, the markers of one test.** `traceability/citations` fails a test whose
  markers in one comment block name one identifier twice. Its successor decides whether two
  clauses of one ADR on two markers pass.
- **The cleanup of #331.**
  - The header of the library this repository's checks share names the scripts that source it
    today.
  - The short-lines sensor goes, with its self-test, fixture, and tables, by a successor that
    drops it.
  - The build script goes. The gate runs lint, build, and tests as tables beside the format table.
    The portability job and the two macOS steps run the same commands as steps. A test holds each
    step to the tables.
  - Alternative: keep the build script as the one list of four places. It is the pick if the
    human rejects the successor.
- **Judged sensors (#331).** A sensor stays where a hand-off acted on it:
  - the unrun-lines sensor led to 84eb2a87 and 2b05af1a, two tests of nuc 0.16.12;
  - the surviving-mutants sensor led to 24a018e9, 5913c247, 66f1392d, and ae448058;
  - the short-lines sensor led to no commit: #324 named 500 lines and rewrapped none, #329 named 11
    lines of copied skills. The review found the uneven lines of a0db2194.
- **This repository takes them up in the release chain.** The pin of 0.16.15 turns on each rule
  this tree passes. It declares `nuc sense adr-text --require` and deletes the ADR-text check. Each
  ticket of a rule runs it on this tree through the built `nuc` and names what it finds.

## Testing decisions

- The seams are the existing ones:
  - the tests of the check suite for a rule, with `docs/adr-clauses` as prior art for one off by
    default;
  - the unit tests of a sensor's core and its contract test, with `review-binding` as prior art;
  - the contract tests of `repo-settings` on a stand-in `gh`;
  - the key list beside the contract test, and `nuc explain` for each key and sensor;
  - the test of the macOS step of a release, widened to the portability job.
- A project's script that a check ports brings its fixture table as the cases, where it has one.
- Each rule gets a case on a tree whose `nuc.toml` does not name it: no finding (Q-6).
- The copied tables gain no case. Where a change moves one, its ADR lists it (Q-2).

## Out of scope

- The template's files, the settings walk of the `normalize` skill among them.
- The changes in the derived projects, which each takes up on its own.
- What #332 leaves to the projects: ShellCheck, workflow hardening, the mutants and unrun-lines
  sensors, and the checks of one project.
- Turning a new rule on in a template release, which the template's maintainer decides.
- Markers of a named test in a language other than Rust.

## ADR impact

Binding: NUC-checks-run-by-nuc, NUC-decisions-cite-tests, NUC-decisions-are-proposed-then-accepted,
NUC-design-is-revised, ARCH-rules-hooks-plans-with-findings, API-command-line-explains-clauses,
ARCH-rules-ported-gh-for-settings, SEC-checks-and-gh-spawned-directly,
DEV-checks-change-here-against-copies, DEV-own-clauses-change-by-supersession,
TEST-copied-tables-record-the-bash, OPS-unrun-lines-sensor-in-toml,
DEV-mutants-sensor-runs-on-instruction, SEC-action-shas-declared-in-toml.

New ADRs, drafted in ticket 01 (working titles):

- `API-applies-paths-stand-in-backticks`: the rule of check 1.
- `API-named-tests-exist-and-cite`: the rule of check 2.
- `API-adr-text-sensor-holds-accepted-text`: the sensor of check 3.
- `API-cited-commits-reachable`: the rule of check 4.
- `API-action-refs-takes-forms-and-owners`: the options of check 5.
- `API-review-binding-requires-a-binding-review`: the `--require` of check 6.
- `API-repo-settings-reads-dependabot`: the two points of check 7.

Successors, each restating its old ADR whole with `Supersedes:`:

- of `API-sensors-ported-pass-take-ups` (now `API-sensors-join-by-own-adrs`, now
  API-sensors-revision-due-departs), drafted in ticket 01. It
  lets a sensor of `nuc`'s own and an option of `nuc`'s own join by an ADR that extends it. It drops
  the Dependabot settings from its *Out of scope*, and names the two points in the report of
  `repo-settings`.
- of API-citations-refuse-a-repeated-identifier (now API-citations-refuse-repeats-per-block),
  drafted in ticket 02. It changes clause 4: two markers of one comment block that name one
  identifier fail.
- of OPS-short-lines-sensor-in-toml (now OPS-short-lines-sensor-dropped), drafted in ticket 02. It
  drops the sensor. The only test that cites the old ADR goes with it.
- of OPS-toolchain-checks-held-without-parity (now OPS-toolchain-checks-held-as-tables), drafted in
  ticket 02. Clauses 2, 5, 6, and 7 name the tables and the steps in place of the build script.
- of SEC-gates-run-a-released-nuc (now SEC-gates-never-run-their-build), drafted in ticket 02.
  Clause 5 and the *Enforcement* name the build tables in place of the build script.

The ADR-text check of this repository goes in the release chain. No ADR names it in its
*Enforcement*. Its self-test cites NUC-decisions-are-proposed-then-accepted, so the sensor's tests
in `nuc` cite that ADR too. `docs/SPECIFICATION.md` changes in G-12 only, by the human in
ticket 12.
