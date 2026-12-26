# Architecture — nuc-tools

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-22, due after 50 changes. The number is this project's to set
> ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

What sits outside the system and what crosses its boundary. A diagram earns its place here more
than anywhere else, and none beats one that has stopped being true.

`nuc` runs in a working tree of a derived project, from a human's shell, a reference shim git
runs as a hook, or CI. What crosses its boundary:

- **In:** the command line; the files of the working tree, each resolved inside it; what git answers
  about the tree, git run as a process; for `nuc hook`, the arguments and the standard input git
  hands a hook, the `GIT_DIR` it sets, the run `NUC_HOOK_RUN` the `pre-push` shim names, and the
  three sides git hands the merge driver; for `nuc measure`, the transcripts of a harness in its
  directory outside the repository; for `nuc upgrade`, the template's release tags a
  maintainer fetched into `refs/template/`; for `nuc branch`, the refs and objects its fetch brings
  from the remote `origin`, or from the remote the claim names; and for `nuc gate`, the range
  `--ci` hands it, `nuc.toml` with its declared checks, `checks.yml`, the README's release, the
  list of `scripts/check-all.sh` or the one `nuc` carries, `NUC_GATE_JOBS`, `NUC_GATE_LOCK` and
  `NUC_GATE_LOCK_HOLDER` for its lock, the commits and changed paths of the range, and the output
  and exit code of each script it runs as bash and of each declared program. The tree, the tags,
  the fetched refs, and the transcripts are untrusted input.
- **Out:** the findings on the standard output, or the measures of `nuc measure`; the summary,
  the notices of a hook, and every refusal on the standard error; and the exit code. `nuc check`
  and `nuc measure` write no file and keep no state; `nuc hook pre-push` keeps the record of green
  trees in the git directory, and the merge driver writes the merged index over ours, after git
  merged the prose in a scratch directory it makes fresh in the git directory and removes. `nuc
  gate` writes its lock alone, in the common git directory, or where `NUC_GATE_LOCK` names. `nuc
  upgrade` writes and deletes files of the working tree, and nothing else: no index, no ref, no
  commit. `nuc branch` prints on the standard output what the script it ports prints there, and
  changes the refs, `HEAD`, the index, and the working tree as that script does; its fetch writes
  the remote-tracking refs. Only `nuc branch claim` with a remote pushes: a commit of its own that
  creates the ticket's branch there and nothing else.
- **Beside it:** the template's bash scripts and hooks, the oracle the parity harness compares
  `nuc` with, on a corpus of repositories fetched from GitHub; the reference shims, which have `nuc
  gate` run the project's checks where `nuc hook` answers that they run; the release workflow, which
  publishes the binaries the Action installs; the remote `origin` that `nuc branch` fetches
  from, and the remote a claim pushes to; and `hivevm/features`, which is to take each release
  into a Dev Container Feature under `ghcr.io/hivevm/features`, by its own record, and to which
  nothing here writes.

The host crosses the boundary through its adapter alone: what the host reads and the scripts
that call it, on GitHub under `.github/`. The core of the template, its checks, the git hooks, and
the scripts of the skills with their library, needs git and bash alone
([NUC-host-is-an-adapter](adr/NUC-host-is-an-adapter.md)). Its hooks hand their work to `nuc`
where it is installed ([NUC-hooks-run-nuc](adr/NUC-hooks-run-nuc.md)).

## Building blocks

The parts the system is made of, each with one responsibility, named in the vocabulary of
[`GLOSSARY.md`](GLOSSARY.md). One level deep, deeper only where the size of a part earns it. The
golden path and the test pattern an agent copies from are named here.

- **Rules** — one module each under `src/rules/`, a pure function from the inputs the shell read to
  an outcome: the findings of `src/finding.rs`, a refusal of its own where it cannot decide the tree
  as its bash check would, and notes for the summary. Each has one rule ID, the reason `nuc explain`
  gives, and the inputs it reads; the list of every rule is `rules::ALL`. A rule reads no file and
  runs no process
  ([ARCH-rules-hooks-plans-with-findings](adr/ARCH-rules-hooks-plans-with-findings.md)). The rules
  of the decision record share one reading of it in `src/adr.rs` with the sensors binding-adrs,
  plain-rules, and review-binding. The rules of Markdown share one reading of its links and of its
  fenced code in `src/markdown.rs`, the fences with the sections of an ADR and the plain-rules
  sensor too. Both stand outside `src/rules/`, the way the bash's `scripts/lib/adr.sh` and awk
  passes read them. The byte-level readings of the bash's tools, lines as awk, `read`, and `sed`
  split them, POSIX space and the bytes without it, the first word `read` splits off, awk's numbers,
  exact up to 2^53, the new side of git's hunk headers, bash's arithmetic on digits, and the words
  `wc -w` and the budget check count, are in `src/bash.rs`, and the structural test holds that the
  names it lists stand nowhere else. The rules of the area `traceability` share one reading of the
  criteria of the specification and of the identifiers the `Verifies:` markers cite in
  `src/traceability.rs`, beside `src/adr.rs`, so that no rule module calls another. The shell
  matches path patterns as bash's pathname expansion does through `src/glob.rs`. A rule whose check
  has not changed after v0.14.2, the earliest release `nuc` decides, checks each release alike and
  reads none (API-releases-nuc-knows). At v0.14.4 `docs/adr-refs` and `traceability/citations`
  changed, and at v0.14.5 and v0.15.0 `github/check-lists`; each reads the release. A tree without
  `scripts/check-all.sh` that names v0.15.0 or later, or `unreleased`, is held to the list `nuc`
  carries, as `gate::lists::held_to` decides and `Inputs::held_to_list` hands the rules:
  `docs/check-lists`, `github/check-lists`, the budget rules, and `traceability/coverage` read what
  takes the scripts' place there, and `budget/size` counts only the base where `TEMPLATE-SETUP.md`
  is gone, by `budget::is_base_item`
  ([API-rules-read-list-without-scripts](adr/API-rules-read-list-without-scripts.md)). `nuc gate`
  takes its list by the same reading, and so do the sensors rule-load and review-binding and `nuc
  upgrade`. A later release at which a check changes is a constant beside `rules::RELEASES`, named
  for what changed there; the rule reads the release the tree carries and checks as that release
  does, and its row in `tests/parity/releases.tsv` names the release. The three rules the numbered
  record retired, `docs/adr-numbering`, `docs/inherited-adrs`, and `docs/no-draft-on-main`, read
  nothing and report nothing; their IDs stay known, since a `nuc.toml` may still list them
  (API-toml-rules-and-hooks). The releases the rules check by stand in `src/rules/mod.rs`,
  `rules::RELEASES`. No hook reads the release (API-hook-fixups-v0-14-2). Where a command places a
  tree is decided once, in `src/placement.rs`, from the form of its README as
  `docs_template_release::carried` reads it: at a release, before the earliest, `unreleased`, no
  line, a tag past the range of a version, no README, or one that cannot be read.
  `placement::checked_as` places it for `nuc check`, or says why nowhere; `placement::acted_as` for
  a sensor and a subcommand of `nuc branch`. A hook places a tree only without a runner, where
  `gate::lists::ships_runner` asks whether its release ships one. `nuc gate` asks the same functions
  and restates none. The releases `nuc` knows stand in one constant, `placement::KNOWN`, and
  `tests/releases.rs` holds every other list of them to it: the blob lists, the lists `nuc` carries,
  the copies of the fixture tables, and `rules::RELEASES`. It holds the one set
  `traceability_coverage::CITED_BY_NUC` to the markers of the tests. One function,
  `placement::compared`, names the release a tree is compared at, the latest known at or before its
  own: `nuc check` for the release it hands the rules, the catalogue of the gate and of rule-load
  through `Catalogue::compared`, and the hooks through `gate::lists`. The rules of
  `scripts/check-hooks.sh`, `hooks/pin` and `hooks/toml`, share one reading of the blob list of the
  hooks in `src/pin.rs`, beside `pinned_files` of the template's `pin.sh`. The rules of
  `scripts/check-budget.sh`, `budget/list` and `budget/size`, share one reading of the list
  `scripts/budget.txt`, or `docs/budget.txt` (`budget::MOVED_LIST`) on a tree held to the list, and
  of the words of the rule text in `src/budget.rs`. The rules of the GitHub adapter's check,
  `github/check-lists`, `github/template-identity`, and `github/opens-no-issue`, read the GitHub
  side of what the documentation rules `docs/check-lists`, `docs/template-identity`, and
  `docs/opens-no-issue` read, and share each reading with its documentation rule beside them, so
  that no rule module calls another: the check lists, the one walk of a workflow's jobs, which hands
  each rule the scripts of the steps before the first job apart and each job, its matrix, and its
  steps' scripts, a host's among them, the runner's lines, and the required checks in
  `src/check_lists.rs`, while each rule decides only which findings, from which release. From
  v0.15.0, `github/check-lists` walks a workflow once more in its own `read_from_v0_15_0`, over the
  readers `src/check_lists.rs` makes public. On a tree held to the list, it takes the workflows that
  are no gate from `not_gates` of `nuc.toml`, which `src/config.rs` reads, and checks each entry as
  `check_lists::not_gate` checks a runner's line
  ([API-toml-names-no-gate-workflows](adr/API-toml-names-no-gate-workflows.md)). It holds each
  script such a workflow runs to a `run` of a `[[check]]` table, or to an entry of the list by the
  scripts `gate::PORTED` maps to its port
  ([API-not-gates-scripts-held](adr/API-not-gates-scripts-held.md)); the code owners and
  the issue template of findings in `src/identity.rs`; and the forms of a command that opens an
  issue in `src/issue.rs`, beside the template's `issue.sh`. The rules `docs/check-lists` and
  `github/check-lists` share with `nuc gate` the reading of which scripts of a host's subdirectory
  of `scripts/` the runner finds, by their names and a sensor's header, in `src/host.rs`, beside
  `host_scripts` of the template's `host.sh`. The rules `traceability/sensor-tests` and `shell/mode`
  share there its `held_script`, which scripts of `scripts/` and of a host's subdirectory the
  template's rules hold alike. `src/host.rs` owns the directory `scripts/host/`, the host and the
  name of a path in it, and the kind of a script by the name of its file, self-test, check, or
  sensor; the rules, the gate, and the shell ask it. The `Tree` lists the hosts' subdirectories in
  two functions, since the bash lists them two ways: `host_dirs_globbed` by the glob of
  `host_scripts`, links followed, and `host_dirs_found` as `find` reaches them for
  `docs/check-tables`, no link followed. `hooks/toml` takes `nuc.toml` as `src/config.rs` read it
  for the run, not as the bash's subset: no `nuc.toml`, a file `nuc` cannot read, one without a
  minimum, a minimum above the running `nuc`, or an unknown rule ID ends the run before it. The blob
  of a hook is git's, `git hash-object` as the bash runs it. A hook whose attributes name a filter
  is not decided, since git would run the filter's driver (Q-7); so is a file `docs/base-blobs`
  hashes under an active filter, the `NUC-` files of the record, tracked or not, and `AGENTS.md`
  ([SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md)).
  The rules of `scripts/check-devcontainer.sh`, one per rule ID of its keys under `devcontainer/`,
  share one reading of the Dev Container's files in `src/devcontainer.rs`: text without its
  full-line `//` comments, the Features by the depth of the braces, and the value of a top-level key
  up to the next one, as the bash's awk reads them, never as JSON. A file that is no object of JSON,
  by its strings and brackets alone, is a finding of its own, and no rule reads it. A file of the
  Dev Container with a NUL byte is not decided. `rules::OWN` holds the two rules of `nuc`'s own,
  which port no bash check and so have no row in `tests/parity/releases.tsv`. `comments/width`
  holds a comment line of code to the width of `docs/prose-width`, reusing its reading of a line
  that cannot break; the list of v0.15.0 runs it in an entry of its own, which the parity harness
  compares with no line of the runner. `checks/declared` holds
  each check `nuc.toml` declares to the `run` key of a step of `checks.yml`, one line of the same
  words, read by the columns of the lines: a job's `steps:`, the items at the column of its first,
  and their own keys, every deeper line skipped; a step whose shell or directory a key of its own, a
  job's `defaults:` or Windows `runs-on:`, or the workflow's `defaults:` may set matches nothing,
  and a `runs-on:` whose value stands on deeper lines, which is not read, counts as Windows. One
  step `nuc gate --ci` with three quoted variables counts for every declared check, but where it or
  its job has an `if:` or a `continue-on-error:`, or its job a `needs:`
  ([SEC-gate-executes-declared-checks](adr/SEC-gate-executes-declared-checks.md)). `nuc gate`
  decides the same through `checks_declared::unmatched`, which `gate::declared` calls before a
  declared check runs
  ([SEC-gate-executes-declared-checks §8](adr/SEC-gate-executes-declared-checks.md)).
  `src/adr.rs` reads the record named by category, for the rules of the record and of
  `traceability/`, `docs/prose-width`, and the shell for their inputs. `docs/adr-identifiers` reads
  the numbered names only to refuse a numbered file. `tests/parity/releases.tsv` names the releases
  after v0.14.2 at which each rule's check changed, which the parity harness holds to the template's
  trees and `tests/releases.rs` holds the rules to; a rule that checks some or every release alike
  although its bash changed gives its reason there, after a field that names the releases the reason
  covers, or `-` for all. The same test holds the unit tests of each rule and sensor to the releases
  its row says it changed at and no reason covers, the template release just before each, and then
  v0.14.2; a module without a row, as a rule of `nuc`'s own, to none. It reads a release where a
  test passes it to a parameter of a function, closure, or method that takes one, or gives it for a
  field or a binding named `release`, directly or through a variable, and no other version. The row
  of a check the template dropped before v0.14.2, as those of the three retired rules, reads `gone`:
  the harness compares nothing for it and fails a template tree of the corpus that still has its
  function.
- **Configuration** — `config` reads `nuc.toml` and selects the rules it turns on, or says why `nuc`
  refuses: missing, unreadable, a minimum above the running version, an unknown rule ID
  ([API-toml-rules-and-hooks](adr/API-toml-rules-and-hooks.md)), each refusal
  ending in its key `[config/toml:<reason>]`
  ([API-toml-refusals-keyed](adr/API-toml-refusals-keyed.md)). It holds the
  one answer to which IDs `nuc.toml` may name, those of `rules::ALL` and of `hook::ALL`, and the
  reason `nuc explain` gives for each, so `nuc check`, `nuc hook`, and `nuc explain` ask it alike.
  The rules of `upgrade::ALL`, which no `nuc.toml` names, `nuc explain` finds in `src/upgrade.rs`,
  and the finding `history/fixups` of `nuc gate --ci` in `src/gate.rs`, where `config` knows none.
- **Formats** — `src/format.rs` turns what a run of `nuc check` decided into its standard output:
  the lines of API-command-line-and-check-keys, one JSON document, or one SARIF 2.1.0 log, without
  a crate and byte for byte the same for the same findings
  ([API-output-formats-carry-reason](adr/API-output-formats-carry-reason.md)).
- **Hooks** — `src/hook.rs` decides what each git hook of the template decides, from the git state
  the shell reads in `shell::hook`, which finds each hook in its one table `HOOKS`, and holds the
  `hook/` rules, `hook::ALL`, which `nuc check` knows and runs never. The reference shims under
  `shims/`, in POSIX sh, hand each hook to `nuc hook <name>` and have `nuc gate` run the hook's
  check where it answers 3, `--changed` for the list or `--only "Documentation consistency"
  --verbose` for the documentation check, and that check where `pre-commit` answers 4; `nuc hook`
  answers that the documentation check runs only where `hook::lists_docs` finds the label on a line
  of the runner's list, which `shell::hook` reads through the `Tree`. Without a runner, on a tree
  with a `nuc.toml`, each hook decides through `hook::runnerless`: only a pass is decided again as
  though every check were there, and that check is answered but where `gate::lists::ships_runner`
  finds that the README names a release `nuc` knows to ship one
  ([API-hook-checks-without-runner](adr/API-hook-checks-without-runner.md)); `shell::hook` reads the
  README for that alone, and only where the check would run. Without `nuc` a shim decides in sh,
  with git alone: it refuses what would change `main`, passes the rest with a warning, and runs no
  check. Each refusal and each warning of a shim's own ends in its key,
  `shim/<hook>` or the `hook/` rule of a red check
  ([API-hook-checks-without-runner](adr/API-hook-checks-without-runner.md)). The rules of
  `hook::ALL`
  decide every release alike and read none, a tree of a release before `rules::EARLIEST` included,
  but for that case without a runner. `hook/push-fixups` refuses on every tree where it is on, and
  reads no README;
  `hook::pre_push` decides the refs it judges from the values the shell reads, and the rule shares
  `branch::ready::is_fixup` with `nuc branch ready` and `gate::fixups`
  ([API-hook-fixups-v0-14-2](adr/API-hook-fixups-v0-14-2.md)). A hook's
  function returns an answer, not a rule's outcome
  ([ARCH-rules-hooks-plans-with-findings](adr/ARCH-rules-hooks-plans-with-findings.md)).
  `pre-commit`, `pre-merge-commit`, `pre-push`, `reference-transaction`, and the merge driver of the
  ADR index are ported; `tests/bench/hook-latency.sh` measures `reference-transaction` against Q-5
  in `benchmark.yml`, on a schedule, never as a gate.
- **Shell** — `src/shell/` reads the command line and the repository, runs git under a cleared
  environment in `shell::git`, calls the rules, writes the findings in the format `src/format.rs`
  builds, and sets the exit code. Every call opens with `--no-lazy-fetch` where git knows it, from
  2.45.0 on, and an older git runs only on a repository that names no promisor remote; every call
  also turns off each hook the configuration defines by `hook.<name>.command`, which a git from
  2.54.0 on runs whatever `core.hooksPath` says (Q-7);
  `git::blob_at` reads a blob at a revision, telling a path the commit lacks from an object a
  partial clone lacks, which is not decided
  ([SEC-git-transport-on-users-route](adr/SEC-git-transport-on-users-route.md)); and
  `git::diff` starts every diff, `diff-tree`, and `log -G` with `--no-ext-diff` and
  `--no-textconv`
  ([SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md));
  and `git::environment_driver` reads, once a run, whether the caller's environment names a filter,
  a diff driver, or an external diff that the cleared git does not see: `nuc check` and every
  sensor are then not decided, and `nuc hook pre-push` runs the checks.
  Its `Tree`, in `shell::tree`, reads every file and lists every directory the rules need, each
  resolved through one function that refuses a path outside the repository, and refuses as well, as
  not decided, one the bash would read differently from its bytes alone. `shell::hook` reads
  `nuc.toml` and the README through the `Tree` as well; the two files of the green-tree record and
  the sides of a merge, at the paths git gives, it reads in the two functions
  `tests/functional_core.guarded` names for them. It writes, renames, creates, and removes only in
  the functions `tests/functional_core.writers` names, each inside the repository or its git
  directory (Q-8); `git merge-file` writes ours for the merge driver.
- **Measure** — `src/measure.rs` counts the tokens of `nuc measure` from the requests an adapter per
  harness reads out of its transcripts, `src/measure/claude_code.rs` the one for Claude Code, each
  request once at the largest usage its lines report, selected by branch and time, and breaks them
  down by session, subagent, tool, and skill, or drafts a template finding that names no session,
  subagent, branch, skill, path, or MCP server; its counting knows no harness, which `Harness` hands
  to the adapter, and it reads nothing. `shell::measure` finds the harness's directory and reads its
  transcripts in the two functions `tests/functional_core.guarded` names for it, outside the
  repository, following no symbolic link. `shell::sense` reads the one hand-off `nuc sense
  review-binding` is given outside the repository, in a third function that list names
  ([API-reads-outside-measure-alone](adr/API-reads-outside-measure-alone.md)).
- **Sensors** — `src/sense.rs` lists the sensors of the template `nuc sense` ports, `sense::ALL`,
  the GitHub adapter's `scripts/host/github/sensor-action-refs.sh` among them as action-refs,
  each a module beside it, as `src/sense/revision_due.rs`: a function to the report the bash sensor
  of the tree's release writes on the standard output, byte for byte, or a refusal keyed
  `sense/<name>:<reason>`. Six of them take only the values the shell gathered: binding-adrs
  takes the file and the diff of each path `binding_adrs::checked_paths` names, and the file of
  each ADR `binding_adrs::superseded` names, which the shell reads before the report; rule-load
  takes the text of `AGENTS.md`, the report of the port of binding-adrs, and the skills.
  review-binding asks git through a trait, below, since each of its questions depends on the
  answer before, and so does plain-rules through `plain_rules::History` for the history of a
  project ADR, which its bash reads commit by commit until one has the ADR proposed, and
  revision-due through `revision_due::History` for the history of the closed specs, which its bash
  reads spec by spec, each read named by the answer before, and work-measures and release-notes
  through `work_measures::History` and `release_notes::History`, which extend `change::Merges`,
  since they find the hand-off commit of each merge's branch commit by commit; their cores read no
  file and run no process. `shell::sense` answers each of these traits with one adapter,
  `SensorGit`. It holds the tree and the name of the sensor it refuses for, and the inputs only
  some sensors need: the change for plain-rules and the hand-off for review-binding. It keeps one
  helper for each way a bash sensor reads git's exit: refused on any exit but 0; read by the exit
  alone; its output read where git exits 0, none on any other exit; its output read whatever git
  exits with, refused where git failed after it wrote; and `merge-base` read as none where it
  exits 1 without output, refused on any other failure. The *Core* of
  [API-sensors-ported-to-the-list](adr/API-sensors-ported-to-the-list.md) allows that
  where gathering up front would read more than the bash and no value of the core can tell the shell
  what to read; `tests/functional_core.rs` holds that only the shell implements a trait of the
  sensors' core. The sensors that read a change share one resolution of it, as the bash's share
  `resolve_change`: `src/sense/change.rs` reads the base and the head they
  were given, and `resolve_change` in `shell::sense` asks git for the commits; a change without a
  head ends in the working tree, its untracked files included. Their diffs against the working tree
  run with every filter driver of the repository neutralized and look into no submodule's working
  tree (Q-7,
  [SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md)).
  Where that could change what they report, they refuse: plain-rules a file of rules under a filter
  and a rename a filter could pair otherwise, binding-adrs a path under a filter whose stat differs
  from the index or that is racily clean, its modification time no older than the index's in whole
  seconds, in the repository or in a submodule checked out, whose status git asks with every filter
  of each neutralized. A path whose hunks decide a report and that the
  bash's git reads through a textconv driver or a diff command the configuration sets, or through
  `diff.external`, is refused as well: in tests-kept every path its diff does not leave out, in
  plain-rules a file of rules and the path it was renamed from, in binding-adrs a path named with
  checks, and in revision-due the overview under a textconv driver, the one driver its `log -G`
  runs. A submodule the change moves where `diff.submodule` reads `diff` or `log` is refused in
  tests-kept and, where checks name it, in binding-adrs.
  review-binding asks git what each answer leads it to, as its bash does, so its core asks through
  the trait `review_binding::Repo`, which `shell::sense` answers with git; its diffs compare commits
  and read no working tree, and its hand-off is a file named from where `nuc` runs. One named in the
  repository, or by way of a link the repository carries, is read through the tree, which refuses a
  link that leads outside; one named elsewhere is read where it lies. The hand-off is a commit,
  and no file is read: `change::handoff` asks for the merge base and the commits of
  the range through the trait `change::Merges`, which `review_binding::Repo` extends, and
  `change::find_handoff` finds the hand-off by its trailers through `change::Log`, which `Merges`
  extends and which asks `git log` commit by commit, as `find_handoff` of the template's
  `scripts/lib/git.sh` does. `change::merge_name` names a merge as `merge_name` does, and
  `change::merged_handoff` finds the hand-off commit of the branch a merge merged, for
  work-measures and release-notes. `shell::sense` reads `nuc.toml` as
  `nuc check` does, the README's release line, the files of the tree, and git as the bash asks it,
  and writes the report. A tree before `rules::EARLIEST`, the earliest release `nuc` decides, is not
  decided; every sensor reports alike from it on
  ([API-releases-nuc-knows](adr/API-releases-nuc-knows.md)). For rule-load,
  `rule_load::report` takes the report of `nuc`'s port of binding-adrs as a value, and the shell
  runs no script of the tree. It exits 2 where the port refuses, and where the tree's binding ADRs
  sensor or a library of it is not the template's by the blobs of `catalogue::TEMPLATE`, which it
  asks as `nuc gate` does and through no function of the gate
  ([API-sensors-ported-to-the-list](adr/API-sensors-ported-to-the-list.md)). On a tree that names
  v0.15.0
  or later, `rule_load::compares_no_blob` holds, and it compares none
  ([API-sensors-ported-to-the-list](adr/API-sensors-ported-to-the-list.md)). The
  template's sensors that need a process other than git or the network are none of them
  ([API-sensors-ported-to-the-list](adr/API-sensors-ported-to-the-list.md)).
- **Upgrade** — `src/upgrade.rs` decides the take-up of a template release
  ([API-upgrade-across-the-cut](adr/API-upgrade-across-the-cut.md)): from the README
  the old and the new release, or a refusal keyed `upgrade/run:<reason>`; from the trees of both and
  of `HEAD`, each path with its kind and object, a plan of writes, deletions, and judgments, the
  findings of `upgrade::ALL`; the plan settled against what the working tree holds at each path and
  each directory above it, read by the shell without following a link, with each entry below a
  directory at a path to write, listed the same way; the guards of a path, as git's `verify_path`
  refuses it with `core.protectNTFS` and `core.protectHFS` on; the README the release line is
  spliced into, the project's or the new release's where the plan writes it, or a refusal where the
  plan deletes it; the paths the summary counts, each once; each line of a file outside the base
  that names a `NUC-` ADR the new release lacks, read as the rule `docs/adr-refs` reads a reference;
  and whether the take-up skips a release. Across the cut, where the old release has
  `scripts/check-all.sh` and the new one none, `src/upgrade/across.rs` decides the runner: the plan
  deletes it, and `across::moved` adds each `run` line of the project's own to `nuc.toml` as a
  check, or as a comment with a finding of `upgrade/runner`
  ([API-upgrade-across-the-cut](adr/API-upgrade-across-the-cut.md)); the shell splices that
  `nuc.toml` after the plan, as the README. `shell::upgrade` reads the trees and the blobs through
  git, refuses before the first write, and writes the plan in `write_plan`, the one writer of the
  working tree, naming what it wrote where a write fails after the first. The rules and the plan of
  `src/upgrade.rs` are the third kind of decision beside the rules and the hooks
  ([ARCH-rules-hooks-plans-with-findings](adr/ARCH-rules-hooks-plans-with-findings.md)).
- **Branch** — `src/branch.rs` lists the subcommands of `nuc branch`, `branch::ALL`, each the port
  of one of the template's git workflow scripts and a module beside it, as `src/branch/drop.rs`
  ([API-branch-commands-keep-remote-hooks](adr/API-branch-commands-keep-remote-hooks.md)).
  Each core asks and acts through a trait of its own, as `drop::Repo`: it calls the questions and
  the steps in the order its script takes them, and returns the lines of the standard output and
  how the run ends, done, refused as the script refuses, or not decided with a key
  `branch/<name>:<reason>`. `shell::branch` reads `nuc.toml` and the README's release line,
  implements the trait through git, and prints what the core returns; only it takes a step
  ([ARCH-branch-cores-act-through-shell](adr/ARCH-branch-cores-act-through-shell.md)). Every call
  runs with the hooks path at the null device. A subcommand refuses a submodule checked out, a
  driver the caller's environment names, and a path under an active filter before the step that
  would write it. Each step that writes the working tree reads its attributes from one commit,
  through git's `--attr-source`, so that the checks read the attributes the step applies, and runs
  no filter driver. Only the fetches and the claim's push reach a remote, with the scheme of the
  remote's URL alone allowed. Before each,
  `shell::git` refuses a transport the user's configuration does not set alone. From any scope, it
  refuses a remote helper or a `remote.<name>.vcs`, and a URL that a rewrite, global ones
  included, turns into another. From the clone's own configuration, it refuses a credential
  helper, an SSH command or `ssh.variant`, an upload or receive pack, a protocol it allows, and a
  proxy or a key under `http.`, which would set the route and the trust. No call starts a
  maintenance ([SEC-git-transport-on-users-route](adr/SEC-git-transport-on-users-route.md)). The
  rebase of `nuc branch ready` runs `nuc` itself as the template's ADR-index merge driver. It
  refuses any other merge driver on a path the rebase may merge, every path of `HEAD` and of
  `origin/main` and each one the branch changed, and a signing program the repository's own
  configuration names
  ([SEC-branch-merges-through-own-driver](adr/SEC-branch-merges-through-own-driver.md)).
  `nuc branch claim` writes the one commit `nuc` writes for a remote, and refuses before it a
  committer git does not know and a signer the clone names where the push is to be signed. Its push
  goes to the one URL the checks resolved, or is refused.
- **Gate** — `src/gate.rs` decides `nuc gate`
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)): its plan and its report, its
  unit tests in `src/gate/tests.rs`. Two modules beside it hold what others share with it, and
  neither calls the gate. `src/runner.rs` reads the runner, its range arrays filled from the
  `runner::Range` of `--ci` ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)), its
  unit tests in `src/runner/tests.rs`; `hook::lists_docs` reads the labels of the list through it.
  `src/catalogue.rs` holds the template's blobs: `catalogue::TEMPLATE` of the lists `src/gate.blobs`
  and `src/gate.host.blobs`, read one after the other by one parser, a `catalogue::Catalogue` value
  that a test builds from a list of its own, and `catalogue::host_blobs` of `src/gate.host.blobs`,
  the one list that holds the blob of `scripts/lib/host.sh`, which `src/gate.blobs` names only among
  a script's libraries. `Catalogue::compared` names the release a tree is compared at, the latest
  one the list names at or before the tree's, so a tree of a release newer than any `nuc` knows
  compares with the newest ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)).
  `gate::plan` takes the catalogue it compares with, and the rule-load sensor compares with
  `catalogue::TEMPLATE`, each file hashed by `Tree::blobs_of`. The list, the `run` lines of
  `scripts/check-all.sh` read by `runner::read_runner` through `check_lists::run_line`, the reading
  of the rules `docs/check-lists` and `github/check-lists`, as a closed set of forms, a line the
  bash would run otherwise than so read refused as not decided. The three words of the range arrays
  pass no argument, where the runner holds the template's lines of the arrays and its `ci=()`. The
  host loop is recognised by its four lines, where the runner sources the template's
  `scripts/lib/host.sh` by its line and that library is a blob of the list `src/gate.host.blobs`. In
  a runner with either form, a line of code that names one of the four names of the arrays must be
  one of the template's lines the core carries, or a `run` line it reads; with the loop, so must one
  that names `host_scripts`, `host_on_instruction`, `host.sh`, `shopt`, `GLOBIGNORE`, or `GLOBSORT`,
  and the loop is not decided where the environment sets `BASHOPTS` or `GLOBSORT`. `shell::gate`
  finds the host scripts in the working tree through the `Tree`, as `host_scripts` does, a link
  outside the repository refused, and `runner::with_hosts` puts them at the loop's place. Which of
  them the loop finds, by its name and a sensor's header, is `src/host.rs`, the readings of
  `scripts/lib/host.sh` that the gate and the rule `docs/check-lists` share. Whether a run reads the
  runner or a list `nuc` carries is `lists::source` of `src/gate/lists.rs`, by the release of the
  README and the releases `nuc` has blobs or a list for; a runner missing where its release ships
  one, or in the tree where it ships none, is not decided, and neither is a tree without a runner
  whose README names no release `nuc` can place, `unreleased` excepted. An entry of such a list is a
  label and a port of the table, `List::plan` plans each in-process, and an entry of rules names
  those `nuc.toml` leaves off. `lists::LISTS`, what the binary carries, holds the list of v0.15.0,
  the first release without `scripts/`; its unit tests in `src/gate/lists/tests.rs` hold it to the
  last runner, the template's at the commit the parity corpus pins
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md),
  [TEST-parity-runs-as-declared-check](adr/TEST-parity-runs-as-declared-check.md)). The lists are a
  constant of the core, and no variable or option hands the gate one, since a caller could then
  choose what the gate runs. The kind of a script, self-test or sensor, is told by the name of its
  file. Its plan, from the table `PORTED` of the scripts it runs in-process, each check mapped to
  its rules, each named from the release `rules::Rule::since` the rule reports from: the
  documentation, traceability, Dev Container, hooks pin, budget, and boundary checks and the GitHub
  adapter's check under `scripts/host/github/`; each sensor to its name in `nuc sense`, from the
  release `sense::Sensor::since` it reports from; and the fixups check to `gate::fixups`, on the
  commits of a pull request into `main` that `git::subjects` lists, as it does for
  `hook/push-fixups`, each fixup a finding `history/fixups` that no `nuc.toml` lists, and to a pass
  that runs no process without one
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)), the table naming no release by
  a literal; and the report of a run on the standard error, worded as the runner words it, the skip
  of changed mode included. A check runs in-process where `nuc check` can place the release the tree
  carries and `nuc.toml` turns on every rule the table names for that release; a sensor, where `nuc
  sense` can place the tree, a README not needed, its entry has that release, and `sense::takes`
  accepts the line's arguments; each placed as `src/placement.rs` places it for that command. A
  README without a release line places only a check whose rules include `docs/template-release`; one
  whose tag `nuc check` cannot place, as one past the range of a version, places no check. Either
  runs in-process only where the tree's script, each library under `scripts/lib/` the template's
  script sources, and each script it runs by bash, as the rule-load sensor runs the binding ADRs
  sensor, is the template's blob in `catalogue::TEMPLATE`, all at the release `Catalogue::compared`
  names. A README the gate cannot read is placed at the newest release where a runner lies in the
  tree, so that a check and a sensor run in-process read it again and fail on it. `src/gate.blobs`
  names the libraries of each script itself, and `scripts/check-parity.sh` holds both lists to the
  template's tags. Without `--ci`, the self-test of a script a line runs in-process is skipped with
  CI named, and so are those of the runner and of the two branch scripts. Every other line runs as
  bash, with why. `gate::Changes` decides, as the runner's `needs_run`, whether a self-test run as
  bash runs. With `--changed`, it decides from the test's `# Inputs:` line and the paths the branch
  changed. With `--ci` and a target, it decides from the paths the pull request changed; one under
  `scripts/`, `.agents/skills/`, or `.githooks/` runs every self-test but one with a line `# Repeats
  the others:`, which runs by its inputs
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)). `shell::gate` reads the runner
  and `nuc.toml` through the `Tree`, hashes each ported script and each library of the list by the
  bytes of the working tree, which bash would run, in one `git check-attr` and one `git
  hash-object`, and runs the checks of the plan side by side, as many at once as `gate::jobs` reads
  from `NUC_GATE_JOBS`: in-process on a thread each, through the run `nuc check` makes or the one
  `shell::sense::sensed` makes for `nuc sense`, or as bash; the findings and the report follow the
  order of the list, each check's written through `gate::Report` once it and every check before it
  have ended. While it runs, it holds a lock, a directory in the common git directory or where
  `NUC_GATE_LOCK` names, whose file the platform locks and releases when the process ends, with the
  holder's process id beside it; a run beneath the holder takes none. It installs no signal handler:
  Ctrl-C reaches its scripts through the foreground process group, and the next run takes over the
  `pid` file a killed run leaves. A script that has exited takes no place while the run awaits the
  rest of its output. No module of `src/` uses `unsafe` or declares a foreign function
  ([ARCH-rules-git-gate-runs-bash](adr/ARCH-rules-git-gate-runs-bash.md)). It is the one module of
  `nuc` that spawns a process other than git
  ([SEC-gate-executes-declared-checks](adr/SEC-gate-executes-declared-checks.md)): the bash of the
  first absolute entry of the `PATH`, `bash` and the line's arguments spawned directly from the
  root, and after the list the program of each check `nuc.toml` declares, found the same way, `.exe`
  appended on Windows, with its arguments; each without the variables `git rev-parse
  --local-env-vars` names, its output kept in one pipe and passed on as bytes. On Windows the first
  `bash.exe` may be `System32\bash.exe`, the WSL launcher, where `nuc gate` starts outside Git's
  `sh`; `resolve` takes it as any other, and the README names the order of the `PATH` that avoids
  it. `src/config.rs` reads the `[[check]]` tables, refuses a program or an argument the ADR
  refuses, and alone builds a `config::Declared`, whose program is the one name `shell::gate`
  resolves besides bash; the structural tests hold both. `gate::declared` puts the checks after the
  list, each that no step of `checks.yml` runs failed with the finding of `checks/declared` instead
  of run, and `gate::clash` refuses one with the label of a `run` line. With `--only`, `gate::only`
  refuses a label no check or two checks carry, and the shell keeps the one check of the plan of the
  whole list, so that a self-test is skipped as in a full run, and leaves out each declared check
  but the one selected. Where `--changed` could skip a self-test run as bash, it asks git for the
  merge base through `git::main_merge_base`, which `nuc sense` shares and which holds the mains it
  tries, and for the changed and untracked paths; where a filter, a checked-out submodule, or the
  caller's environment would decide a change, every self-test runs. For a pull request it compares
  two commits, so no filter decides: `HEAD` against its first parent where `HEAD` merges the head of
  the range, else against the merge base of the base and `HEAD`. Without a merge base, every
  self-test runs.
- **Binary** — `src/main.rs` calls the shell and nothing else.
- **Parity harness** — `scripts/check-parity.sh` runs the bash checks of each repository of the
  corpus, `check-docs.sh`, `check-traceability.sh`, `check-devcontainer.sh`, `check-shell.sh`,
  `check-hooks.sh`, `check-budget.sh`, `check-boundary.sh`, and the GitHub adapter's
  `check-github.sh`, on template release v0.14.2 or later, and `nuc` on the same tree and on each
  variant of `tests/parity/variants.tsv` that is for it, both
  as a pull request into `main` marked ready, and compares their findings, normalized by
  `tests/parity/normalize.tsv`, and their exit status. The `nuc.toml` it writes for `nuc` turns on
  every rule the table maps to, and keeps the minimum and the `hook/` rules of the tree's own, which
  `check-hooks.sh` reads as well. Once the template has the tag of a release whose last runner the
  corpus pins, `release_tags` holds its commit to a merge whose first parent is that pin and whose
  second is a hand-off with an empty diff on one release commit on the pin. All three trees are the
  variant without `scripts/` of the pin, whose Dev Container lock names the Feature of the first
  `nuc` that carries the list (`LAST_RUNNER_LOCK`). `gate_without_scripts` runs
  `nuc gate` on that variant with git alone on the `PATH`, against the runner on the pin, label by
  label, `Script modes` with the runner's `Shell lint` line (`GATE_CUT_FROM`)
  ([TEST-parity-runs-as-declared-check](adr/TEST-parity-runs-as-declared-check.md)). A variant
  edits, deletes, or writes paths inside a copy of the
  tree, one per row in their order, and edits no path under its `.git`. It may create the branch
  `main` at the copy's `HEAD`, so that its other edits are a change against the merge base with
  `main`
  ([TEST-parity-runs-as-declared-check](adr/TEST-parity-runs-as-declared-check.md)). Across the
  template's trees of the corpus it holds to `tests/parity/releases.tsv` each rule's bash function,
  or each of several its row names, and each sensor's script together with the libraries it sources;
  a change to a helper no row names shows in no row. Then
  `scripts/lib/hook-parity.sh` runs the scenarios of `tests/parity/hook-scenarios.sh` through git,
  with the bash hook of each of the template's trees and with the shim and `nuc`, maps the hooks'
  lines by `tests/parity/hooks.tsv`, and holds the template's hook self-test to the scenarios and
  `tests/parity/hook-cases.tsv`
  ([TEST-hook-scenarios-on-bash-hooks](adr/TEST-hook-scenarios-on-bash-hooks.md)).
  `scripts/lib/sensor-parity.sh` runs each sensor of `tests/parity/sensors.tsv` with the bash and
  with `nuc sense` on each tree and variant whose release has it, one whose README names no
  release with the bash sensor of the newest template tree, rule-load with the tree's own, since
  `nuc` holds the tree's binding ADRs sensor to the template's blobs, and on the git states of
  `tests/parity/sensor-scenarios.sh` built for each of the template's trees, both sides run in
  the tree or the fixture, and compares the standard output byte for byte and the exit status; an
  exit that differs stands in `tests/parity/sensor-exits.tsv` with its cause
  ([API-sensors-ported-to-the-list](adr/API-sensors-ported-to-the-list.md)).
  `scripts/lib/branch-parity.sh` runs each subcommand of `tests/parity/branches.tsv` and the script
  it ports on the fixtures of `tests/parity/branch-scenarios.sh`, each a checkout with a local bare
  remote built once for each of the template's trees whose release the subcommand acts as, and
  copied, so that both sides start alike. It compares the standard output, the exit status,
  `HEAD`, the refs and the remote's, each by all of its history but the committer's dates and,
  for a claim's commit, its author's date and its nonce, a rebase or a merge in progress, the
  index, and the working tree
  ([API-branch-commands-keep-remote-hooks](adr/API-branch-commands-keep-remote-hooks.md)).
  A tree whose blob list `.githooks/nuc.blobs` pins a hook, as every tree of v0.14.2 or later
  does, carries nuc's own shims and no bash hook, so the hook scenarios run on one tree alone: the
  entry of the corpus with the key `hooks = true`, the template at v0.11.1, the last bash hooks
  `nuc` ports, on which no other comparison runs. `scripts/lib/gate-parity.sh` runs each scenario
  of `tests/parity/gates.tsv` on a
  fixture of each of the template's trees: the tree's files from its `HEAD`, the harness's
  `nuc.toml`, and every script a `run` line names stubbed but those `nuc gate` runs in-process and
  the libraries, one commit on `main`, then edited by its function in
  `tests/parity/gate-scenarios.sh`. The tree's `scripts/check-all.sh` and `nuc gate` run on it, one
  check at a time and each with a lock of its own. It compares the exit status and each check's
  result by the labels of the runner's list; a self-test `nuc gate` leaves to CI agrees where the
  runner passes it or skips it in changed mode, and nothing else may be left to CI. The skip of
  changed mode is read in the words of the runner of the tree's release alone. A scenario fails
  where the runner does not fail the labels its row names, where `nuc gate` does not leave to CI
  those the row names for it, or, with `--changed` or a pull request, where the runner skips nothing
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)). A row with `--ci`
  hands both sides the range its function tags, and nothing may be left to CI there
  ([API-gate-runs-runner-lists](adr/API-gate-runs-runner-lists.md)).
  The harness holds, before the comparisons, each pin of `tests/tables.blobs`,
  `tests/passes.blobs`, the fixture tables under `tests/passes/` of the checks `nuc gate` passes
  without a pull request, `src/gate.blobs`, and `src/gate.host.blobs` to the template's tag of its
  release.
  With `--shard <k>/<n>` a run makes a contiguous slice of the comparisons, tree by tree in the
  order of the corpus, each tree as pinned first and then its variants. The slices are of about
  equal cost by the `cost` of each tree in the corpus, the seconds one of its comparisons takes,
  measured with four jobs. The cost of the parts that read all the template's trees at once, which
  the last shard alone runs, is appended at the end of the sequence. A slice that starts inside a
  tree also compares that tree as pinned, since its variants are measured against it, but only the
  slice that holds that comparison reports it. The deal reads the corpus and the variants alone, so
  every shard deals the same, a refused or unfetched tree included. Every shard reports such a tree,
  a variant that names a tree the corpus lacks, and a gate scenario that names one the corpus has no
  template tree of, and fails on it. CI runs six shards, one required check run each, since the
  comparisons are bound by the processor. Run as `nuc gate` runs it, outside CI, it
  leaves the comparison out where the change against `main` is documentation it does not read, and
  says so: each path is under `docs/` or a `*.md` at the top, and none is under `docs/adr/`,
  `docs/GLOSSARY.md`, `AGENTS.md`, or `README.md`, the first three of which the sensor scenarios
  copy. `PARITY_ALWAYS` runs it there too. The last shard also replays this repository's take-ups of
  `tests/parity/take-ups.tsv` with `nuc upgrade`, through `scripts/lib/take-up-parity.sh`, and
  compares each path it writes with the take-up a human committed, a difference
  `tests/parity/take-up-differences.tsv` lists with its reason aside; `--take-ups` runs the replay
  alone.
- **Table runner** — `tests/tables.rs` builds the tree of each case of the template's fixture
  tables, copied under `tests/tables/` from the newest release `nuc` ports and pinned by their
  blobs in `tests/tables.blobs`, runs `nuc check` on it, or `nuc sense plain-rules` for the
  sensor's table, and compares the exit and the keys and subjects each case expects; a case that
  does not agree stands in `tests/tables.cases`, pending on the ticket that ports it, not ported,
  or decided by an ADR in force
  ([TEST-tables-copied-from-last-runner](adr/TEST-tables-copied-from-last-runner.md)).
- **Release tooling** — `release/` builds a binary per target, writes `SHA256SUMS`, checks the
  tag against the crate's version, writes the release commit, and moves the major tag;
  `release/install-nuc.sh` is the installer the Action runs, of which `hivevm/features` carries a
  copy, and refuses a binary whose checksum differs. The tag, the asset names, `SHA256SUMS`, and
  the attestations are the interface `hivevm/features` takes a release by, which changes only with
  a major release ([OPS-feature-in-hivevm-features](adr/OPS-feature-in-hivevm-features.md)).
  `scripts/test-release.sh` tests the tooling, in the runner and before each release;
  `release-test.yml` builds every target on a pull request that changes it, and publishes nothing.
- **Action** — `action.yml` installs the `nuc` of the release its release commit carries and runs it
  with its input `args`; at any other commit the installation fails and nothing runs.
- **Gates** — this repository's own gates are `nuc gate` and the hooks under `.githooks/`. The
  hooks are the reference shims of the release that `.githooks/nuc.blobs` pins, and the rule
  `hooks/pin` fails on a hook that differs from its blob. The hooks run a released `nuc`, never the
  one being built ([SEC-gates-run-a-released-nuc](adr/SEC-gates-run-a-released-nuc.md)), and
  without one they only guard `main`. They run `nuc gate`, which runs the list `nuc` carries for
  template release v0.15.0: the rules `nuc.toml` turns on, in-process, and the checks its
  `[[check]]` tables declare, each a program with its arguments and no shell. The tables hold the
  template's checks the list does not carry, ShellCheck on `.agents/` and `.github/scripts/` with
  their self-tests, and this project's own, each under the label its line of the runner had
  ([OPS-toolchain-checks-declared-for-gate](adr/OPS-toolchain-checks-declared-for-gate.md)). CI
  runs `nuc gate --verbose --ci` in the one job `checks` of `checks.yml`, where a declared check
  counts by that step. That job installs `nuc` by `release/install-nuc.sh` from the `SHA256SUMS`
  and `VERSION` of one release committed under `release/gate/`. The Dev Container installs it by
  the Feature `ghcr.io/hivevm/features/nuc`, which its lock pins. The four workflows that are no
  gate stand under `not_gates` of `nuc.toml`. One of them, `parity-and-platforms.yml`, runs
  beside the job what does not fit one job on Linux: the shards of the parity harness, and
  `scripts/check-build.sh` on Linux arm64 and Windows. Each of its jobs is a required check; the
  declared parity check leaves the comparison to it where CI is set. On macOS, the build job of
  the release workflow and of `release-test.yml` runs `scripts/check-build.sh` before it builds
  the binary. Two libraries of the template stay at v0.14.5 under `scripts/lib/`, `check.sh` and
  `git.sh`, since the own scripts source them; the template's others come from `.agents/lib/`.
  Besides `scripts/check-build.sh` and `scripts/check-parity.sh`, the parity harness above, these
  checks are this project's own: `scripts/check-comment-width.sh`, every comment of the project's
  code within 100 columns, and `scripts/check-wait-on-substitution.sh`, no `wait` for the `$!` of
  a process substitution, both leaving the template's files by `scripts/template.blobs` out while
  unchanged (`scripts/lib/template-blobs.sh`); `scripts/check-compose.sh`, the development stacks
  under `.devcontainer/`, and `scripts/check-dashboards.sh`, their Grafana dashboards;
  `scripts/check-git-settings.sh`, the four git settings of the Dev Container in one command;
  `scripts/check-deps.sh`, cargo-deny and cargo-audit; `scripts/check-own-shell.sh`, ShellCheck on
  every shell script, hook, and shim of the repository; under `.github/scripts/`, beside the
  template's host scripts, `check-action-refs.sh`, the actions pinned by SHA through
  `nuc sense action-refs`, `check-macos-floor.sh`, no macOS step that runs a script sourcing
  `lib/bash.sh`, and `check-workflows.sh`, the workflows' credentials; and these two:
  - `.github/scripts/check-gates.sh` fails on each of these:
    - a line of a gate, or a `run` of a table of `nuc.toml`, that would run a build of the
      working tree;
    - `nuc` run outside the hooks, a workflow's step `nuc gate`, and `nuc sense <name>`;
    - a job of `checks.yml` or `parity-and-platforms.yml` that runs `nuc gate` without first
      installing `nuc` from `release/gate/`;
    - a `minimum` of `nuc.toml` newer than `release/gate/VERSION`;
    - a Feature `nuc` the Dev Container names that its lock has no entry for, locks at a version
      of no plain form `X.Y.Z`, or locks older than that `minimum`.
  - `scripts/check-adr-text.sh` fails on each of these, in a commit whose message carries no
    `ADR map:` line:
    - a change to a project ADR, accepted at its parent or flipped to accepted, beyond its Status
      and Date lines;
    - a line added to a project ADR whose sentence names another ADR as `proposed` or `accepted`,
      by its identifier, a link, or as "the proposed ADR", a status the text cannot follow once
      accepted.

    The `NUC-` ADRs are left to `docs/adr/NUC.blobs`.

  Two sensors are this project's own too. `scripts/sensor-unrun-lines.sh` runs the suite under
  cargo-llvm-cov and names each line a change adds under `src/` that no test runs, and fails on none
  of them ([OPS-unrun-lines-as-declared-check](adr/OPS-unrun-lines-as-declared-check.md)). The Dev
  Container and the job `checks` install the cargo-llvm-cov it runs by
  `.devcontainer/install-cargo-llvm-cov.sh`, which pins it by checksum.
  `scripts/sensor-surviving-mutants.sh` runs cargo-mutants over the same change and names each
  mutant that survives the tests
  ([DEV-review-reads-mutants-outside-gate](adr/DEV-review-reads-mutants-outside-gate.md)).
  It costs a run of the tests per mutant, so the `review` skill names it as a step, and no gate
  runs it. Its copies, build, and output stand under `target/mutants/`. The Dev Container alone
  installs its tool, by `.devcontainer/install-cargo-mutants.sh`.
- **The golden path** — the rule `docs/template-release` of the template's `check-docs.sh`, and
  the pieces it takes through every layer. A new rule copies it:
  1. a module under `src/rules/` with its `RULE_ID`, an `area/name`, and its `RULE`, listed in
     `rules::ALL`, whose `since` names the release it reports from, `rules::EARLIEST` or the later
     one whose bash script first has its check, in the one place `nuc gate` reads it from too, its
     ID in `tests/contract.rule-ids` and its keys in `tests/contract.rule-keys`, which keep them
     from then on, each key named by a test or a table, or listed with its reason in
     `tests/contract.unshown`, the cases of the template's fixture tables, which
     `tests/tables.rs` runs, and, where its check's self-test keeps its cases inline, its unit tests
     copy them, each named in a `// bash:` comment and given its rule in `tests/bash_cases.tsv`,
     which `tests/bash_cases.rs` holds to the comments;
  2. what it needs to read, an `Input` the rule names in its `reads`, a field of the inputs, its
     type in the rule's module unless several rules read it, and the shell's reading of it;
  3. its rows in the normalization table of the parity harness, one per bash message;
  4. a variant in `tests/parity/variants.tsv` that makes it fire;
  5. its row in `tests/parity/releases.tsv`, the function it ports, or several,
     and the releases it changed at.
- **The test pattern** — `tests/check.rs`: a fixture repository built through git by
  `tests/support/`, whose `Fixture::new` turns `core.autocrlf`, background maintenance, and the
  file-system monitor off in the repository's own configuration, `nuc` run on it as a process under
  a cleared environment whose `HOME` is an empty directory of the test process's own
  ([TEST-fixtures-keep-own-home](adr/TEST-fixtures-keep-own-home.md)), and its exit code and output
  asserted. Of the parent's variables it passes `PATH` and `SystemRoot`, and in a build with
  `cfg(coverage)` `LLVM_PROFILE_FILE` as well, so that the `nuc` a test runs writes its profile
  where cargo-llvm-cov reads it, not into the fixture
  ([OPS-unrun-lines-as-declared-check](adr/OPS-unrun-lines-as-declared-check.md));
  an ADR identifier, a marker, or a section reference a test writes but does not mean comes from
  `src/testing.rs` or `tests/support/`, since the gate reads the tests as text. A test
  that reads this repository's own tree takes its root from `tests/support/sources.rs`, which fails
  where the test binary was built from another checkout than the one it runs in. The structural test
  `tests/functional_core.rs` holds the shape, and inside the shell lets only the functions
  `tests/functional_core.guarded` names read, list, or resolve a path and only those
  `tests/functional_core.writers` names write. `tests/overview.rs` fails on a module of the crate
  this overview does not name. `tests/isolation.rs` runs every command of `nuc`, by a table of rows
  that a command without one fails, on the bait repository `tests/support/bait.rs` builds (Q-7),
  `nuc check` without the network (Q-11), and `nuc upgrade` against the paths its guards refuse,
  a decoy in the environment, a canary token, and a README or a `nuc.toml` that links out, and
  without the network (Q-7 to Q-12); the fixtures of `nuc upgrade`, a template repository with an
  annotated tag per release and a project derived from it, are built by
  `tests/support/upgrade.rs`; and `tests/contract.rs` holds the command line's contract and the
  rule IDs that stay (G-6). `tests/formats.rs` and `tests/measure.rs` run `--format` and
  `nuc measure` end to end, and `tests/git_cli.rs` runs git under the cleared environment against
  the keys `tests/git_cli.neutralized` lists; `tests/fixtures.rs` runs the fixture helpers under a
  decoy environment; `tests/devcontainer.rs` reads the Dev Container's definition; and the
  fixtures of `nuc branch` are built by `tests/support/branch.rs`. `tests/hooks.rs` runs the shims
  through git with the built `nuc` or a stand-in, and calls `nuc hook` directly for every shim, on
  every platform of Q-4 (G-2, G-3, G-5, Q-1, Q-7 to Q-11); it holds the released 0.2.2 shim of
  `pre-commit` by its copy `tests/shims/pre-commit.v0-2-2`. The tests of `nuc gate` in
  `tests/contract.rs` and `tests/hooks.rs` build their trees through `tests/support/gate.rs`, which
  writes a template's script of a release, and each library it sources, from this repository's
  `scripts/`, from a copy under `tests/gate/` whose blob `nuc` carries, or from one under
  `tests/runners/`, and the template's runner of v0.13.2 with the libraries it sources from the
  copies under `tests/runners/`, each held to its blob, as is the last runner beside them. A
  copy holds a mark in place of each citation of an ADR this repository's record lacks or
  superseded, which `tests/support/gate.rs` restores.
  `tests/declared_steps.rs` holds that each declared check that runs cargo names no toolchain and
  that the step `nuc gate` of the job `checks` of `checks.yml`, which runs it, stays at the root on
  the pinned toolchain
  ([OPS-toolchain-checks-declared-for-gate](adr/OPS-toolchain-checks-declared-for-gate.md));
  it reads the workflow through `checks_declared::read`, the reading `checks/declared` decides on.
  `tests/adr_citations.rs` fails on a citation of a superseded or rejected ADR outside `docs/adr/`
  and `docs/plan/`, but where its list `tests/adr_citations.template` names it.

## How it runs

The few paths worth following end to end, such as a request, a job, or a build, and where state
lives between them. Only what a newcomer would otherwise reconstruct from code.

`nuc check` finds the root of the working tree with `git rev-parse --show-toplevel`, reads
`nuc.toml` there and selects the rules it turns on, and reads the inputs those rules name and no
others: `README.md` and the release it carries, `CONTRIBUTING.md`, the record under `docs/adr/`, the
text files git lists, without the hooks `.githooks/nuc.blobs` pins, the targets of
relative links, `AGENTS.md`, the workflows and scripts, the
Project Layout's paths, the skills and their pointers, the identity files, the attributes that mark
a file generated, the specification, the files that carry a `Verifies:`
marker, the sensors and their self-tests, the rule keys of `scripts/check-docs.sh`, the blobs of the
base, the modes git's index holds for the scripts and skills, the blob list of the
hooks and each hook's blob, and through git the README at the
merge base with `main` and the ADR files the first-parent history deleted. It runs
each selected rule on what it read and carries out every outcome alike: it prints the findings on
the standard output, as lines, or as the JSON document or the SARIF log `src/format.rs` builds from
them for `--format json` or `sarif`, and exits 0 without a finding and 1 with one; the summary on
the standard error carries the rules' notes, as the criteria no marker cites, which change no exit
code. Every cause it can name that keeps it from deciding ends the run with exit 2 and a message on
the standard error: before any rule runs for what it reads, a missing README, which names no
release, a release before v0.14.2 or a tag past the range of a version, whatever rules are turned
on, an input that resolves outside the repository, one the bash would read otherwise, a release a
rule that checks by it cannot place; after the rules run, before any finding is printed, for a
rule's own refusal, for a finding a rule reports under another rule's ID, and for a finding that
names a path of no UTF-8. A panic ends it with exit 101, non-zero as well (Q-1). Nothing is written
and no state is kept between runs.

`nuc gate` finds the root, reads `nuc.toml` and the README's release, and takes its list from the
runner or from the one `nuc` carries for that release, as `lists::source` decides. It plans each
line in-process or as bash, adds each declared check after the list, and with `--changed` or a
pull request reads the changed paths only where a self-test runs as bash. It holds its lock while
the checks run, as many at once as `NUC_GATE_JOBS` says, reports in the list's order on the
standard error, and exits 1 where a check fails. `--ci <target> <base> <head>` hands each range
word its part of the range, judges the fixups of a pull request into `main` where the fixups check
runs in-process, and selects the self-tests by the paths the pull request changed; an empty
target, as on a push, passes no range.
`nuc sense <name>` reads `nuc.toml`, places the tree for a sensor as `src/placement.rs` decides,
gathers its inputs, or answers its core's questions through `SensorGit`, prints the report byte for
byte, and exits 1 where a sensor given `--require` fails.

`nuc hook pre-commit` runs in the directory git runs the hook in. Without `nuc.toml` every `hook/`
rule that ports a bash hook is on, and `hook/push-fixups` is off; with one, it is read as
`nuc check` reads it and its list governs. Where git hands it a git directory other than the one it
finds from there, it does not decide. It asks git for the branch and `MERGE_HEAD`, tests whether
`scripts/check-all.sh` and `scripts/check-docs.sh` exist, reads the runner's list, and exits 1 with
a finding at `refs/heads/main` on `main`; 1 as well on the commit that concludes a merge on a
`feat/` branch; 3 on the commit that concludes any other merge where the check runs; 4 on any other
commit where `scripts/check-docs.sh` exists and the runner's list carries "Documentation
consistency", a runner it cannot read counting as one that does; and 0 otherwise. Without
`scripts/check-all.sh`, on a tree with a `nuc.toml`, this hook and the two below answer their check
whatever scripts lie there, but where the README names a release `nuc` knows to ship that runner; a
README they cannot read is then not decided. The shim runs the check on 3 and the documentation
check on 4, with git's local variables unset, and refuses on red.
`nuc hook pre-merge-commit` refuses a merge on `main`, and one on a `feat/` branch as well,
and answers 3 on any other merge whose work tree has `scripts/check-docs.sh` and whose runner lists
that label, where its rule is on; its shim runs that check.
`nuc hook pre-push` reads git's refs from the standard input, refuses a push to the remote's `main`,
and, where `hook/push-fixups` is on, refuses each fixup a ref bound for `main` sends, whatever the
record holds and whatever release the README names; for that rule it reads no README. It reads
the commits with one `git log` a ref, bounded by `origin/main`, else `main`, and does not decide
where the sent object or the bound names no commit the repository has, or git cannot list them. It
passes a push that only deletes, and passes a clean tree that `checks-green-trees` of the common git
directory holds. Otherwise, where `scripts/check-all.sh` exists or a `nuc.toml` lies without it, it
writes the tree of a clean `HEAD` to `checks-pending-tree` of the worktree's git directory, with
the run its shim names in `NUC_HOOK_RUN`, and answers 3; its shim runs the checks and, on green,
calls `nuc hook pre-push --record`, which moves that tree into the record and keeps the last 50,
and records nothing where another run's push replaced it. These two files are the only state `nuc`
keeps between runs. A tree is clean where git's status, every
active filter neutralized, lists nothing, and none of these holds: the caller's environment names a
driver, a submodule is checked out, asked before any git looks into it, an active filter's name
cannot be neutralized, or a tracked path under an active filter is stat-dirty or racily clean
([SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md)).
`nuc hook reference-transaction prepared` reads the updates of a transaction from the standard input
and, where one touches `refs/heads/main`, asks git once for `main` and `origin/main` and refuses a
move of `main` to a commit `origin/main` lacks, as the transaction leaves it. It reads `nuc.toml` in
the directory git runs the hook in, the root of the work tree, without asking git, and checks the
git directory git hands it only for a transaction that touches `main`: the hook runs on every update
of a ref, and each git call costs a process (Q-5).
`nuc hook merge-adr-index` is the merge driver `.gitattributes` names for `docs/adr/README.md`,
through `merge.adr-index.driver`: it has `git merge-file` merge the prose of the three sides, every
line but a table row, and their union, writes the union into ours where its prose is the prose
merged on its own, and otherwise the usual conflict markers with git's labels. Its git runs under
the cleared environment of the shell, which passes `PATH` and `HOME`, and `SystemRoot` on Windows,
and nothing else. So it reads the configuration of the repository, of the system, and of the user at
its default places under `HOME`, and none git hands it through the environment, as `git -c
merge.conflictStyle=diff3`, `GIT_CONFIG_GLOBAL`, or `XDG_CONFIG_HOME`.

`nuc measure` finds the root of the working tree and its current branch through git, takes the
harness's directory for that tree, or the one `--transcripts` names, and lists it without following
a symbolic link: each `<session>.jsonl`, and each `agent-<id>.jsonl` with its `agent-<id>.meta.json`
under `<session>/subagents/`. The adapter of the harness turns each transcript's bytes into
requests, tool outputs, the uses of skills, and the compactions, each with its line. The counting
selects them by branch and time, counts each request once, reads from the order of the lines which
skill a request belongs to and which requests carried an output, and builds the line `tokens <n>`,
after the breakdown, the draft of a finding, and the split where they are asked for; for the draft
it reads the README through the `Tree`. The whole output is built before it is printed, so that a
refusal, exit 2 with its cause on the standard error, leaves the standard output empty. A `--branch`
that selects no request beside one that does is named on the standard error. It writes nothing and
keeps no state.

`nuc upgrade <tag>` finds the root of the working tree, reads `nuc.toml` as `nuc check` does where
the project has one, refuses on `main`, and refuses a tree that is not clean as `nuc hook pre-push`
tells it, an untracked file included. It reads the README's bytes and the release its line names,
the old release, and takes the argument as the new one. It checks that each is an annotated tag of
its name under `refs/template/`, and, where the new release ships a `nuc.toml`, that this `nuc`
reads it and it asks for no newer `nuc`. It lists the trees of both tags and of `HEAD` with `git
ls-tree`, and has the core plan the take-up. Before anything is written, it refuses a path the
guards refuse, reads what the working tree holds at each path of the plan and above it, has the core
settle the plan against that, and reads, in one `git cat-file --batch`, every blob the plan writes
and every file outside the base as the plan leaves it, whose citations of a `NUC-` ADR the new
release lacks it lists. Then it deletes, removes the directories the deletions leave empty, writes
each file as a new one with the blob's bytes and mode, and splices the release line into the README.
It prints the judgments as findings and exits 1 where there is one, and 0 otherwise; every refusal
exits 2 with nothing written, and a write that fails after the first names what was written. It
keeps no state.

`nuc branch drop` and `nuc branch ready` find the root of the working tree, or the one `--repo`
names, read `nuc.toml` as `nuc check` does and the README's release line, and refuse a release
whose script they do not act as. The core then asks and steps in its script's order: a detached
`HEAD`, `main`, a merge or a rebase in progress, and a tree that is not clean are refused as the
script refuses them, exit 1; a checked-out submodule, a driver the caller's environment names,
and a path under an active filter are not decided, exit 2, before the status. Then it fetches
`origin`, the one call that reaches a remote; a transport the user's configuration does not set
alone is not decided, exit 2, before the fetch.
`drop` refuses a branch `origin/main` lacks, switches to `main`, takes up `origin/main` by a
fast-forward, and deletes the branch. `ready` refuses a fixup or a merge commit `origin/main`
lacks, and rebases the branch onto `origin/main` unless it contains it. Before the rebase it refuses
a merge driver other than the template's ADR-index driver, a signer the clone names, and a
committer git does not know. Each step that writes the working tree reads its attributes from
`origin/main` and runs no filter driver. The rebase keeps a commit that starts empty, as the
hand-off is. The shell prints the lines the core returns, the push `ready` names among
them, and the host's step that marks the pull request ready. It pushes nothing and keeps no state.

`nuc branch claim <ticket> [<remote>]` refuses a path that is no ticket, and ends with exit 2
where the ticket's branch exists here: another session was first. Without a remote it creates the
branch at `main`. With one, it fetches the remote's `main`, refuses a ticket that is not on it,
and pushes a commit of its own on top of it under a lease that lets the push through only while
the branch does not exist there, with no pre-push hook; where the push fails and the branch exists
there, it ends with exit 2. It then creates the local branch at that commit and prints it. A
transport the user's configuration does not set alone is not decided, exit 2, before the fetch; a
committer git does not know and a signer the clone names are not decided before the commit; and a
push that would go elsewhere than the URL the fetch's check resolved is not decided before the
push. The push carries the branch alone: unlike the script's, no tag `push.followTags` would
add. The remote's own hooks and configuration are the remote's, also for a remote on the same
machine, and run as they run for the script's push.

A release starts when a human pushes a tag `vX.Y.Z` that names the version of `Cargo.toml`.
`release.yml` builds the four targets, writes `SHA256SUMS`, attests each binary and verifies the
attestations, and creates the release as a draft. It writes the release commit on top of the tag,
which carries the checksums and the version for the Action, tags it `pinned/vX.Y.Z`, moves the
major tag `vN` to it unless `vN` names a later release, and only then makes the release public. A
project on `@vN` gets the new release through the moved tag; its Dependabot raises the next major.
`hivevm/features` takes the release from there, by its own record.
