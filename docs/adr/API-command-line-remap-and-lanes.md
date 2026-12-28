# API-command-line-remap-and-lanes: `nuc` reads `nuc.toml` as a TOML subset with the checks a project declares as `[[check]]` tables, each a label, a vector, and the optional keys `files`, `sensor`, and `alone`, and a table `[lanes]` of routine and risky paths, writes one finding per line as `<file>[:<line>]: <rule ID>: <message> [<rule ID>:<reason>]`, `nuc measure` its measures ending in `tokens <n>`, `nuc sense` a sensor's report, `nuc branch` its script's lines, and exits 0, 1, or 2, `nuc hook` also 3 or 4, and `nuc remap` as its script does

- **Status:** ⚪ superseded by API-command-line-and-claim-exits
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the keys and the syntax of `nuc.toml`, the `[[check]]` tables and the table `[lanes]` among them, and how `src/config.rs` reads them, the text output of every `nuc` command, `nuc measure`'s, `nuc sense`'s, and `nuc branch`'s among them, the reason every finding carries and the list of keys kept beside its test, the keys `branch/<name>:<reason>` of the refusals of `nuc branch`, and the exit codes, `nuc remap`'s among them, and how `nuc gate` orders and shows a declared check by its keys
- **Supersedes:** [API-command-line-and-check-keys](API-command-line-and-check-keys.md)

## Context

This ADR carries the decision of API-command-line-and-check-keys over word for word, with three
additions that the ports and the hand-off of template release v0.18.0 ask of `nuc` 0.16.0
(hivevm/nuc-tools#240):

- **`nuc remap`.** API-remap-keeps-the-script-contract ports the template's `remap.sh` and keeps
  its exit codes, as clause 2 of the template's `NUC-template-bash-moves-into-nuc` asks. Clause 7
  had every command exit 2 when it cannot decide and named each exception. The script exits 1
  where it refuses and 2 where references are left. Clause 7 now names `nuc remap` among the
  exceptions. The maintainer chose on 2026-12-27 to supersede this contract now, rather than leave
  the two ADRs reading apart until a later one.
- **The table `[lanes]`.** The template's `NUC-changes-take-three-lanes` names the routine and the
  risky paths of a project under `[lanes]` in `nuc.toml`. Clause 1 refused every table but
  `[[check]]` as unreadable. Clauses 1 and 10 now read the table.
- **The refusals of the hand-off.** The template's `NUC-handoff-has-five-sections` and
  `NUC-changes-take-three-lanes` ask `nuc branch ready` to refuse a hand-off without its five
  sections, without its lane, or with a lane below its paths. Clause 8 had `ready` refuse as its
  script does, and the script checks neither. Clause 8 now names these refusals, which
  API-ready-checks-handoff-sections and API-ready-checks-the-lane decide. They exit 2 and end in
  the keys `[branch/ready:sections]` and `[branch/ready:lane]`, as the maintainer decided on
  2026-12-27. The list of keys holds the two, and `nuc explain branch/ready` names them.
  API-branch-commands-check-the-handoff names them as the place where `ready` leaves the bash.

Where the old text cited an ADR since superseded as deciding, the clause cites its successor in
force, and decides the same: SEC-gate-jobs-split-declared-checks, API-gate-runs-the-carried-list,
API-sensors-ported-to-the-list, and API-shims-cite-one-adr. The parity harness that compared
`nuc branch` with its scripts is retired (TEST-copied-tables-record-the-bash), so the Enforcement
no longer names it; the contract tests assert the output and the exit code the scripts had.

The rest of this section is the context of API-command-line-and-check-keys, as it stood.

This ADR carries the decision of API-command-line-and-exits over word for word and adds the
optional keys of a declared check, clause 9. Template release v0.15.0 drops the bash runner, and a
derived project declares its own checks as `[[check]]` tables. Three needs came back from the
take-ups of v0.15.0, this repository's and a derived project's:

- A table takes no glob. A lint over the project's own scripts lists the files, and the list
  falls behind a new script, or a script of the project's own lists them by `git ls-files`.
- A table has no kind. The runner showed a sensor by its first line, as a report. `nuc gate` shows
  a declared sensor as a check that passed.
- The gate starts the declared checks side by side. A check timed in milliseconds cannot hold its
  bound while the builds run on the same cores. A derived project worked around it three times,
  last by polling the process table until the gate had no other child (nuc-tools#221).

The maintainer decided on 2026-12-26 that a table names a pathspec `files`, which `nuc gate`
expands by git, and the keys `sensor = true` and `alone = true`. A sensor is shown as the runner
showed one, and its exit still decides, as under the runner. What `nuc gate` may execute for
`files` is decided in SEC-gate-executes-declared-checks.

The contract's clause on `nuc branch` once named one divergence from the scripts: outside a git
working tree, `nuc branch claim` exited 2 where `claim.sh` exits 1. The claim contract of the
`work-tickets` skill reads exit 2 as a lost race, so a session that ran the claim outside a
repository read a race it had not lost. On 2026-12-22 the human decided that the code ends the
divergence first and the record follows. The claim's core now decides that directory and stops, as
its script does.

Before `nuc branch`, the contract of the command line had every clause below but the one for it. It
held "every command of `nuc`" to one contract for the standard output and the exit codes. It named
clauses of their own for `nuc measure` and `nuc sense`, and none for `nuc branch`.

[API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md) ports the
template's three git workflow scripts as `nuc branch ready`, `drop`, and `claim`. It decides their
output and their exit codes as the bash's, and the code follows it:

- the standard output carries what the bash prints there, byte for byte, and no finding;
- exit 1 means refused or stopped, as the script refuses, with no finding and no key
  (`End::Refused` and `End::Stopped` in `src/branch.rs`, mapped in `src/shell/branch.rs`);
- a subcommand's run starts once `nuc` has read `nuc.toml`, the subcommand's name, and the
  README. Its first step is the refusal of the tree's release. Outside a git working tree, the run
  of `nuc branch claim` starts at once, and its core stops, as its script does;
- a refusal of `nuc`'s own during the run but a usage error exits 2 and ends in a key
  `[branch/<name>:<reason>]`, a form the key clause of the contract does not list
  (`End::NotDecided`, and the refusal of the release);
- a refusal before the run exits 2 as for every command, without a `branch/` key. Such are an
  unreadable current directory, a directory outside a git working tree for `drop` and `ready`, a
  refusal of `nuc.toml`
  with its key `[config/toml:<reason>]`, and an unreadable README. A standard output that cannot
  be written, after the run, exits 2 the same way;
- a usage error, such as `--root`, exits 2 without a `branch/` key wherever it is found. An
  argument given to `drop` or `ready` is found after the refusal of the release.

`nuc branch claim` ends with exit 2 where another session claimed the ticket first (`End::Taken`),
as its script does. That exit says the claim lost a race, not that `nuc` cannot decide. The claim
contract of the `work-tickets` skill reads exit 2 of the script that way. The reasons of `nuc`'s own
refusals are those each subcommand lists in `src/branch/`: `environment`, `filter`, `submodule`,
`driver`, `identity`, `sign`, `transport`, `git`, and `release`. The contract and the ADR of `nuc
branch` then said different things about one command, a question the hand-off of #134 raised. So the
contract has a clause for `nuc branch`, as it has one for `nuc measure` and one for `nuc sense`.

[SEC-gate-executes-declared-checks](SEC-gate-executes-declared-checks.md) has a project declare
its own checks in `nuc.toml`, each a label and an argument vector, which `nuc gate` runs after the
runner's list. It decides what `nuc` may execute and which programs and arguments it refuses. It
leaves the keys and the syntax to this contract. TOML writes a list of records as an array of
tables, `[[check]]`, one header per record. Such a table reads without a crate as the two keys do:
a header line, then lines of a key and a value.

`nuc` runs in the hooks and the CI of every derived project. Three things it shares with them
outlive any release. The first is the `nuc.toml` the template release ships
([API-toml-rules-and-hooks](API-toml-rules-and-hooks.md), which leaves its
format out of scope). The second is the line a finding is printed as, which editors, scripts, and
the parity harness read ([TEST-parity-corpus-pinned](TEST-parity-corpus-pinned.md)). The
third is the exit codes the hooks and CI branch on. G-6 asks a finding to name a stable rule ID and
`file:line`. G-5 and Q-1 ask every run that could not decide to fail closed with a message naming
how to install `nuc`. Q-6 asks that an update of `nuc` never turn a green project red. Q-3 counts
every dependency against the supply chain; `nuc` adds a crate only as
[OPS-crates-pass-deny-and-audit](OPS-crates-pass-deny-and-audit.md) allows, and reads `nuc.toml`
without one. A newer template release may add a key that an older `nuc` does not know; that `nuc`
then says it is too old and does not guess. The JSON and SARIF of G-7 stand beside the text
([API-output-formats-carry-reason](API-output-formats-carry-reason.md)). A hook whose bash runs the
project's checks tells its shim that they run now. The standard output is taken by findings, and a
hook's refusal guards a ref, not a file
([API-hook-checks-without-runner](API-hook-checks-without-runner.md)).

From template release v0.9.1 on, every finding of the bash checks ends in a key,
`[<rule>:<reason>]`: the rule and one word for the cause, such as `[docs/adr-index:unlisted]`. The
template's fixture tables expect that key and the data a line names, never its wording, so a test
or a reader tells two causes of one rule apart without parsing a message that may change in any
release. A rule of `nuc` reports several causes under one rule ID, and its findings told apart
only by their wording. `nuc` ports the releases that print the key.

From template release v0.10.0 each hand-off states its tokens in a Measures line, which only the
harness knows. `nuc measure` reads them from the harness's transcripts
([API-reads-outside-measure-alone](API-reads-outside-measure-alone.md)). It reports no finding: what
it writes is a figure to paste, so the standard output, kept for findings alone, has no room for it.

[API-sensors-ported-by-git](API-sensors-ported-by-git.md) ports the template's
sensors that need only git as `nuc sense <name>`. A sensor reports no finding either: it prints a
report in prose, which a session reads and the template's check run shows by its first line. The
standard output, kept for findings and measures, has no room for it.

## Decision

We will hold every command of `nuc` to one contract for `nuc.toml`, the standard output, and the
exit codes, as the clauses below decide.

1. **`nuc.toml`:** comments, blank lines, two keys, the tables of the declared checks, and the
   table `[lanes]`.
   - `minimum` is a string `"X.Y.Z"`. `rules` is an array of strings that may span lines and end
     in a comma. Both stand before the first table.
   - The file is read without a TOML crate. `minimum` is read first: above the running version,
     `nuc` refuses as too old before any other key is judged.
   - A key it does not know, a key set twice, or any other syntax refuses the run as unreadable;
     neither is ignored.
   - A string is plain, between double quotes, without an escape.
   - The table `[lanes]` reads as clause 10 decides.
2. **Declared checks:** each declared check is one table.
   - A table opens with the line `[[check]]`, with nothing but a comment after it.
   - It holds two keys, each once: `label`, a string, and `run`, an array of strings that may span
     lines and end in a comma. A table without either key refuses the run as unreadable.
   - It may hold the optional keys of clause 9, each at most once. Any other key refuses the run as
     unreadable.
   - `label` is not empty. Two tables with the same `label` refuse the run as unreadable.
   - A `nuc.toml` with a table must name in `minimum` at least the first release of `nuc` that
     reads the tables. Otherwise `nuc` refuses the run as unreadable, `[config/toml:unreadable]`.
     The reason `old` names a running `nuc` older than the file. Here the file is wrong, not the
     `nuc`.
   - `run` holds at least one string. Its first string is the program, the rest its arguments.
   - SEC-gate-jobs-split-declared-checks refuses some programs and arguments, such as a path as
     the program or an argument with a space. Each refuses the run as unreadable. The refusal names
     the label and the cause.
   - The tables are the declared checks in the order of the file. `nuc gate` lists and starts them
     in that order, a check with `alone = true` as clause 9 decides.
   - Every command reads the tables and refuses as above, not `nuc gate` alone. So a malformed
     check never waits for the one command that runs it (Q-1). `nuc remap` reads no `nuc.toml`, as
     its script reads none (API-remap-keeps-the-script-contract).
   - A `label` must differ from the label of every line of the runner's list. Where one does not,
     `nuc gate` exits 2 before any check runs. `--only` selects a check by its label, and no label
     names two checks.
3. **Output:** each finding is one line
   `<file>[:<line>]: <rule ID>: <message> [<rule ID>:<reason>]` on the standard output, and
   nothing else stands there.
   - The location of a finding of `nuc hook` is the ref the hook guards, such as
     `refs/heads/main`, where it guards no file.
   - The summary, every refusal, and its message stand on the standard error.
   - The message of a refusal a newer `nuc` resolves names how to install or update it.
   - The line is omitted where the rule names none, as for a missing file.
   - `nuc gate` writes the findings of the checks it runs in-process on the standard output.
     Everything else it prints stands on the standard error, as clause 4 of
     [API-gate-runs-the-carried-list](API-gate-runs-the-carried-list.md) decides.
4. **`nuc measure`:** it writes its measures on the standard output and nothing else there. The last
   line is `tokens <n>`, the part of the Measures line to paste. A breakdown, a draft, or the split
   of the tokens it is asked for stands before that line. The split of `--split` is the line right
   before it, `tokens <fresh> + <cache reads> cached`. Its refusals go to the standard error, as
   every refusal does.
5. **`nuc sense`:** it writes the sensor's report on the standard output and nothing else there.
   The report is byte for byte the bash's, as
   [API-sensors-ported-to-the-list](API-sensors-ported-to-the-list.md) decides. Its
   refusals go to the standard error. Each refusal of its own ends in a key
   `[sense/<name>:<reason>]`. A name it does not know ends in `[sense/unknown:name]`.
6. **The key:** every finding, of `nuc check` and of `nuc hook` alike, carries a reason. The
   reason is one word of lower-case ASCII letters. The line ends in a space and
   `[<rule ID>:<reason>]`, the key.
   - Where the bash of template release v0.11.0 names a key for the same finding, the reason is
     that key's.
   - Elsewhere `nuc` names its own reason. Such are a rule that release no longer has, a cause the
     bash keys under another rule, and every `hook/` rule.
   - The key is shown on a tree of every release, those whose bash prints none included.
   - A key is as stable as a rule ID (G-6). A reason is added with the cause it names. It is never
     renamed, dropped, or given to another cause. A release that would do so supersedes this ADR.
7. **Exit codes:** every command exits 0 without a finding, 1 with findings, and 2 when it cannot
   decide.
   - Every cause that keeps `nuc` from deciding exits 2, one code for all of them, but where an
     exception below names another code.
   - A panic exits 101, non-zero as well.
   - `nuc hook` exits 3 and 4 where
     [API-shims-cite-one-adr](API-shims-cite-one-adr.md) says, and no other command does. Its
     `--record` exits 0 or 2.
   - `nuc measure` exits 0 where it printed its measures and 2 where it cannot. It never exits 1,
     since it reports no finding.
   - `nuc sense` exits 0 where it printed the report, 1 where a `--require` fails, and 2 where it
     cannot decide.
   - `nuc branch` exits as clause 8 decides.
   - `nuc remap` exits as its script does, as
     [API-remap-keeps-the-script-contract](API-remap-keeps-the-script-contract.md) decides. It exits
     0 where every reference moved, and 2 where references are left for the hand. It exits 1 on a
     refusal and on a move under `--check`.
8. **`nuc branch`:** each subcommand writes on the standard output what its script prints there,
   byte for byte, and nothing else. It reports no finding.
   - [API-branch-commands-check-the-handoff](API-branch-commands-check-the-handoff.md) decides
     what the script prints there, git's own output of a step included.
   - Its refusals go to the standard error, as every refusal does.
   - It exits 0 where it is done.
   - It exits 1 where the subcommand refuses as its script does, or a step stops. Such an exit
     carries no finding and no key. The first line `nuc` writes on the standard error, after any
     lines of git's, opens with the script's label.
   - `nuc branch ready` refuses a hand-off that lacks one of its sections, as
     [API-ready-checks-handoff-sections](API-ready-checks-handoff-sections.md) decides, with the key
     `[branch/ready:sections]`. It refuses one that lacks its lane or names a lane below its paths,
     as [API-ready-checks-the-lane](API-ready-checks-the-lane.md) decides, with the key
     `[branch/ready:lane]`. These refusals are no script's. They are refusals of `nuc`'s own during
     the run and exit 2, as a bullet below decides.
   - `nuc branch claim` exits 2 where another session claimed the ticket first, as its script does.
     That exit carries no key. The last line on the standard error, the one `nuc` writes, opens
     with the label `claim:`. Git's lines of a step may stand before it.
   - A subcommand's run starts once `nuc` has read `nuc.toml`, the subcommand's name, and the
     README. The refusal of the tree's release is its first step.
   - Outside a git working tree, the run of `nuc branch claim` starts at once. Its core stops with
     the script's line, and it exits 1 as its script does. The first line `nuc` writes on the
     standard error opens with the label `claim:`.
   - Each refusal of `nuc`'s own during the run but a usage error exits 2. It ends in a key
     `[branch/<name>:<reason>]`, the refusal of the release among them. `<name>` is the
     subcommand. The reason is one word of lower-case ASCII letters.
   - A refusal before the run exits 2 as clause 7 decides, without a `branch/` key. Such is a
     directory outside a git working tree for `drop` and `ready`. A refusal of `nuc.toml` ends in
     its key `[config/toml:<reason>]`.
   - A usage error exits 2 as clause 7 decides, without a `branch/` key, wherever it is found.
   - A standard output that cannot be written, after the run, exits 2 without a key.
   - In every exit 2 but the lost claim, the first line `nuc` writes on the standard error, after
     any lines of git's, opens with `nuc:`.
   - A reason of `nuc branch` is as stable as the reason of a finding, as clause 6 decides.

9. **The optional keys of a declared check.** A table may hold any of three keys more.
   - `files` is an array of strings that may span lines and end in a comma, with at least one
     string. Each string is a git pathspec, its magic such as `:!` included.
   - `nuc gate` expands `files` as SEC-gate-jobs-split-declared-checks decides. It appends the files
     to the vector of `run`, in the order git lists them. Where no file matches, the check runs with
     `run` alone.
   - A string of `files` is no argument of `run`. The refusal of a character a shell reads, which
     SEC-gate-jobs-split-declared-checks decides for an argument, does not read it.
   - `sensor` is `true` or `false`. A check with `sensor = true` is shown as the runner showed a
     sensor: `sensor: <label>`, its first line, and how many lines follow. Its exit decides as the
     exit of any other check does.
   - `alone` is `true` or `false`. `nuc gate` starts a check with `alone = true` only after every
     other check it started has ended, and starts nothing beside it. Two such checks run one after
     the other, in the order of the file, after every other check.
   - Each key absent reads as `false`, and `files` absent as no files. A table without them runs
     as it ran before the keys.
   - A value of another type, or an empty `files`, refuses the run as unreadable. The refusal names
     the label and the key.
   - A `nuc.toml` with one of these keys must name in `minimum` at least the first release of `nuc`
     that reads it. Otherwise `nuc` refuses the run as unreadable.

10. **The table `[lanes]`.** `nuc.toml` may hold one table `[lanes]`.
    - It opens with the line `[lanes]`, with nothing but a comment after it. It stands after the
      two keys, before or after the tables of the declared checks. Its keys are the lines up to the
      next table or the end of the file.
    - It holds the keys `routine` and `risky`, each at most once, and no other. Each is an array of
      strings that may span lines and end in a comma. Each string is a git pathspec, its magic such
      as `:!` included, as for `files` in clause 9.
    - A key absent reads as no paths, and so does the table absent.
    - A second table `[lanes]`, a key it does not know, a key set twice, or a value of another type
      refuses the run as unreadable. The refusal names the table and the key.
    - A `nuc.toml` with the table must name in `minimum` at least the first release of `nuc` that
      reads it. Otherwise `nuc` refuses the run as unreadable.
    - Which lane a change takes by these paths, API-ready-checks-the-lane decides.

**Out of scope:**

- what a declared check may run and how it is spawned, which SEC-gate-jobs-split-declared-checks
  decides;
- the JSON and SARIF formats of G-7;
- options a rule may take;
- the wording of the messages, which may change in any release, but for the labels that open
  the lines of `nuc branch`, which clause 8 names;
- the output of `nuc explain`, which is prose. It takes a rule ID, not a key, or the name
  `branch/ready`, whose text names the two reasons of the refusals of the hand-off;
- what `nuc branch` does to the repository and when it refuses, which
  API-branch-commands-check-the-handoff and the ADRs it names decide;
- what `nuc remap` reads and rewrites, which API-remap-keeps-the-script-contract decides;
- which sections a hand-off carries and which lane a change takes, which
  API-ready-checks-handoff-sections and API-ready-checks-the-lane decide.

## Latitude

None.

## Alternatives considered

- **The exit codes of `nuc` for `nuc remap`, 2 for a refusal** — one table of codes for every
  command but the named ones. The template's `NUC-template-bash-moves-into-nuc` keeps the script's
  codes, and the skills read them.
- **The exception for `nuc remap` folded into API-command-line-and-claim-exits** — one successor
  less. That ADR waits for `nuc` 0.17.0, so until then the contract in force would say one thing
  of `nuc remap` and API-remap-keeps-the-script-contract another. The maintainer chose the
  successor now on 2026-12-27.
- **The gap named as a consequence of API-remap-keeps-the-script-contract** — no successor, but
  a contract in force that the code contradicts.
- **The lanes as keys of their own, `routine = […]` beside `minimum`** — no table to read, but a
  key at the top would read as a setting of `nuc` and not of the review, and a later key of the
  lanes would crowd the top.
- **The lanes as `[[check]]`-like tables, one per path** — room for a reason per path, but a list
  of tables to read where two arrays say it.
- **A file of its own for the lanes** — no change of this contract, but a second file of `nuc`'s
  to find and to pin, where the template names `nuc.toml`.
- **The refusals of the hand-off with exit 1 and no key, as the refusal of a missing Measures
  line** — what the script's own check of the hand-off does. These refusals are no script's, and
  every other refusal of `nuc`'s own exits 2 and ends in a key a caller can branch on. The
  maintainer chose exit 2 and the keys on 2026-12-27.

- **`nuc branch claim` exits 2 outside a git working tree** — what was decided until 2026-12-22,
  as a known divergence from `claim.sh`. The claim contract reads exit 2 as a lost race,
  so a session outside a repository read a race it had not lost. The core decides that directory
  instead, as the script does. `drop` and `ready` keep exit 2 there: their scripts read the
  repository they stand in, never the directory they run in.
- **No clause for `nuc branch`** — what the contract decided before, accepted on 2026-12-13 with
  every other clause of this one. Its clauses for the standard output, the key, and the exit codes
  then said one thing of `nuc branch` and API-branch-commands-keep-remote-hooks another, so this
  ADR added the clause.
- **A separate exit code for a lost claim, such as 3** — a caller could tell a lost race from a
  run that cannot decide by the code alone. But the script exits 2 there, and `nuc branch` keeps
  parity with it. The claim contract of the `work-tickets` skill reads exit 2 as "another session
  was first", so a session that runs the script or `nuc branch` would branch on two codes. The
  code 3 is also `nuc hook`'s alone.
- **Findings for the refusals of `nuc branch`** — one line form for every command, but a refusal
  of a branch names no file and no line. A finding on the standard output would also break the
  byte-for-byte parity with the script's lines.
- **Exit 2 for every refusal of `nuc branch`, the script's included** — one code for every
  refusal, but a branch with a fixup refused by `ready` would exit otherwise than the script. A
  caller of the script that branches on 1 would read the same refusal as a run that cannot
  decide.
- **The clause in API-branch-commands-keep-remote-hooks alone, with the contract naming it as an
  exception** — no successor of the contract, but a reader of the contract would not learn the
  codes of `nuc branch` from it. The contract's own clauses on the standard output and the exit
  codes would still have to change.
- **A table of two keys alone** — what the contract decided until 2026-12-26. A lint over the
  project's scripts then needs a script of its own, a sensor reads as a pass, and a timed check
  waits for the gate with a poll of the process table.
- **A glob of `nuc`'s own in `run`** — one key less, but a second syntax of patterns beside git's,
  and a string of `run` that is sometimes a pattern. A reader could not tell an argument from one.
- **A key `kind = "sensor"`** — room for more kinds later, but no other kind is asked for, and a
  string to spell where a boolean says it.
- **A sensor whose exit never fails the gate** — a report reads as a report, but a sensor that
  cannot run would pass, against Q-1. The runner failed on it too, and `--require` is how a sensor
  enforces.
- **A key `after = [<labels>]` for an order of checks** — more general, but a graph of checks to
  read and to refuse for its cycles, where the need is one check with the cores to itself.
- **Two keys and no declared check** — what the contract decided before, accepted on 2026-11-19 with
  every other clause of this one. A project had nowhere to declare a check without a shell, so a
  clause for the declared check replaced that one.
- **An array of arrays, `checks = [["Build", "cargo", "build"]]`.** No table syntax to read, but
  the label hides as the first string, and a reader tells it from the program by position alone.
- **A table per label, `[check.Build]`.** One header per check, but a label becomes a bare key
  with TOML's rules for keys, and a label with a space needs quoting the subset does not read.
- **A label equal to a runner line allowed, the declared check run as well.** A project could
  shadow a line of the template, but `--only` and the summary would name two checks by one label.
- **The `run` value as one string split at spaces.** Closer to the step of `checks.yml`, but the
  split is a rule a reader has to know, and the vector is what the program receives.
- **No clause for `nuc sense`** — what the contract decided before it, accepted on 2026-11-16 with
  every other clause of this one. Its standard output held findings and measures alone, so a
  sensor's report had nowhere to write it, and a clause of its own was added.
- **The exit codes of each bash sensor** — strict parity, but some sensors exit 1 where they cannot
  read their input. `nuc sense` would then answer 1 for two causes, and a gate could not tell a
  failed `--require` from an unreadable tree.
- **No clause for `nuc measure`** — what the contract decided before it, accepted on 2026-11-15 with
  every other clause of this one. Its standard output held findings alone, so a command that reports
  a figure had nowhere to write it, and a clause of its own was added.
- **The figure on the standard error** — the standard output would stay the findings' alone, but a
  figure meant to be pasted or redirected belongs where a shell pipes it.
- **The line without a key** — what the contract decided before the key, accepted on 2026-11-06
  with every other clause of this one. Once the bash keys every finding, `nuc` cannot be
  held to the template's fixture tables by key, and a reader who switches from the bash loses the
  word that names the cause, so the contract that followed replaced that clause.
- **The reason alone at the end, `[<reason>]`** — no rule ID twice on a line, but its end differs
  from the bash's, so a reader or a test that looks for a line ending in `[<key>]` needs two forms.
- **The key in place of the rule ID, `<file>[:<line>]: <rule ID>:<reason>: <message>`** —
  compact, but the field changes its meaning, and every reader of the old form breaks.
- **The reason free to change, like the wording** — less to keep, but a reason is what a reader
  and a test branch on in place of the wording, and it would break with a release as the wording
  may.
- **`nuc explain` on a key** — copied from the output as it stands, but the reasons have no
  explanation of their own to give, and the rule's reason is what `nuc explain` gives.
- **The codes 0, 1, and 2 for every command, `nuc hook` included, and a file as every location**
  — the first contract of the command line, accepted on 2026-10-31. It left a hook no way to tell
  its shim that the checks run now, and gave a refusal that guards a ref no location. The hook
  contract needed both, so the contract that followed replaced it and kept every other clause.
- **Ignoring an unknown key** — forward compatible without a version bump, but a key a newer
  template adds would be dropped silently by an older `nuc`, against Q-1.
- **Refusing an unknown key before reading `minimum`** — the simplest parser, but an older `nuc`
  would call a newer `nuc.toml` unreadable where the cause is its own age.
- **The `toml` crate** — full TOML, but it adds the crate and its dependencies to what
  `cargo deny` and `cargo audit` have to hold (Q-3), for a subset of two keys and one kind of
  table; a richer value supersedes this ADR.
- **A verdict for the shim on the standard output, or a second call** — no new code, but the
  standard output is the findings', and git hands a hook its standard input once; the hook
  contract weighs both.
- **One exit code per cause** — callers could branch on the cause, but every new cause would
  widen the contract, and the hooks and CI only ask whether to stop.
- **JSON as the only output** — the line form is what a terminal, an editor's `file:line` jump,
  and the bash checks' own users read; JSON and SARIF stand beside it under `--format`.

## Sources / Prior art

- TOML v1.0.0 — <https://toml.io/en/v1.0.0>: the subset is valid TOML.
- git, *gitglossary*, *pathspec*, the patterns and the magic `files` takes —
  <https://git-scm.com/docs/gitglossary#Documentation/gitglossary.txt-aiddefpathspecapathspec>.
- nuc-tools#221, the derived project's finding on a timed check, with its measures.
- The exit status of `diff`, POSIX: 0 when no differences were found, 1 when differences were
  found and output, above 1 when an error occurred; `nuc` reads a finding as a difference —
  <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/diff.html>.
- GNU Coding Standards, *Formatting Error Messages*, the form `file:line: message` that editors
  parse — <https://www.gnu.org/prep/standards/html_node/Errors.html>.
- The template's `scripts/check-docs.sh` at v0.9.1 and v0.11.0, whose header maps each key to its
  check, and its `scripts/fixtures/check-docs-record.txt`, whose header says what a case expects of
  a line.
- The template's `scripts/ready-for-main.sh`, `scripts/drop-merged-branch.sh`, and
  `.agents/skills/work-tickets/claim.sh`, with the claim contract of the `work-tickets` skill,
  whose exit codes clause 8 keeps.
- `src/branch.rs`, `src/branch/`, and `src/shell/branch.rs`: the ends of a run of `nuc branch`, the
  code each maps to, and the reasons of each subcommand, as they stand on 2026-12-18.
- The template's `NUC-template-bash-moves-into-nuc`, `NUC-changes-take-three-lanes`, and
  `NUC-handoff-has-five-sections` at its main on 2026-12-27, and hivevm/nuc-tools#240.

## Consequences

- Positive: the contract names every exit code `nuc` writes, `nuc remap`'s included, and every
  table `nuc.toml` holds. A project names its lanes where it names its checks.
- Negative: `nuc remap` adds a table of codes in which 1 and 2 mean other things than for every
  other command. A caller that reads 2 as "cannot decide" misreads a remap that left references.
- Negative: a `nuc.toml` with `[lanes]` is unreadable to every `nuc` older than the release that
  reads it, as a table of a declared check was. Its `minimum` names that release.
- Negative: `nuc branch ready` now also exits 2 on a refusal of the hand-off's form that no script
  makes. A caller of the script that reads 2 as an argument or a state not decided reads a refusal
  of the form, which its key `[branch/ready:sections]` or `[branch/ready:lane]` names.

- Positive: every run that could not decide fails closed with a cause (Q-1, G-5). An older `nuc`
  meeting a newer template says it is too old. The parity harness and editors read one stable line
  form (G-6, Q-2); a finding names its cause by a word that stays, in `nuc` as in the bash, so the
  rules can be tested against the template's tables. `nuc measure` writes a figure to paste where
  a shell pipes it, and `nuc sense` a report a session reads, in the same contract of exit codes.
  The contract now says of `nuc branch` what API-branch-commands-check-the-handoff says, so no two
  ADRs in force disagree on one command. A caller of the scripts keeps its branches on 1 and 2.
- Negative / trade-offs: the rule ID stands twice on every line. Every reader of the old line,
  the parity harness and the tests among them, moves to the key in the change that adds it, and a
  script of a project that matched the end of a line sees a longer one. The reasons `nuc` names
  where the bash has none are words of its own to keep. One command has a code the others lack
  and a location that is no file, and a caller of `nuc hook` refuses every code it does not name. A
  template release that adds a key raises `minimum` with it. Callers cannot tell the causes of
  exit 2 apart without reading the message.
- Negative: exit 1 of `nuc branch` means a refusal without a finding, and exit 2 of
  `nuc branch claim` also a lost race. A caller that reads 1 as "findings" or 2 as "cannot decide"
  for every command misreads `nuc branch`. The code alone does not tell a lost claim from a run
  that cannot decide. A caller tells them apart by the standard error. The lost claim's last line
  opens with `claim:`. In every other exit 2, the first line `nuc` writes on the standard error,
  after any lines of git's, opens with `nuc:`. A session that reads exit 2 alone, as the claim
  contract of the `work-tickets` skill does, reads a usage error or a refusal of `nuc.toml` as a
  lost race too, as it reads the script's exit 2.
- Negative: a `nuc.toml` with a `[[check]]` table is unreadable to every `nuc` older than the
  release that reads it. Its `minimum` must name that release, so an older `nuc` says it is too
  old before it reads a table. A file that names a lower `minimum` refuses as unreadable.
- Positive: a declared check covers the files a pathspec names as they come and go, a sensor reads
  as a report, and a timed check gets the cores to itself without a wait of the project's own.
- Negative: a check with `alone = true` adds its own time to the gate's, since nothing runs beside
  it.
- Negative: the vector a check with `files` runs is known only when the gate runs. A step of
  `checks.yml` runs it only as `nuc gate --ci`, as SEC-gate-jobs-split-declared-checks decides.
- Follow-ups: the list of keys kept beside the contract's test holds no key of `nuc branch`, though
  the list holds those of `nuc sense`. Whether the keys `branch/<name>:<reason>` join it, and the
  test that holds the list reads them from the reasons of each subcommand, is open.

## Enforcement

Tests cited with `Verifies: API-command-line-remap-and-lanes` run `nuc` on fixture repositories and
check each clause.

- `tests/contract.rs` checks the reading of `nuc.toml`:
  - a file with an unknown key and a higher `minimum` refuses as too old;
  - an unknown key, a key set twice, and another syntax refuse as unreadable, with exit 2 and the
    install hint;
  - the `[[check]]` tables read in their order;
  - a table with a key it does not know, without `label` or `run`, or with an empty `label` or
    `run` refuses as unreadable;
  - `files`, `sensor`, and `alone` of another type, and an empty `files`, refuse as unreadable,
    naming the label and the key (clause 9);
  - a label two tables carry refuses as unreadable;
  - `nuc gate` exits 2 on a label equal to a line of the runner's list;
  - every command, `nuc check`, `nuc hook`, `nuc sense`, and `nuc upgrade` among them, refuses a
    malformed table, not `nuc gate` alone (Q-1);
  - a program or an argument SEC-gate-jobs-split-declared-checks refuses makes the file unreadable,
    with a message naming the label;
  - `minimum` or `rules` after the first table refuses as unreadable;
  - a table `[lanes]` reads its `routine` and `risky`, and a `nuc.toml` without it reads as before
    (clause 10);
  - a second table `[lanes]`, an unknown key, a key set twice, or a value of another type refuses
    as unreadable, naming the table and the key;
  - a table under a `minimum` below the first release that reads tables refuses with
    `[config/toml:unreadable]`, and an older `nuc` refuses that file with `[config/toml:old]`.
- `tests/check.rs` and the tests of the gate module check clause 9:
  - a check with `files` gets the files git lists, ignored ones left out, after its `run`, and
    runs with `run` alone where none matches;
  - a check with `sensor = true` is shown as a sensor, and its exit 1 fails the gate;
  - no other check runs while a check with `alone = true` runs, and two such checks run in the
    order of the file;
  - a table without the keys runs side by side and shows as a check, as before.
- It checks the output and the exit codes:
  - a finding is the line form, its key included, on the standard output;
  - the summary is on the standard error;
  - the exit codes are 0, 1, and 2 for a clean tree, a finding, and a refusal;
  - no command but `nuc hook` exits 3 or 4;
  - `nuc remap` exits 0, 2, and 1 where its script does, as the contract tests of
    API-remap-keeps-the-script-contract hold.
- It checks `nuc measure` and `nuc sense`:
  - `nuc measure` ends its standard output in `tokens <n>` and exits 0;
  - it exits 2 on a transcript it cannot read;
  - `nuc sense` with a name it does not know exits 2 and ends its refusal in
    `[sense/unknown:name]`;
  - a failed `--require` exits 1.
- It checks `nuc branch`:
  - a refusal of `nuc`'s own, such as an active filter, exits 2 and ends in its key
    `[branch/<name>:<reason>]` on the standard error;
  - `nuc branch claim` exits 2 where another clone claimed the ticket first, and its standard error
    names the other session;
  - a refusal of the script's, `nuc branch drop` on `main`, exits 1 with an empty standard output
    and no key;
  - a lost claim exits 2 with an empty standard output, and its one line opens with `claim:` and
    carries no key;
  - a usage error, and a directory outside a git working tree for `nuc branch ready`, exit 2, and
    their first line opens with `nuc:` and carries no `branch/` key;
  - `nuc branch claim` outside a git working tree exits 1, and its first line opens with `claim:`;
  - `nuc branch ready` on a hand-off without a section or without its lane exits 2. Its standard
    output is empty, its first line opens with `nuc:`, and it ends in `[branch/ready:sections]` or
    `[branch/ready:lane]`.
- It holds every key `nuc` can print but those of `nuc branch` to the list kept beside it, one
  `<rule ID>:<reason>` per line, as it holds the rule IDs. Of the keys of `nuc branch`, the list
  holds the two of the hand-off, `branch/ready:sections` and `branch/ready:lane`, and no other.
  It fails on a key the code names that the list lacks. It fails on a key of the list the code no
  longer names, and on a reason that is not one word of lower-case letters.
- It checks that `nuc explain branch/ready` exits 0 and that its text names both reasons of the
  refusals of the hand-off, `sections` and `lane`.
- `tests/hooks.rs` checks that `nuc hook` exits 3 or 4 only where a shim runs a check. It checks
  that a refusal of `nuc hook` names the ref it guards as its location and ends in its key.
- The contract tests of `nuc branch` assert the standard output and the exit code the scripts
  had, as API-branch-commands-check-the-handoff decides. They do not read the standard error,
  where a key would stand.
