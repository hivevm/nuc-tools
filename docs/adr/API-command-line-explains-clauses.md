# API-command-line-explains-clauses: Every `nuc` command keeps one contract for `nuc.toml` with its `[[check]]` tables and `[lanes]`, the finding line and its key, the output of `nuc measure`, `nuc sense`, `nuc branch`, and `nuc explain`, and the exit codes, and `nuc branch` ports the template's git workflow scripts without the repository's hooks

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the keys and the syntax of `nuc.toml`, the `[[check]]` tables and the table `[lanes]` among them, and how `src/config.rs` reads them, the text output of every `nuc` command, `nuc measure`'s, `nuc sense`'s, and `nuc branch`'s among them, the reason every finding carries and the list of keys kept beside its test, the keys `branch/<name>:<reason>` of the refusals of `nuc branch`, the exit codes, `nuc remap`'s among them, the names `nuc explain` takes and what it prints for a sensor and for an ADR or its clause, the field `decides` in the metadata of each rule and each sensor, and how `nuc gate` orders and shows a declared check by its keys, the subcommands `ready`, `drop`, and `claim` of `nuc branch`, their source in the shell and in the core, and the git calls through which they fetch, rebase, switch, merge, create, delete, or push a branch

## Context

`nuc` runs in the hooks and the CI of every derived project. Three things it shares with them
outlive any release:

- the `nuc.toml` the template release ships
  ([API-toml-minimum-rules-workflows](API-toml-minimum-rules-workflows.md), which leaves its format
  out of scope);
- the line a finding is printed as, which editors, scripts, and the tests read;
- the exit codes the hooks and CI branch on.

G-6 asks a finding to name a stable rule ID and `file:line`. G-5 and Q-1 ask every run that could
not decide to fail closed with a message naming how to install `nuc`. Q-6 asks that an update of
`nuc` never turn a green project red. Q-3 has `cargo deny` and `cargo audit` hold every
dependency. `nuc` adds a crate only as
[OPS-crates-pass-deny-and-audit](OPS-crates-pass-deny-and-audit.md) allows, and reads `nuc.toml`
without one. A newer template release may add a key that an older `nuc` does not know. That `nuc`
then says it is too old and does not guess. The JSON and SARIF of G-7 stand beside the text
([API-output-formats-carry-reason](API-output-formats-carry-reason.md)).

**The key.** From template release v0.9.1 on, every finding of the template's bash checks ended in a
key, `[<rule>:<reason>]`: the rule and one word for the cause, such as `[docs/adr-index:unlisted]`.
The template's fixture tables expect that key and the data a line names, never its wording. So a
test or a reader tells two causes of one rule apart without parsing a message that may change in
any release.

**The hook.** A hook tells its shim that the project's checks run now. The standard output is taken
by findings, and a hook's refusal guards a ref, not a file
([API-pre-push-names-uncommitted-paths](API-pre-push-names-uncommitted-paths.md)).

**Measures and sensors.** Each hand-off states its tokens in a Measures line, which only the
harness knows. `nuc measure` reads them from the harness's transcripts
([API-reads-outside-measure-alone](API-reads-outside-measure-alone.md)). What it writes is a figure
to paste, no finding. The hand-off's line takes `tokens <n> + <n> cached`, and a session copies the
last line as it stands (hivevm/nuc@4037415). `nuc sense <name>` runs a sensor
([API-sensors-ported-or-own](API-sensors-ported-or-own.md)). A sensor prints a report in prose,
which a session reads, also no finding. The standard output, kept for findings, needs a clause for
each.

**Declared checks.** No template release from the floor on ships a bash runner
(API-floor-at-v0-16-0). A project declares its own checks in `nuc.toml`, each a label and an
argument vector, which `nuc gate` runs after the list it carries
([SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md)). That ADR decides
what `nuc` may execute. TOML writes a list of records as an array of tables, `[[check]]`, which
reads without a crate as the two keys do. The take-ups of v0.15.0 brought three needs back. A table
took no glob, so a lint over a project's scripts fell behind a new script. A table had no kind, so
a sensor showed as a check that passed. The gate started the checks side by side, so a check timed
in milliseconds could not hold its bound while the builds ran. A derived project polled the process
table until the gate had no other child (nuc-tools#221). The maintainer decided on 2026-12-26 on
the keys `files`, `sensor`, and `alone`.

**The lanes.** The template's `NUC-changes-take-three-lanes` names the routine and the risky paths
of a project under `[lanes]` in `nuc.toml`. git refuses an empty pathspec, so an empty string in
the table would fail only once `nuc branch ready` ran. The review of hivevm/nuc-tools#249 found it.
A typo is refused where `nuc` reads the file, by every command.

**`nuc branch`.** The template shipped three scripts that change the repository rather than read
it: `scripts/ready-for-main.sh`, `scripts/drop-merged-branch.sh`, and the `work-tickets` skill's
`claim.sh`. They are the steps [NUC-main-only-via-pr](NUC-main-only-via-pr.md) decides.
[NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) lets a human instruct each of them and lets the
harness ADR grant the claim as a standing instruction.
[NUC-main-only-via-pr §4](NUC-main-only-via-pr.md) and
[NUC-main-only-via-pr §5](NUC-main-only-via-pr.md) decide what `ready` and `drop` do to `main` and
to a `feat/` branch. They are bash, and a project on macOS or Windows without bash cannot run
them. Four forces bear on a command that
writes:

- **Hooks.** A rebase, a switch, and a merge run the repository's hooks. Q-7 forbids `nuc` to run
  repository content, and SEC-git-transport-on-users-route points `core.hooksPath` at the null
  device on every call.
- **Filters.** A switch and a rebase write the working tree through the filters the configuration
  makes active. SEC-repository-commands-neutralized-in-submodules neutralizes them on a read. On a
  write, that would put other bytes into the working tree than git would.
- **Transport.** A fetch and a push reach the remote through a credential helper or an SSH command
  of the user's configuration. A neutralized helper leaves a push to a private remote without
  credentials. So SEC-git-transport-on-users-route has a clause of its own for the transport.
- **Network.** Q-11 forbids network access in checks, hooks, and take-ups. These commands are none
  of them, and each needs the remote.

The claim's push to a remote on the same machine starts `git receive-pack` in the repository it
reaches. It runs without the keys of `nuc`'s call, so that repository's hooks and configuration
run, as a server's do. Each attempt to neutralize the remote's repository from outside left another
hook or command of it running.

The template's `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes` ask
`nuc branch ready` to refuse a hand-off without its five sections, without its lane, or with a lane
below its paths. The scripts checked neither. The maintainer decided on 2026-12-27 that these
refusals exit 2 and end in a key.

A dispatcher reads the exit of a claim to learn whether another session was first. When a lost
claim and every refusal both exited 2, the template's `work-tickets` skill told them apart by the
wording (nuc-tools#236, points 7 to 9, and hivevm/nuc#184). The maintainer decided on 2026-12-26
that a lost claim exits 3. The same day they decided that `nuc branch` refuses the tree's release
before it reads `nuc.toml`. A tree below the floor is then refused by the floor, which names the
way up, not by `config/toml`.

**`nuc explain`.** It takes a rule ID or a sensor's name and prints its reason. A reader who holds
an ADR and asks which rules decide it, or one clause of it, found no answer. Issue #236, point 3,
asks for one. The maintainer decided on 2026-12-28 that each rule and each sensor names in its
metadata the ADRs it decides. On that day 17 of the 65 accepted ADRs had no numbered clauses, so
an ADR as a whole is an entry too. No test yet asks each rule to name an ADR.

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
   - The table `[lanes]` reads as clause 12 decides.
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
     its script reads none (API-remap-names-its-differences).
   - A `label` must differ from the label of every entry of the list `nuc gate` carries for the
     tree's release. Where one does not, `nuc gate` exits 2 before any check runs. `--only` selects
     a check by its label, and no label names two checks.
3. **Output:** each finding is one line
   `<file>[:<line>]: <rule ID>: <message> [<rule ID>:<reason>]` on the standard output, and
   nothing else stands there.
   - The location of a finding of `nuc hook` is the ref the hook guards, such as
     `refs/heads/main`, where it guards no file.
   - The summary, every refusal, and its message stand on the standard error.
   - The message of a refusal a newer `nuc` resolves names how to install or update it.
   - The line is omitted where the rule names none, as for a missing file.
   - `nuc gate` writes the findings of the checks it runs in-process on the standard output.
     Everything else it prints stands on the standard error, as
     [API-gate-runs-lists-per-release §4](API-gate-runs-lists-per-release.md) decides.
4. **`nuc measure`:** it writes its measures on the standard output and nothing else there.
   - By default the last line is `tokens <fresh> + <cache reads> cached`, the part of the Measures
     line to paste. A breakdown or a draft it is asked for stands before that line.
   - With `--split`, the line `tokens <fresh> + <cache reads> cached` comes right before the last
     line, and the last line is their sum, `tokens <n>`. So the sum stays available, and a caller
     of `--split` reads what it read before the default changed.
   - Its refusals go to the standard error, as every refusal does.
5. **`nuc sense`:** it writes the sensor's report on the standard output and nothing else there.
   The report of a ported sensor is byte for byte the bash's, as
   [API-sensors-ported-or-own](API-sensors-ported-or-own.md) decides. Its refusals go to the
   standard error. Each refusal of its own ends in a key `[sense/<name>:<reason>]`. A name it does
   not know ends in `[sense/unknown:name]`.
6. **The key:** every finding, of `nuc check` and of `nuc hook` alike, carries a reason. The
   reason is one word of lower-case ASCII letters. The line ends in a space and
   `[<rule ID>:<reason>]`, the key.
   - Where the bash of template release v0.11.0 names a key for the same finding, the reason is
     that key's.
   - Elsewhere `nuc` names its own reason. Such are a rule that release no longer has, a cause the
     bash keys under another rule, and every `hook/` rule.
   - The key is shown on a tree of every release `nuc` decides. It was shown also on a tree whose
     bash printed none. Every such tree is below the floor, which `nuc` refuses
     (API-floor-at-v0-16-0).
   - A key is as stable as a rule ID (G-6). A reason is added with the cause it names. It is never
     renamed, dropped, or given to another cause. A release that would do so supersedes this ADR.
7. **Exit codes:** every command exits 0 without a finding, 1 with findings, and 2 when it cannot
   decide.
   - Every cause that keeps `nuc` from deciding exits 2, one code for all of them, but where an
     exception below names another code.
   - A panic exits 101, non-zero as well.
   - `nuc hook` exits 3 and 4 where
     [API-pre-push-names-uncommitted-paths](API-pre-push-names-uncommitted-paths.md) says.
     Its `--record` exits 0 or 2.
   - `nuc branch claim` exits 3 where another session claimed the ticket first, as clause 8
     decides. No command but `nuc hook` exits 4, and none but `nuc hook` and `nuc branch claim`
     exits 3.
   - `nuc measure` exits 0 where it printed its measures and 2 where it cannot. It never exits 1,
     since it reports no finding.
   - `nuc sense` exits 0 where it printed the report, 1 where a `--require` fails, and 2 where it
     cannot decide.
   - `nuc branch` exits as clause 8 decides.
   - `nuc remap` exits as its script does, as
     [API-remap-names-its-differences](API-remap-names-its-differences.md) decides. It exits
     0 where every reference moved, and 2 where references are left for the hand. It exits 1 on a
     refusal and on a move under `--check`.
8. **`nuc branch`:** each subcommand writes on the standard output what its script prints there,
   byte for byte, and nothing else. It reports no finding.
   - Clause 11 decides what the script prints there, git's own output of a step included.
   - Its refusals go to the standard error, as every refusal does.
   - It exits 0 where it is done.
   - It exits 1 where the subcommand refuses as its script does, or a step stops. Such an exit
     carries no finding and no key. The first line `nuc` writes on the standard error, after any
     lines of git's, opens with the script's label.
   - `nuc branch ready` refuses a hand-off that lacks one of its sections, with the key
     `[branch/ready:sections]`. It refuses one that lacks its lane or names a lane below its paths,
     with the key `[branch/ready:lane]`. Both are as
     [API-ready-judges-base-and-main](API-ready-judges-base-and-main.md) decides. These refusals are
     no script's. They are refusals of `nuc`'s own during the run and exit 2, as a bullet below
     decides.
   - `nuc branch claim` exits 3 where another session claimed the ticket first, and only there.
     That exit carries no key. The last line on the standard error, the one `nuc` writes, opens
     with the label `claim:` and says that another session was first. Git's lines of a step may
     stand before it.
   - A subcommand reads its name and the README, and refuses the tree's release, before it reads
     `nuc.toml`. A tree the floor refuses is refused so whatever its `nuc.toml` holds, and the
     refusal ends in `[branch/<name>:<reason>]`. The run starts once `nuc` has then read
     `nuc.toml`.
   - Outside a git working tree, the run of `nuc branch claim` starts at once. Its core stops with
     the script's line, and it exits 1 as its script does. The first line `nuc` writes on the
     standard error opens with the label `claim:`.
   - Each refusal of `nuc`'s own during the run but a usage error exits 2. It ends in a key
     `[branch/<name>:<reason>]`. The refusal of the release ends in such a key too, though it comes
     before the run. `<name>` is the subcommand. The reason is one word of lower-case ASCII
     letters.
   - A refusal before the run exits 2 as clause 7 decides, without a `branch/` key. Such is a
     directory outside a git working tree for `drop` and `ready`. A refusal of `nuc.toml` ends in
     its key `[config/toml:<reason>]`.
   - A usage error exits 2 as clause 7 decides, without a `branch/` key, wherever it is found.
   - A standard output that cannot be written, after the run, exits 2 without a key.
   - In every exit 2, the first line `nuc` writes on the standard error, after any lines of git's,
     opens with `nuc:`. Every refusal of `nuc branch claim` exits 2, as every other command's does.
   - A reason of `nuc branch` is as stable as the reason of a finding, as clause 6 decides.
9. **The optional keys of a declared check.** A table may hold any of three keys more.
   - `files` is an array of strings that may span lines and end in a comma, with at least one
     string. Each string is a git pathspec, its magic such as `:!` included.
   - `nuc gate` expands `files` as SEC-gate-jobs-split-declared-checks decides. It appends the files
     to the vector of `run`, in the order git lists them. Where no file matches, the check runs with
     `run` alone.
   - A string of `files` is no argument of `run`. The refusal of a character a shell reads, which
     SEC-gate-jobs-split-declared-checks decides for an argument, does not read it.
   - `sensor` is `true` or `false`. A check with `sensor = true` is shown as a sensor:
     `sensor: <label>`, its first line, and how many lines follow. Its exit decides as the exit of
     any other check does.
   - `alone` is `true` or `false`. `nuc gate` starts a check with `alone = true` only after every
     other check it started has ended, and starts nothing beside it. Two such checks run one after
     the other, in the order of the file, after every other check.
   - Each key absent reads as `false`, and `files` absent as no files. A table without them runs
     as it ran before the keys.
   - A value of another type, or an empty `files`, refuses the run as unreadable. The refusal names
     the label and the key.
   - A `nuc.toml` with one of these keys must name in `minimum` at least the first release of `nuc`
     that reads it. Otherwise `nuc` refuses the run as unreadable.
10. **`nuc explain`:** it takes one name, or an ADR and a clause. It writes on the standard output
    what the name names: a reason, or the rules and sensors that decide the ADR.
    - The name is a rule ID of `nuc check`, `nuc hook`, or `nuc upgrade`, the fixups check, or the
      name of a sensor `nuc sense` knows, as `nuc sense` takes it, such as `plain-rules`. It is
      also `branch/ready`, whose text names the two reasons of the refusals of the hand-off.
    - For a sensor, the text says what the sensor reads and what it reports. It also says what its
      `--require` fails on, where the sensor takes the option.
    - **`decides`:** each rule the first item names, and each sensor, carries a field `decides` in
      its metadata. The field lists the ADRs the rule or the sensor decides.
      - Each entry is an ADR with one clause number, or an ADR as a whole. An ADR without numbered
        clauses is named as a whole.
      - An entry may name a `NUC-` ADR or an ADR of this repository.
      - Its clause numbers are those of the ADR in `docs/adr/` of this repository, which carries
        the template's release.
      - The field may be empty.
    - **An ADR:** the name may be an ADR's identifier. A clause may follow as a second argument,
      written `§4` or `4`.
      - Without a clause, it writes one line per rule whose `decides` names the ADR. The line is
        the rule ID and its keys, each `[<rule ID>:<reason>]`. Then it writes one line per sensor
        whose `decides` names the ADR, its name as `nuc sense` takes it.
      - With a clause, it writes the same lines for the entries that name that clause.
    - It exits 0 where it knows the name. It exits 2 on a name it does not know, a key among them.
      It exits 2 on an ADR no entry names, and on a clause no entry of that ADR names.
    - A sensor's name holds no `/` and no upper-case letter. A rule ID holds one `/`. An ADR's
      identifier opens with its upper-case category and holds no `/`. So no name names two.
11. **The branch commands.** `nuc branch` ports the template's three git workflow scripts as
    subcommands that change the repository as the bash does. They run no hook of the repository
    `nuc` runs in. `nuc branch ready` stops on a hand-off without its sections or its lane, where
    the bash would go on.
    - **Names:** `nuc branch ready` ports `scripts/ready-for-main.sh`. `nuc branch drop` ports
      `scripts/drop-merged-branch.sh`. `nuc branch claim <ticket> [<remote>]` ports the
      work-tickets skill's `claim.sh`.
    - **Arguments:** each subcommand takes the arguments of its script with the same meaning. It
      takes `--repo <path>` in place of `--root <dir>`, as every `nuc` command does, and refuses
      `--root`.
    - **Effect:** a run leaves the refs, `HEAD`, the index, and the working tree as the bash leaves
      them on the same repository. It leaves the remote's refs as the bash leaves them too. A step
      that stops, such as a rebase on a conflict, stops in the state the bash stops in. The
      exception is `ready` on a hand-off it refuses for its sections or its lane. It stops before
      the rebase and leaves the branch as it was, where the bash would rebase it.
    - **Output and exit:** the standard output carries what the bash prints there, byte for byte.
      The exit codes are those of the bash: 0 done, 1 refused or stopped, 2 an argument or a state
      not decided. A lost claim is an exception: it exits 3, as clause 8 decides. A refusal of
      `nuc`'s own ends in a key `[branch/<name>:<reason>]`. The two refusals of the hand-off in
      `ready` are the other exception. Each exits 2 with an empty standard output, where the bash
      would go on to the rebase. Each ends in `[branch/ready:sections]` or
      `[branch/ready:lane]`, as clause 8 decides.
    - **Hooks:** every git call runs with `core.hooksPath` at the null device, as every call of
      `nuc` does. A hook of the repository `nuc` runs in does not run, though the bash's git runs
      it. The hooks and the configuration of the repository a push reaches are the remote's. That
      holds also where it lies on the same machine: they run as they run for the bash's push.
    - **Filters:** where a filter the configuration makes active covers a path the command would
      write, `nuc` refuses before the first write, exit 2, key `[branch/<name>:filter]`.
    - **Push:** only `nuc branch claim` with a remote pushes, the one push the bash makes, with
      `--no-verify` and the lease of the bash. It adds `--no-follow-tags` and
      `--no-recurse-submodules`, which the bash does not pass: no tag and no submodule goes with
      the branch, whatever the configuration asks. `ready` and `drop` push nothing and name the
      push, as the bash does.
    - **Release:** on every tree `nuc` decides, a subcommand acts as the script of the last runner
      of v0.15.0. The key `[branch/<name>:release]` stays listed (clause 6), and no run reaches it.
12. **The table `[lanes]`.** `nuc.toml` may hold one table `[lanes]`.
    - It opens with the line `[lanes]`, with nothing but a comment after it. It stands after the
      two keys, before or after the tables of the declared checks. Its keys are the lines up to the
      next table or the end of the file.
    - It holds the keys `routine` and `risky`, each at most once, and no other. Each is an array of
      strings that may span lines and end in a comma. Each string is a git pathspec, its magic such
      as `:!` included, as for `files` in clause 9. An empty string is no pathspec, and refuses the
      run as unreadable. The refusal names the table and the key.
    - A key absent reads as no paths, and so does the table absent.
    - A second table `[lanes]`, a key it does not know, a key set twice, or a value of another type
      refuses the run as unreadable. The refusal names the table and the key.
    - A `nuc.toml` with the table must name in `minimum` at least the first release of `nuc` that
      reads it. Otherwise `nuc` refuses the run as unreadable.
    - Which lane a change takes by these paths, and at which commit `nuc` reads the table for it,
      API-ready-judges-base-and-main decides.

**Out of scope:**

- what a declared check may run and how it is spawned, which SEC-gate-jobs-split-declared-checks
  decides;
- the JSON and SARIF formats of G-7;
- options a rule may take;
- the wording of the messages, which may change in any release, but for the labels that open
  the lines of `nuc branch`, which clause 8 names;
- the wording of what `nuc explain` prints, which is prose, beyond what clause 10 decides;
- whether each rule names at least one ADR in its `decides`;
- which configuration keys a fetch and a push of `nuc branch` leave in effect for the transport,
  which [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md) decides;
- what `nuc remap` reads and rewrites, which API-remap-names-its-differences decides;
- which sections a hand-off carries and which lane a change takes, which
  API-ready-judges-base-and-main decides.

## Latitude

None.

## Alternatives considered

On `nuc.toml`:

- **Ignoring an unknown key** — forward compatible without a version bump. But a key a newer
  template adds would be dropped silently by an older `nuc`, against Q-1.
- **Refusing an unknown key before reading `minimum`** — the simplest parser. But an older `nuc`
  would call a newer `nuc.toml` unreadable where the cause is its own age.
- **The `toml` crate** — full TOML. But it adds the crate and its dependencies to what
  `cargo deny` and `cargo audit` have to hold (Q-3), for a subset of two keys and a few tables. A
  richer value supersedes this ADR.
- **Two keys and no declared check** — what the contract decided until a project could declare
  its checks. A project had nowhere to declare a check without a shell, so clause 2 was added.
- **An array of arrays, `checks = [["Build", "cargo", "build"]]`.** No table syntax to read. But
  the label hides as the first string, and a reader tells it from the program by position alone.
- **A table per label, `[check.Build]`.** One header per check. But a label becomes a bare key
  with TOML's rules for keys, and a label with a space needs quoting the subset does not read.
- **A label equal to an entry of the carried list allowed, the declared check run as well.** A
  project could shadow an entry of the template. But `--only` and the summary would name two checks
  by one label.
- **The `run` value as one string split at spaces.** Closer to the step of `checks.yml`. But the
  split is a rule a reader has to know, and the vector is what the program receives.
- **A table of two keys alone** — what the contract decided until 2026-12-26. A lint over the
  project's scripts then needs a script of its own, a sensor reads as a pass, and a timed check
  waits for the gate with a poll of the process table.
- **A glob of `nuc`'s own in `run`** — one key less. But it is a second syntax of patterns beside
  git's, and a string of `run` that is sometimes a pattern. A reader could not tell an argument
  from one.
- **A key `kind = "sensor"`** — room for more kinds later. But no other kind is asked for, and it
  is a string to spell where a boolean says it.
- **A sensor whose exit never fails the gate** — a report reads as a report. But a sensor that
  cannot run would pass, against Q-1. `--require` is how a sensor enforces.
- **A key `after = [<labels>]` for an order of checks** — more general. But it is a graph of checks
  to read and to refuse for its cycles, where the need is one check with the cores to itself.
- **No table `[lanes]`** — what the contract decided until 2026-12-27, when it refused every table
  but `[[check]]`. The template names the lanes in `nuc.toml`, so clause 12 was added.
- **The lanes as keys of their own, `routine = […]` beside `minimum`** — no table to read. But a
  key at the top would read as a setting of `nuc` and not of the review, and a later key of the
  lanes would crowd the top.
- **The lanes as `[[check]]`-like tables, one per path** — room for a reason per path. But it is a
  list of tables to read where two arrays say it.
- **A file of its own for the lanes** — no change of this contract. But it is a second file of
  `nuc`'s to find and to pin, where the template names `nuc.toml`.
- **An empty string in `[lanes]` read as a pathspec** — what clause 12 decided until the review of
  hivevm/nuc-tools#249. git then refuses the pathspec when `ready` runs, and a typo in the table
  stays unseen until the hand-off.
- **An empty string read as no path** — the key reads as if absent. But a pathspec git refuses
  would then mean something to `nuc` alone.

On the output and the key:

- **The line without a key** — what the first contract decided, accepted on 2026-11-06. Once the
  bash keyed every finding, `nuc` could not be held to the template's fixture tables by key, and a
  reader who switched from the bash lost the word that names the cause.
- **The reason alone at the end, `[<reason>]`** — no rule ID twice on a line. But its end differs
  from the bash's, so a reader or a test that looks for a line ending in `[<key>]` needs two forms.
- **The key in place of the rule ID, `<file>[:<line>]: <rule ID>:<reason>: <message>`** —
  compact. But the field changes its meaning, and every reader of the old form breaks.
- **The reason free to change, like the wording** — less to keep. But a reason is what a reader
  and a test branch on in place of the wording. It would break with a release as the wording may.
- **JSON as the only output** — the line form is what a terminal, an editor's `file:line` jump,
  and the bash checks' own users read. JSON and SARIF stand beside it under `--format`.
- **No clause for `nuc measure`** — what the contract decided before it, accepted on 2026-11-15.
  Its standard output held findings alone, so a command that reports a figure had nowhere to write
  it.
- **The figure on the standard error** — the standard output would stay the findings' alone. But
  a figure meant to be pasted or redirected belongs where a shell pipes it.
- **`nuc measure` ending in the sum `tokens <n>` by default** — what clause 4 decided until
  2026-12-26. A session copied the sum into a hand-off whose line takes the split.
- **`nuc measure` says which form the hand-off takes, and keeps the sum by default** — no output
  changes. But a session copies the last line, and a note beside it is read or skipped like the
  line.
- **The sum under an option of its own, `--sum`** — one option per form. But `--split` already
  printed the sum after the split, and a caller of it keeps its output unchanged.
- **No sum at all** — the simplest output. But a caller of `--split` that reads its last line would
  break for no gain.
- **No clause for `nuc sense`** — what the contract decided before it, accepted on 2026-11-16. Its
  standard output held findings and measures alone, so a sensor's report had nowhere to write it.
- **The exit codes of each bash sensor** — strict agreement. But some sensors exit 1 where they
  cannot read their input. `nuc sense` would then answer 1 for two causes, and a gate could not
  tell a failed `--require` from an unreadable tree.

On the exit codes:

- **The codes 0, 1, and 2 for every command, `nuc hook` included, and a file as every location**
  — the first contract of the command line, accepted on 2026-10-31. It left a hook no way to tell
  its shim that the checks run now, and gave a refusal that guards a ref no location.
- **A verdict for the shim on the standard output, or a second call** — no new code. But the
  standard output is the findings', and git hands a hook its standard input once.
- **One exit code per cause** — callers could branch on the cause. But every new cause would widen
  the contract, and the hooks and CI only ask whether to stop.
- **The exit codes of `nuc` for `nuc remap`, 2 for a refusal** — one table of codes for every
  command but the named ones. The template's `NUC-template-bash-moves-into-nuc` keeps the script's
  codes, and the skills read them.

On `nuc explain`:

- **`nuc explain` for a rule ID alone** — what the contract decided until 2026-12-26. Nothing in
  `nuc` then said what a sensor reads or reports, and no answer named the rules of an ADR.
- **`nuc explain` on a key** — copied from the output as it stands. But the reasons have no
  explanation of their own to give, and the rule's reason is what `nuc explain` gives.
- **`nuc explain sense/<name>`** — the form of a sensor's key. But a key is no name `nuc explain`
  takes, and `nuc sense` takes the name alone.
- **A sensor's reason under `nuc sense <name> --help`** — beside the sensor. But `nuc explain` is
  where a reader asks why, and two commands for one kind of answer split it.
- **The clauses read from the explain texts** — no new field. But a text cites a clause where its
  prose needs one, so the list would miss each rule whose text cites none.
- **The clauses read from the `Verifies:` markers of the tests** — they exist already. But a marker
  names the ADR a test checks, not the rule that decides it, and most name no clause.
- **The field read from `docs/adr/` at run time** — the clauses of the tree, not of one release.
  But `nuc explain` reads no tree, and a rule decides the clauses its code was written to.
- **A clause number required in every entry** — finer answers. But 17 accepted ADRs had no
  numbered clauses, and their rules could name nothing.
- **A duty for each rule to name an ADR now** — a complete map at once. But many rules have none
  yet, and the field fills as the tickets touch them.
- **`nuc explain <ADR>§4` as one argument** — one name as before. But a shell reads `§` as part of
  a word only by chance, and a second argument reads `4` and `§4` alike.

On `nuc branch`:

- **No clause for `nuc branch`** — what the contract decided before, accepted on 2026-12-13. Its
  clauses for the standard output, the key, and the exit codes then said one thing of
  `nuc branch` and the ADR of the port another.
- **The branch commands in an ADR of their own** — what the record held from 2026-12-12 to
  2026-12-27, in two earlier ADRs, both now carried by clause 11. A change of the exit of a
  lost claim had to change both ADRs, so the two became one.
- **`nuc branch claim` exits 2 outside a git working tree** — what was decided until 2026-12-22,
  as a known divergence from `claim.sh`. The claim contract read exit 2 as a lost race, so a
  session outside a repository read a race it had not lost. The core decides that directory
  instead, as the script does. `drop` and `ready` keep exit 2 there: their scripts read the
  repository they stand in, never the directory they run in.
- **Exit 2 for a lost claim, as `claim.sh` did** — what the contract decided until 2026-12-26, for
  agreement with the script. A caller that reads the code alone could not tell a lost race from a
  refusal of `nuc`'s own, and the template's dispatcher tied itself to the wording to do so.
  Template release v0.17.0 deletes `claim.sh`, so no script is left to agree with.
- **A code of its own for each refusal of `nuc branch claim`, 2 for the lost race** — what the
  template asked on nuc-tools#236. The dispatcher would read 2 as before. But a refusal of
  `nuc branch claim` would then exit otherwise than the same refusal of every other command. A
  caller that reads 2 as "cannot decide" would misread `nuc branch claim` alone. The maintainer
  chose the lost race as the one code that differs.
- **The code 4 for a lost claim** — a code no other command but `nuc hook` uses either. But 3 is
  the first code above the contract's three, and `nuc hook`'s 3 and 4 name what the shim runs, not
  a refusal. So neither code is taken by a meaning a caller of `nuc branch` reads.
- **`nuc.toml` read before the release** — what clause 8 decided until 2026-12-26. A tree below the
  floor with a `nuc.toml` this `nuc` cannot read was refused by `config/toml`, not by the floor,
  which names the way up.
- **`nuc branch ready` without the checks of the hand-off** — what the first port decided, as its
  script does. The template's `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes`
  ask `ready` to refuse such a hand-off.
- **The refusals of the hand-off with exit 1 and no key, as the refusal of a missing Measures
  line** — what the script's own check of the hand-off does. These refusals are no script's, and
  every other refusal of `nuc`'s own exits 2 and ends in a key a caller can branch on. The
  maintainer chose exit 2 and the keys on 2026-12-27.
- **Findings for the refusals of `nuc branch`** — one line form for every command. But a refusal
  of a branch names no file and no line. A finding on the standard output would also break the
  byte-for-byte agreement with the script's lines.
- **Exit 2 for every refusal of `nuc branch`, the script's included** — one code for every
  refusal. But a branch with a fixup refused by `ready` would exit otherwise than the script. A
  caller of the script that branches on 1 would read the same refusal as a run that cannot
  decide.
- **Run the repository's hooks, as the bash does** — the effect would match the bash's in every
  case. But Q-7 would need an exception for every command that writes, and a hook could then run
  whatever a branch committed. The hooks the template ships guard commits and pushes, and these
  commands make neither, apart from the claim. Its commit is written by `git commit-tree`, which
  runs no hook, and its push skips its hook in the bash too.
- **Neutralize the remote's repository too** — no hook would run on either side. A push hands the
  remote's receive-pack none of the keys of the call, so each hook and command its configuration
  names would need a key of its own. Writing into it directly instead of pushing gives up the push
  and its lease that the claim ports.
- **Write through the filters** — keeps a repository with a large-file filter working. It runs a
  command the configuration names, against SEC-repository-commands-neutralized-in-submodules. The
  refusal names the cause, and the bash stays for such a repository until a later ADR decides.
- **Top-level commands `nuc ready`, `nuc drop`, `nuc claim`** — shorter. Three commands at the top
  level crowd the usage line, and a fourth workflow step would add a fifth. One group keeps them
  together.
- **Leave the claim's push to the human** — `nuc` would push nothing at all. The claim's push is
  the one a harness ADR may grant as a standing instruction, and a dispatcher without bash could not
  claim across clones.
- **Keep the scripts as POSIX sh** — no port at all. The template owns the scripts and decides on
  its bash in `NUC-checks-run-by-nuc §6`. The port lets a project drop them once the template
  switches over, as for the checks and the sensors.

## Sources / Prior art

- TOML v1.0.0 — <https://toml.io/en/v1.0.0>: the subset is valid TOML.
- git, *gitglossary*, *pathspec*, the patterns and the magic `files` takes —
  <https://git-scm.com/docs/gitglossary#Documentation/gitglossary.txt-aiddefpathspecapathspec>.
- nuc-tools#221, the derived project's finding on a timed check, with its measures.
- The exit status of `diff`, POSIX: 0 when no differences were found, 1 when differences were
  found and output, above 1 when an error occurred. `nuc` reads a finding as a difference —
  <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/diff.html>.
- GNU Coding Standards, *Formatting Error Messages*, the form `file:line: message` that editors
  parse — <https://www.gnu.org/prep/standards/html_node/Errors.html>.
- The template's `scripts/check-docs.sh` at v0.9.1 and v0.11.0, whose header maps each key to its
  check, and its `scripts/fixtures/check-docs-record.txt`, whose header says what a case expects of
  a line.
- The template's `scripts/ready-for-main.sh`, `scripts/drop-merged-branch.sh`, and
  `.agents/skills/work-tickets/claim.sh`, with the claim contract of the `work-tickets` skill,
  whose exit codes clause 8 keeps but for the lost claim. Their self-tests,
  `scripts/test-ready-for-main.sh` and `scripts/test-drop-merged-branch.sh`.
- `src/branch.rs`, `src/branch/`, and `src/shell/branch.rs`: the ends of a run of `nuc branch`, the
  code each maps to, and the reasons of each subcommand.
- [git-rebase(1)](https://git-scm.com/docs/git-rebase): the stop on a conflict, and the hooks it
  runs.
- [git-push(1)](https://git-scm.com/docs/git-push): `--force-with-lease=<ref>:` with an empty
  expectation, and `--no-verify`.
- [githooks(5)](https://git-scm.com/docs/githooks): the hooks `rebase`, `switch`, and `merge` run.
- [gitattributes(5), *filter*](https://git-scm.com/docs/gitattributes#_filter): smudge and clean on
  checkout.
- [gitcredentials(7)](https://git-scm.com/docs/gitcredentials): the helpers a push runs.
- The template's `NUC-template-bash-moves-into-nuc`, `NUC-changes-take-three-lanes`, and
  `NUC-handoff-has-five-sections` at its main on 2026-12-27, and hivevm/nuc-tools#240.
- Issue #236, points 3 and 7 to 9, hivevm/nuc#184, and the maintainer's answers of 2026-12-26 to
  2026-12-28.
- `src/shell/mod.rs`, `src/rules/mod.rs`, and `src/sense.rs`: how `nuc explain` finds a rule or a
  sensor, and the metadata each carries.

## Consequences

- Positive: every run that could not decide fails closed with a cause (Q-1, G-5). An older `nuc`
  meeting a newer template says it is too old.
- Positive: editors and the tests read one stable line form (G-6, Q-2). A finding names its cause
  by a word that stays, so the rules can be tested against the template's tables.
- Positive: `nuc measure` writes a figure to paste where a shell pipes it, and `nuc sense` a report
  a session reads, in the same contract of exit codes.
- Positive: the contract names every exit code `nuc` writes, `nuc remap`'s included, and every
  table `nuc.toml` holds. A project names its lanes where it names its checks.
- Positive: the contract and clause 11 say of `nuc branch` what the command does, in one ADR.
- Positive: a declared check covers the files a pathspec names as they come and go, a sensor reads
  as a report, and a timed check gets the cores to itself without a wait of the project's own.
- Positive: the code alone tells a lost claim, 3, from a run that cannot decide, 2. A dispatcher
  that reads the code needs no wording.
- Positive: a tree below the floor is refused by the floor in `nuc branch`, whatever its
  `nuc.toml` holds, and the refusal names the way up.
- Positive: a reader who holds an ADR or a clause asks `nuc explain` which rules and sensors decide
  it, and gets their keys (G-6). `nuc explain` answers for each sensor, so a session needs no source
  to learn what one reads.
- Positive: a project runs the integration steps and the claim without bash (Q-4).
- Positive: Q-7 holds for every command, the writing ones included, but for the hooks of the remote
  that the claim pushes to, which Q-7 excepts.
- Negative: the rule ID stands twice on every line, and a script of a project that matched the end
  of a line sees a longer one. The reasons `nuc` names where the bash had none are words of its own
  to keep.
- Negative: `nuc hook` has a code the others lack and a location that is no file, and a caller of
  `nuc hook` refuses every code it does not name. Callers cannot tell the causes of exit 2 apart
  without reading the message.
- Negative: a template release that adds a key raises `minimum` with it. A `nuc.toml` with a
  `[[check]]` table, one of the optional keys, or `[lanes]` is unreadable to every `nuc` older than
  the release that reads it. A file that names a lower `minimum` refuses as unreadable.
- Negative: `nuc remap` adds a table of codes in which 1 and 2 mean other things than for every
  other command. A caller that reads 2 as "cannot decide" misreads a remap that left references.
- Negative: exit 1 of `nuc branch` means a refusal without a finding. A caller that reads 1 as
  "findings" for every command misreads `nuc branch`.
- Negative: `nuc branch ready` also exits 2 on a refusal of the hand-off's form that no script
  makes. A caller of the script that reads 2 as an argument or a state not decided reads a refusal
  of the form, which its key `[branch/ready:sections]` or `[branch/ready:lane]` names.
- Negative: a dispatcher that read exit 2 as a lost race, as the template's did with `claim.sh`,
  reads every lost race as a refusal. The template's dispatcher reads 3 from its first release
  whose `minimum` names a `nuc` that exits 3. `nuc hook` and `nuc branch claim` share the code 3,
  each for its own meaning.
- Negative: `--split` prints the default and the sum after it, so the option's name says less
  than its effect.
- Negative: a check with `alone = true` adds its own time to the gate's, since nothing runs beside
  it. The vector a check with `files` runs is known only when the gate runs, so a step of
  `checks.yml` runs it only as `nuc gate --ci`, as SEC-gate-jobs-split-declared-checks decides.
- Negative: every rule's metadata gains a field to keep. A clause that moves in a template release
  moves each entry that names it, and the test fails until it does. An ADR no entry names yet exits
  2, though a rule may decide it.
- Negative: a hook of the project's own that runs on a rebase, a switch, or a merge does not run
  under `nuc`. A repository with an active filter keeps the bash for these steps.
- Negative: `nuc` writes to the repository and, for the claim, to a remote. A defect costs a state,
  not a report. Each contract test runs on a fixture repository with a local bare remote, never on
  the network.
- Follow-ups: the list of keys kept beside the contract's test holds no key of `nuc branch` but the
  two of the hand-off, though it holds those of `nuc sense`. Whether the other keys
  `branch/<name>:<reason>` join it, read from the reasons of each subcommand, is open.

## Enforcement

Tests cited with `Verifies: API-command-line-explains-clauses` run `nuc` on fixture repositories
and check each clause. Most stand in `tests/contract.rs`; the reading of `nuc.toml` also in
`src/config.rs`, `nuc measure` in `tests/measure.rs`, `nuc hook` in `tests/hooks.rs`, and
clause 9 also in `src/gate.rs`.

- They check the reading of `nuc.toml`:
  - a file with an unknown key and a higher `minimum` refuses as too old;
  - an unknown key, a key set twice, and another syntax refuse as unreadable, with exit 2 and the
    install hint;
  - the `[[check]]` tables read in their order;
  - a table with a key it does not know, without `label` or `run`, or with an empty `label` or
    `run` refuses as unreadable;
  - `files`, `sensor`, and `alone` of another type, and an empty `files`, refuse as unreadable,
    naming the label and the key (clause 9);
  - a label two tables carry refuses as unreadable;
  - `nuc gate` exits 2 on a label equal to an entry of the list it carries;
  - every command, `nuc check`, `nuc hook`, `nuc sense`, and `nuc upgrade` among them, refuses a
    malformed table, not `nuc gate` alone (Q-1);
  - a program or an argument SEC-gate-jobs-split-declared-checks refuses makes the file unreadable,
    with a message naming the label;
  - `minimum` or `rules` after the first table refuses as unreadable;
  - a table under a `minimum` below the first release that reads tables refuses with
    `[config/toml:unreadable]`, and an older `nuc` refuses that file with `[config/toml:old]`;
  - a table `[lanes]` reads its `routine` and `risky`, and a `nuc.toml` without it reads as before
    (clause 12);
  - a second table `[lanes]`, an unknown key, a key set twice, or a value of another type refuses
    as unreadable, naming the table and the key;
  - an empty string in `routine` or `risky` refuses as unreadable too.
- They check clause 9 through `nuc gate`:
  - a check with `files` gets the files git lists, ignored ones left out, after its `run`, and
    runs with `run` alone where none matches;
  - a check with `sensor = true` is shown as a sensor, and its exit 1 fails the gate;
  - no other check runs while a check with `alone = true` runs, and two such checks run in the
    order of the file;
  - a table without the keys runs side by side and shows as a check, as before.
- They check the output and the exit codes:
  - a finding is the line form, its key included, on the standard output;
  - the summary is on the standard error;
  - the exit codes are 0, 1, and 2 for a clean tree, a finding, and a refusal;
  - no command but `nuc hook` exits 4, and none but `nuc hook` and `nuc branch claim` exits 3,
    the latter on a lost claim alone;
  - `nuc remap` exits 0, 2, and 1 where its script does, as the contract tests of
    API-remap-names-its-differences hold.
- They check `nuc measure` and `nuc sense`:
  - `nuc measure` ends its standard output in `tokens <n> + <n> cached` and exits 0;
  - `nuc measure --split` ends it in that line and then `tokens <n>`, their sum;
  - it exits 2 on a transcript it cannot read;
  - `nuc sense` with a name it does not know exits 2 and ends its refusal in
    `[sense/unknown:name]`;
  - a failed `--require` exits 1.
- They check `nuc branch`:
  - a refusal of `nuc`'s own, such as an active filter, exits 2 and ends in its key
    `[branch/<name>:<reason>]` on the standard error;
  - `nuc branch claim` exits 3 where another clone claimed the ticket first, and its standard error
    names the other session;
  - `nuc branch claim` exits 2 on each refusal of its own, a usage error, no committer, and a
    missing `nuc.toml` among them;
  - each subcommand refuses a tree below the floor with its `branch/` key, whatever its `nuc.toml`
    holds, an unreadable one included;
  - a refusal of the script's, `nuc branch drop` on `main`, exits 1 with an empty standard output
    and no key;
  - a lost claim exits 3 with an empty standard output, and its one line opens with `claim:` and
    carries no key;
  - a usage error, and a directory outside a git working tree for `nuc branch ready`, exit 2, and
    their first line opens with `nuc:` and carries no `branch/` key;
  - `nuc branch claim` outside a git working tree exits 1, and its first line opens with `claim:`;
  - `nuc branch ready` on a hand-off without a section or without its lane exits 2. Its standard
    output is empty, its first line opens with `nuc:`, and it ends in `[branch/ready:sections]` or
    `[branch/ready:lane]`.
- They hold every key `nuc` can print but those of `nuc branch` to the list kept beside them, one
  `<rule ID>:<reason>` per line, as they hold the rule IDs. Of the keys of `nuc branch`, the list
  holds the two of the hand-off, `branch/ready:sections` and `branch/ready:lane`, and no other.
  They fail on a key the code names that the list lacks. They fail on a key of the list the code no
  longer names, and on a reason that is not one word of lower-case letters.
- They check `nuc explain`: each sensor `nuc sense` ports has a text, `nuc explain <sensor>` exits
  0, and a name it does not know, a key among them, exits 2. `nuc explain branch/ready` exits 0,
  and its text names both reasons of the refusals of the hand-off, `sections` and `lane`.
- `tests/contract.rs` checks the field `decides` of clause 10:
  - every ADR an entry names has a file in `docs/adr/`, and its status is accepted;
  - every clause an entry names is a numbered clause of that ADR's Decision;
  - every `<ADR> §n` a rule's or a sensor's explain text cites is an entry of its `decides`;
  - `nuc explain NUC-main-only-via-pr §4` and `nuc explain NUC-main-only-via-pr 4` list the same
    lines, each a rule of that clause with its keys, and exit 0;
  - an ADR no entry names, and a clause no entry of that ADR names, exit 2.
- `tests/hooks.rs` checks that `nuc hook` exits 3 or 4 only where a shim runs a check. It checks
  that a refusal of `nuc hook` names the ref it guards as its location and ends in its key.
- The contract tests of `nuc branch` assert the standard output and the exit code that clause 11
  decides. Each matches the scripts', but the exit of a lost claim. The tests do not read the
  standard error for it, where a key would stand. They also check clause 11:
  - each subcommand with `--root` exits 2;
  - a hook in the repository's hooks directory writes a canary, and `ready`, `drop`, and `claim`
    leave the canary uncreated;
  - an active filter covers a path the switch of `drop` would write. `drop` exits 2 with the key
    `[branch/drop:filter]` and leaves `HEAD` and the working tree as they were.
