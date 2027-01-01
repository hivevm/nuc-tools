# Architecture — nuc-tools

> The system **as it stands today**: the parts it is built from, what each is responsible for, and
> how they fit together. It holds no rule and no decision. It names the ADR behind each structural
> choice; where it disagrees with an accepted ADR, the ADR is right and this document is stale. It
> is updated in the same change as the structure it describes
> ([NUC-documents-are-fixed](adr/NUC-documents-are-fixed.md)).
>
> **Last design revision:** 2026-12-28 (2), due after 150 changes. The number is this project's to
> set ([NUC-design-is-revised §4](adr/NUC-design-is-revised.md)).

## Context

What sits outside the system and what crosses its boundary. A diagram earns its place here more
than anywhere else, and none beats one that has stopped being true.

`nuc` runs in a working tree of a derived project, from a human's shell, a reference shim git
runs as a hook, or CI. What crosses its boundary:

- **In:** the command line; the files of the working tree, each resolved inside it; what git answers
  about the tree, git run as a process; for `nuc hook`, the arguments and the standard input git
  hands a hook, the `GIT_DIR` it sets, the run `NUC_HOOK_RUN` the `pre-push` shim names, and the
  three sides git hands the merge driver; for `nuc measure`, `nuc branch ready`, and
  `nuc branch handoff`, the transcripts of a harness in its directory outside the repository; for
  `nuc branch handoff`, its draft inside the working tree and the gate's record in the git
  directory; for `nuc upgrade`, the template's release tags a maintainer
  fetched into `refs/template/`; for `nuc remap`, its map, read from the working directory, inside
  the repository or outside it; for `nuc branch`, the refs and objects its fetch brings from the
  remote `origin`, or from the remote the claim names; for `nuc sense repo-settings`, the lines
  and the exit of each call it hands `gh`; and for `nuc gate`, the range `--ci` hands
  it, `nuc.toml` with its declared checks, `checks.yml`, the README's release, the list `nuc`
  carries, `NUC_GATE_JOBS`, `NUC_GATE_LOCK` and `NUC_GATE_LOCK_HOLDER` for its lock, the commits and
  changed paths of the range, and the output and exit code of each declared program. The tree, the
  tags, the fetched refs, the transcripts, and what `gh` prints are untrusted input.
- **Out:** the findings on the standard output, or the measures of `nuc measure`; the summary, the
  notices of a hook, and every refusal on the standard error; and the exit code. `nuc check` and
  `nuc measure` write no file and keep no state; `nuc hook pre-push` keeps the record of green trees
  in the git directory, and the merge driver writes the merged index over ours, after git merged the
  prose in a scratch directory it makes fresh in the git directory and removes. `nuc gate` writes
  its lock, in the common git directory, or where `NUC_GATE_LOCK` names, and the record of a run
  that passed on a clean tree, `nuc/gate-last` in the worktree's own git directory, and nothing
  else. `nuc upgrade` writes
  and deletes files of the working tree, and nothing else: no index, no ref, no commit. `nuc remap`
  rewrites files of the working tree that git lists, and nothing else, and prints what its script
  prints, with its exit codes. `nuc blobs` writes the one blob list it names, and
  `nuc budget --lower` the list of counts, `docs/budget.txt`, and nothing else. `nuc setup --open`
  writes nothing, and `nuc setup --close` removes and rewrites files of the working tree, and
  nothing else. `nuc branch` prints
  on the standard output what the script it ports prints there, and changes the refs,
  `HEAD`, the index, and the working tree as that script does; its fetch writes the remote-tracking
  refs. `nuc branch handoff` ports no script: it writes one empty commit on `HEAD` and moves the
  branch to it, and nothing else. Only `nuc branch claim` with a remote pushes: a commit of its
  own that creates the ticket's branch there and nothing else.
- **Beside it:** the copies of the template's fixture tables under `tests/tables/`, the record of
  the bash of the last runner of v0.15.0, which the rules are held to; the reference shims, which
  have `nuc gate` run the project's checks where `nuc hook` answers that they run; the release
  workflow, which publishes the binaries the Action installs; the remote `origin` that `nuc branch`
  fetches from, and the remote a claim pushes to; the GitHub CLI `gh`, which `nuc sense
  repo-settings` starts on instruction and which alone asks the host's API; and `hivevm/features`,
  which is to take each release into a Dev Container Feature under `ghcr.io/hivevm/features`, by
  its own record, and to which nothing here writes.

The host crosses the boundary through its adapter alone: what the host reads and the scripts
that call it, on GitHub under `.github/`. The core of the template, the git hooks and the scripts
of the skills with their library, and in a project its own scripts under `scripts/`, needs git
and bash alone ([NUC-host-is-an-adapter](adr/NUC-host-is-an-adapter.md)). Its hooks hand their
work to `nuc` where it is installed
([NUC-hooks-and-index-run-nuc](adr/NUC-hooks-and-index-run-nuc.md)). `nuc` runs
the checks and sensors of the list it carries for the template release the tree names, and
beside them the checks `nuc.toml` declares as `[[check]]` tables
([NUC-checks-run-by-nuc](adr/NUC-checks-run-by-nuc.md)).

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
  `src/traceability.rs`, beside `src/adr.rs`, so that no rule module calls another;
  `traceability/named-tests`, off until `nuc.toml` names it, reads the markers of a named test
  there too ([API-named-tests-exist-and-cite](adr/API-named-tests-exist-and-cite.md)). The shell
  matches path patterns as bash's pathname expansion does through `src/glob.rs`. Every rule checks
  each release from v0.16.0, the earliest `nuc` decides, alike
  (API-floor-at-v0-16-0); `github/check-lists` alone reads the release, for the list `nuc`
  carries of it. Every tree the floor keeps is held to that list, as `gate::lists::held_to`
  decides: `docs/check-lists`, `github/check-lists`, the budget rules, and `traceability/coverage`
  read what takes the scripts' place there, the budget rules on the template's tree alone
  ([API-check-lists-hold-all-gates](adr/API-check-lists-hold-all-gates.md)). `nuc gate`
  takes its list by the same reading, and so do the sensors rule-load and review-binding and `nuc
  upgrade`. A later release at which a check changes would be a constant beside `rules::RELEASES`,
  named for what changed there; the rule would read the release the tree carries and check as that
  release does, and its row in `tests/releases.tsv` would name the release. The three rules
  the numbered record retired, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, read nothing and report nothing; their IDs stay known, since a `nuc.toml`
  may still list them
  (API-toml-minimum-rules-workflows). The releases the rules check by stand in `src/rules/mod.rs`,
  `rules::RELEASES`. Where a command places a tree is decided once, in
  `src/placement.rs`, from the form of its README as `docs_template_release::carried` reads it: at
  a release, before the earliest, `unreleased`, no line, a tag past the range of a version, no
  README, or one that cannot be read. `placement::below_floor` is the floor every command that
  decides a tree asks first, and `placement::refused` adds the key of the command to its reason;
  `nuc remap`, `nuc blobs`, and `nuc measure` decide no tree and ask none. A README before the
  earliest, and a tree with `scripts/check-all.sh`, which it tests for existence alone, are
  refused with the reason `placement::FLOOR`, naming `nuc` 0.15.0, which takes the tree up to
  v0.16.0 (API-floor-at-v0-16-0 §1). `placement::checked_as`
  places a tree for `nuc check`, or says why nowhere; `placement::acted_as` for a sensor and a
  subcommand of `nuc branch`. `nuc gate` and the hooks ask the same functions and restate none.
  The releases `nuc` knows stand in one constant, `placement::KNOWN`, and `tests/releases.rs` holds
  every other list of them to it: the lists `nuc` carries, the copies of the fixture tables, and
  `rules::RELEASES`. It holds the one set
  `traceability_coverage::CITED_BY_NUC` to the markers of the tests; it counts the old ADR of each
  row of `explain::SUCCESSORS` as cited where the set holds that row's successor. One function,
  `placement::compared`, names the release a tree is compared at, the latest known at or before its
  own: `nuc check` for the release it hands the rules, and the gate and the hooks through
  `gate::lists`. The rules of
  `scripts/check-hooks.sh`, `hooks/pin` and `hooks/toml`, share one reading of the blob list of the
  hooks in `src/pin.rs`, the port of `pinned_files` of the template's `pin.sh`, which template
  release v0.18.0 deleted; `.github/scripts/check-gates.sh` reads that list for itself.
  `src/pin.rs` also carries the table `pin::SHIMS`, the blobs of `shims/` and the `hook/` rules of
  each release of nuc-tools from v0.11.0 on, by which `hooks/pin` holds a pin to the release it
  names
  ([API-blob-lists-written-and-pinned](adr/API-blob-lists-written-and-pinned.md)); a release adds
  its row in the change that releases it. The rules of
  `scripts/check-budget.sh`, `budget/list` and `budget/size`, share one reading of the list
  `docs/budget.txt` (`budget::LIST`) and of the words of the rule text in `src/budget.rs`. They
  hold the template's tree alone: where `TEMPLATE-SETUP.md` is gone, the shell reads neither the
  list nor an item for them, and both report nothing
  ([API-budget-silent-on-derived-trees](adr/API-budget-silent-on-derived-trees.md)).
  release-notes reads the list through git on every tree, by `budget::lines`, for its release sum
  ([API-release-notes-sum-the-budget](adr/API-release-notes-sum-the-budget.md)). The
  rules of the GitHub adapter's check,
  `github/check-lists`, `github/template-identity`, and `github/opens-no-issue`, read the GitHub
  side of what the documentation rules `docs/check-lists`, `docs/template-identity`, and
  `docs/opens-no-issue` read, and share each reading with its documentation rule beside them, so
  that no rule module calls another: the check lists, the readers of a workflow's lines, and the
  required checks in `src/check_lists.rs`, while each rule decides only which findings. Whether a
  step runs the list by `nuc gate --ci`, and with which labels, `check_lists::gate_run` alone
  decides from the value of the `run:` its reader hands it, for `checks/declared`,
  `github/check-lists`, and `nuc gate`; `check_lists::CHECKS` names the workflow. The two readers
  stay apart. `checks/declared` reads `checks.yml` by its columns in `checks_declared::read`.
  `github/check-lists` walks each workflow by its lines in its own `read_from_v0_15_0`, over the
  readers `src/check_lists.rs` makes public, as the bash of v0.15.0 does and the copied tables
  hold. One reading would change a verdict of one of them: they part on a `run:` below `with:`,
  a line before the first job, a plain `run:` that goes on below, a job not at two columns, a
  step with two `run:`, and a quoted key. It takes the
  workflows that are no gate from `not_gates` of `nuc.toml`, which `src/config.rs` reads, and
  checks each entry by `check_lists::not_gate`
  ([API-toml-minimum-rules-workflows](adr/API-toml-minimum-rules-workflows.md)). It holds each
  script such a workflow runs to a `run` of a `[[check]]` table, or to an entry of the list by the
  scripts `gate::PORTED` maps to its port
  ([API-check-lists-hold-all-gates](adr/API-check-lists-hold-all-gates.md)); the code owners and
  the issue template of findings in `src/identity.rs`; and the forms of a command that opens an
  issue in `src/issue.rs`, beside the template's `issue.sh`. The rules `traceability/sensor-tests`
  and `shell/mode` share `held_script` of `src/host.rs`, which scripts of `scripts/` and of a host's
  subdirectory the template's rules hold alike; `src/rules/shell_sed_in_place.rs` reads the text
  of the scripts for `shell/sed-in-place` and, by the same functions, `shell/grep-q-pipefail`.
  `src/host.rs` owns the directory `scripts/host/`, the host and the name of a path in it, and the
  kind of a script by the name of its file, self-test, check, or sensor; the rules and the shell
  ask it. The `Tree` lists the hosts' subdirectories in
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
  Dev Container with a NUL byte is not decided. `rules::OWN` holds the five rules of `nuc`'s own,
  which port no bash check and so have no row in `tests/releases.tsv`. `comments/width`
  holds a comment line of code to the width of `docs/prose-width`, reusing its reading of a line
  that cannot break, and leaves out a file marked generated or vendored (`Input::Vendored`);
  `comments/python`, `comments/proto`, and `workflows/width` hold their lines in the same module,
  `src/rules/comments_width.rs`, by one loop over the files. The list of v0.16.0 runs the four in
  an entry of its own, which holds them to no line of the runner.
  `checks/declared` holds
  each check `nuc.toml` declares to the `run` key of a step of `checks.yml`, one line of the same
  words, read by the columns of the lines: a job's `steps:`, the items at the column of its first,
  and their own keys, every deeper line skipped; a step whose shell or directory a key of its own, a
  job's `defaults:` or Windows `runs-on:`, or the workflow's `defaults:` may set matches nothing,
  and a `runs-on:` whose value stands on deeper lines, which is not read, counts as Windows. One
  step `nuc gate --ci` with three quoted variables counts for every declared check, and one with
  `--only` for those of its labels, so that several jobs may each run a subset, but where it or
  its job has an `if:` or a `continue-on-error:`, or its job a `needs:`
  ([SEC-checks-and-gh-spawned-directly](adr/SEC-checks-and-gh-spawned-directly.md)). `nuc gate`
  decides the same through `checks_declared::unmatched`, which `gate::declared` calls before a
  declared check runs
  ([SEC-checks-and-gh-spawned-directly §8](adr/SEC-checks-and-gh-spawned-directly.md)).
  `src/adr.rs` reads the record named by category, for the rules of the record and of
  `traceability/`, `docs/prose-width`, and the shell for their inputs. `docs/adr-identifiers` reads
  the numbered names only to refuse a numbered file. `tests/releases.tsv` names the releases
  after v0.15.0 at which each rule's check changed, which `tests/releases.rs` holds the rules to; a
  rule that checks some or every release alike although its bash changed gives its reason there,
  after a field that names the releases the reason covers, or `-` for all. The same test holds the
  unit tests of each rule and sensor to the releases its row says it changed at and no reason
  covers, the template release just before each, and then v0.16.0; a module without a row, as a
  rule of `nuc`'s own, to none. It reads a release where a test passes it to a parameter of a
  function, closure, or method that takes one, or gives it for a field or a binding named
  `release`, directly or through a variable, and no other version. The row
  of a check the template dropped before v0.15.0, as those of the three retired rules, reads `gone`.
- **Configuration** — `config` reads `nuc.toml` and selects the rules it turns on, or says why `nuc`
  refuses: missing, unreadable, a minimum above the running version, an unknown rule ID
  ([API-toml-minimum-rules-workflows](adr/API-toml-minimum-rules-workflows.md)), each refusal
  ending in its key `[config/toml:<reason>]`
  ([API-toml-minimum-rules-workflows](adr/API-toml-minimum-rules-workflows.md)). It holds the
  one answer to which IDs `nuc.toml` may name, those of `rules::ALL` and of `hook::ALL`, and the
  reason `nuc explain` gives for each, so `nuc check`, `nuc hook`, and `nuc explain` ask it alike.
  The rules of `upgrade::ALL`, which no `nuc.toml` names, `nuc explain` finds in `src/upgrade.rs`,
  the finding `history/fixups` of `nuc gate --ci` in `src/gate.rs`, the subcommands
  `branch/ready` and `branch/handoff` in `src/branch/ready.rs` and `src/branch/handoff.rs`, and a
  sensor's name in `sense::ALL`, each sensor with
  the text of what it reads and reports, where `config` knows none. Each of them names in
  `decides` the ADRs and clauses it decides; `src/explain.rs` gathers them all, so that `nuc
  explain <ADR> [§n]` lists the rules with their keys and the sensors whose `decides` names it
  ([API-command-line-explains-clauses](adr/API-command-line-explains-clauses.md)). A contract
  test holds each rule and each sensor a `NUC-` ADR names in its Applies to, Decision, or
  Enforcement, a sensor as `nuc sense <name>`, to name that ADR, but for the pairs
  `tests/contract.nuc-decides` lists with their reasons. Where a tree
  holds the file of a successor `explain::SUCCESSORS` lists, the shell's `cited` moves `nuc`'s own
  citations of the old ADR in the rules' findings and refusals to it, each the identifier followed
  by a clause; the identifier alone, as a finding quotes it from the tree, stays. `nuc explain`
  answers for the successor as for the old ADR, up to the last clause they share. A second table,
  `explain::MOVED`, lists each moved clause `nuc` cites, with its bold title and its `OPS-` home,
  and `explain::MOVED_WHOLE` each such `NUC-` ADR moved whole. Where the tree holds the base list
  and its `NUC-` ADR holds no line `n. **<title>.**` in its Decision, `cited` moves a citation of
  the clause, and `(<NUC>)` of an ADR moved whole, to the home; it reads that ADR through the tree
  once per run, and only for a message that cites it. The rows go first, then the successors. A rule
  of a moved clause names both homes in its `decides`, so `nuc explain` answers for either. A
  moved bullet of a clause that stays has no row: its sensor, `review-binding`, keeps its citation
  and only adds the home to its `decides`
  ([API-citations-name-the-clause-home](adr/API-citations-name-the-clause-home.md)).
  `explain::decided_clauses` is that reading of the clauses a `NUC-` ADR holds, and
  `explain::clauses` that of the clauses a citation names; the rule `docs/adr-clauses`, off until
  `nuc.toml` names it, shares both to fail a citation outside `docs/adr/` of a clause the tree's
  file of the ADR lacks
  ([API-clause-citations-name-held-clauses](adr/API-clause-citations-name-held-clauses.md)).
  Since template release v0.19.0 deleted the old ADR's file from this repository, the source spells
  it in two parts, `explain::HOOKS_RUN_NUC` for a message and the macro `hooks_run_nuc!` for a
  `decides` entry, and the rules that cite it import them from `src/explain.rs`. The source spells
  the budget ADR in two parts as well, `budget::ADR`, and `src/upgrade.rs` and
  `src/setup/close.rs` each spell the path of its file once more.
- **Formats** — `src/format.rs` turns what a run of `nuc check` decided into its standard output:
  the lines of API-command-line-explains-clauses, one JSON document, or one SARIF 2.1.0 log, without
  a crate and byte for byte the same for the same findings
  ([API-output-formats-carry-reason](adr/API-output-formats-carry-reason.md)).
- **Hooks** — `src/hook.rs` decides what each git hook of the template decides, from the git state
  the shell reads in `shell::hook`, which finds each hook in its one table `HOOKS`, and holds the
  `hook/` rules, `hook::ALL`, which `nuc check` knows and runs never. The reference shims under
  `shims/`, in POSIX sh, hand each hook to `nuc hook <name>` and have `nuc gate` run the hook's
  check where it answers 3, `--changed` for the list or `--only "Documentation consistency"
  --verbose` for the documentation check, and that check where `pre-commit` answers 4. A hook runs
  a check only on a tree with a `nuc.toml`
  ([API-pre-push-names-uncommitted-paths](adr/API-pre-push-names-uncommitted-paths.md)). Every hook
  reads the README first, through `placement::refused`, and refuses a tree below
  the floor with exit 2 before it reads `nuc.toml`, its key `hook/run:floor`, one for every hook;
  `reference-transaction` asks only where `main` moves, so that `git fetch` keeps working
  (API-floor-at-v0-16-0). Without `nuc` a shim decides in sh,
  with git alone: it refuses what would change `main`, passes the rest with a warning, and runs no
  check. Each refusal and each warning of a shim's own ends in its key,
  `shim/<hook>` or the `hook/` rule of a red check
  ([API-pre-push-names-uncommitted-paths](adr/API-pre-push-names-uncommitted-paths.md)). The rules
  of `hook::ALL` decide every release from the floor on alike and read none. `hook/push-fixups`
  refuses on every tree where it is on, and reads no README;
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
  `git::blob_at` reads a blob at a revision, and `git::file_at` one of a regular file alone,
  telling a path the commit lacks from an object a partial clone lacks, which is not decided
  ([SEC-git-transport-on-users-route](adr/SEC-git-transport-on-users-route.md)); and
  `git::diff` starts every diff, `diff-tree`, and `log -G` with `--no-ext-diff` and
  `--no-textconv`
  ([SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md));
  and `git::environment_driver` reads, once a run, whether the caller's environment names a filter,
  a diff driver, or an external diff that the cleared git does not see: `nuc check` and every
  sensor are then not decided, and `nuc hook pre-push` runs the checks.
  Its `Tree`, in `shell::tree`, reads every file and lists every directory the rules need, each
  resolved through one function that refuses a path outside the repository, and refuses as well, as
  not decided, one the bash would read differently from its bytes alone. `shell::cited` lists the
  paths git tracks for `docs/adr-applies-paths`, and for `docs/cited-commits` reads the tracked
  documents under `docs/` and asks git which object each word names, whether `HEAD` reaches each
  commit, and whether the clone is shallow; the rule takes the answers as values
  ([API-cited-commits-reachable](adr/API-cited-commits-reachable.md)). `shell::hook` reads
  `nuc.toml` and the README through the `Tree` as well; the two files of the green-tree record and
  the sides of a merge, at the paths git gives, it reads in the two functions
  `tests/functional_core.guarded` names for them. It writes, renames, creates, and removes only in
  the functions `tests/functional_core.writers` names, each inside the repository or its git
  directory (Q-8); `git merge-file` writes ours for the merge driver. `shell::whole` is the one
  writer of a file of the working tree whole, which `nuc blobs`, `nuc budget --lower`, and `nuc
  setup --close` share: it makes the file beside anew, never through a link or over a path that
  stands there, and renames it over the file.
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
  the GitHub adapter's `scripts/host/github/sensor-action-refs.sh` among them as action-refs, each a
  module beside it, as `src/sense/revision_due.rs`: a function to the report the bash sensor of the
  tree's release writes on the standard output, byte for byte, or a refusal keyed
  `sense/<name>:<reason>`. `src/sense/repo_settings.rs` takes as values what `gh` answered to the
  script's calls and the text of `CONTRIBUTING.md`, and reads no JSON; `shell::sense` asks `gh`
  through `shell::gh`, and no list of `nuc gate` runs it. Beside them stand the sensors of
  `nuc`'s own that `sense::OWN` names: no bash, no parity row, and from the floor on.
  `sense::citations::report` takes the markers, the record, and the base as values, and reads them
  as traceability/coverage does
  ([API-sensors-ported-pass-take-ups](adr/API-sensors-ported-pass-take-ups.md)).
  `sense::adr_text::report` asks git through `adr_text::Repo`, since the files it reads depend on
  the changes of each commit of the range
  ([API-adr-text-holds-accepted-text](adr/API-adr-text-holds-accepted-text.md)). Six
  of the ported take only the values the shell gathered: binding-adrs takes the file and the diff of
  each path `binding_adrs::checked_paths` names, and the file of each ADR `binding_adrs::superseded`
  names, which the shell reads before the report, and for its own `--adr` the files of the ADRs
  named ([API-binding-adrs-prints-compact](adr/API-binding-adrs-prints-compact.md)); rule-load takes
  the text of `AGENTS.md`, the report of the port of binding-adrs, and the skills. review-binding
  asks git through a trait, below, since each of its questions depends on the answer before, and so
  does plain-rules through `plain_rules::History` for the history of a project ADR, which its bash
  reads commit by commit until one has the ADR proposed, and revision-due through
  `revision_due::History` for the history of the closed specs, which its bash reads spec by spec,
  each read named by the answer before, and work-measures and release-notes through
  `work_measures::History` and `release_notes::History`, which extend `change::Merges`, since they
  find the hand-off commit of each merge's branch commit by commit, and adr-text through
  `adr_text::Repo`; their cores read no file and run
  no process. `shell::sense` answers each of these traits with one adapter, `SensorGit`. It holds
  the tree and the name of the sensor it refuses for, and the inputs only some sensors need: the
  change for plain-rules and the hand-off for review-binding. It keeps one helper for each way a
  bash sensor reads git's exit: refused on any exit but 0; read by the exit alone; its output read
  where git exits 0, none on any other exit; its output read whatever git exits with, refused where
  git failed after it wrote; and `merge-base` read as none where it exits 1 without output, refused
  on any other failure, as release-notes reads `merge-base --is-ancestor` too. release-notes finds
  the last release beside `main`, and reads `docs/budget.txt` at it and at `HEAD` through git, a
  regular file alone, for the release sum its core prints after the merges
  ([API-release-notes-sum-the-budget](adr/API-release-notes-sum-the-budget.md)). The *Core* of
  [API-sensors-ported-pass-take-ups](adr/API-sensors-ported-pass-take-ups.md) allows
  that where gathering up front would read more than the bash and no value of the core can tell the
  shell what to read; `tests/functional_core.rs` holds that only the shell implements a trait of the
  sensors' core. The sensors that read a change share one resolution of it, as the bash's share
  `resolve_change`: `src/sense/change.rs` reads the base and the head they were given, and
  `resolve_change` in `shell::sense` asks git for the commits; a change without a head ends in the
  working tree, its untracked files included. Their diffs against the working tree run with every
  filter driver of the repository neutralized and look into no submodule's working tree (Q-7,
  [SEC-repository-commands-neutralized-in-submodules](adr/SEC-repository-commands-neutralized-in-submodules.md)).
  Where that could change what they report, they refuse: plain-rules a file of rules under a filter
  and a rename a filter could pair otherwise, binding-adrs a path under a filter whose stat differs
  from the index or that is racily clean, its modification time no older than the index's in whole
  seconds, in the repository or in a submodule checked out, whose status git asks with every filter
  of each neutralized. A path whose hunks decide a report and that the bash's git reads through a
  textconv driver or a diff command the configuration sets, or through `diff.external`, is refused
  as well: in tests-kept every path its diff does not leave out, in plain-rules a file of rules and
  the path it was renamed from, in binding-adrs a path named with checks, and in revision-due the
  overview under a textconv driver, the one driver its `log -G` runs. A submodule the change moves
  where `diff.submodule` reads `diff` or `log` is refused in tests-kept and, where checks name it,
  in binding-adrs. review-binding asks git what each answer leads it to, as its bash does, so its
  core asks through the trait `review_binding::Repo`, which `shell::sense` answers with git; its
  diffs compare commits and read no working tree, and its hand-off is a file named from where `nuc`
  runs. One named in the repository, or by way of a link the repository carries, is read through the
  tree, which refuses a link that leads outside; one named elsewhere is read where it lies. The
  hand-off is a commit, and no file is read: `change::handoff` asks for the merge base and the
  commits of the range through the trait `change::Merges`, which `review_binding::Repo` extends, and
  `change::find_handoff` finds the hand-off by its trailers through `change::Log`, which `Merges`
  extends and which asks `git log` commit by commit, as `find_handoff` of the template's
  `scripts/lib/git.sh` does. `change::merge_name` names a merge as `merge_name` does, and
  `change::merged_handoff` finds the hand-off commit of the branch a merge merged, for work-measures
  and release-notes. `shell::sense` reads `nuc.toml` as `nuc check` does, the README's release line,
  the files of the tree, and git as the bash asks it, and writes the report. A tree below the floor
  is refused through `placement::below_floor`, with the key `sense/<name>:floor`; every sensor
  reports alike from the floor on ([API-floor-at-v0-16-0](adr/API-floor-at-v0-16-0.md)). For
  rule-load, `rule_load::report` takes the report of `nuc`'s port of binding-adrs as a value, and
  the shell runs no script of the tree and compares no blob. It exits 2 where the port refuses
  ([API-sensors-ported-pass-take-ups](adr/API-sensors-ported-pass-take-ups.md)). The
  one ported sensor that needs a process other than git, and the network with it, is
  repo-settings, through `shell::gh`; red-commits, which runs the checks of each commit, is not
  ported
  ([API-sensors-ported-pass-take-ups](adr/API-sensors-ported-pass-take-ups.md)).
- **Upgrade** — `src/upgrade.rs` decides the take-up of a template release
  ([API-upgrade-names-what-it-leaves](adr/API-upgrade-names-what-it-leaves.md)):
  from the README the old and the new release, or a refusal keyed `upgrade/run:<reason>`; from the
  trees of both and of `HEAD`, each path with its kind and object, a plan of writes, deletions, and
  judgments, the findings of `upgrade::ALL`; the plan settled against what the working tree holds at
  each path and each directory above it, read by the shell without following a link, with each entry
  below a directory at a path to write, listed the same way; the guards of a path, as git's
  `verify_path` refuses it with `core.protectNTFS` and `core.protectHFS` on; the README the release
  line is spliced into, the project's or the new release's where the plan writes it, or a refusal
  where the plan deletes it; the paths the summary counts, each once; the deletions dropped where a
  line of an own script sources the file, each line a judgment, its commands split by
  `src/upgrade/sourced.rs`, and a file kept so that only check tables the plan leaves out of
  `nuc.toml` named a judgment `unlinted`, by `src/upgrade/checks.rs`; the `git merge-file` command
  a judgment `both` names; the pins of the nuc Action below the minimum the plan leaves, read in
  the workflows by `src/upgrade/action.rs`; each line of a file neither release holds that names a
  path the release deletes, read by `src/upgrade/named.rs` from the tree as the plan leaves it
  ([API-upgrade-names-what-it-leaves](adr/API-upgrade-names-what-it-leaves.md)); the hooks' blob
  list written by the core of `nuc blobs` where the plan
  writes the hooks it names; the checks of `nuc.toml` that name a file the plan deletes, edited or
  judged by `src/upgrade/checks.rs`, which reads the file by its lines as `config` does;
  `nuc.toml` decided by its parts in `src/upgrade/toml.rs`, its `rules` merged three ways, its
  `minimum` as one value, its setup tables left out of a project without `TEMPLATE-SETUP.md`, as
  the setup parts `plan` leaves out and lists, each check table the release drops left out where
  the project kept it as the old release had it, and the project's own tables after the release's
  text; in such a project, at a take-up of a release without the template's budget ADR, the budget
  list `docs/budget.txt` deleted before the guard that skips a path the release left, and judged
  only where `HEAD` holds a link or a submodule there
  ([API-upgrade-names-what-it-leaves](adr/API-upgrade-names-what-it-leaves.md));
  each line of a file outside the base that names a `NUC-` ADR the old release has and the new
  release lacks, read as the rule `docs/adr-refs` reads a reference;
  and whether the take-up skips a release. A project whose README names a release before v0.16.0 is
  refused with `upgrade/run:old`, and one with `scripts/check-all.sh` with `upgrade/run:floor`, each
  naming `nuc` 0.15.0, which takes it up to v0.16.0
  ([API-upgrade-names-what-it-leaves](adr/API-upgrade-names-what-it-leaves.md));
  the rule `upgrade/runner` stays known, since a key is stable once listed, and reports nothing.
  `shell::upgrade` reads the trees and the blobs through git, refuses before the first write, and
  writes the plan in `write_plan`, the one writer of the take-up, naming what it wrote where a write
  fails after the first. The rules and the plan of `src/upgrade.rs` are the third kind of decision
  beside the rules and the hooks
  ([ARCH-rules-hooks-plans-with-findings](adr/ARCH-rules-hooks-plans-with-findings.md)).
- **Blobs** — `src/blobs.rs` turns the bytes of a blob list and the blobs git computed into the
  new bytes of `docs/adr/NUC.blobs` or `.githooks/nuc.blobs`, with no effect, and keys each refusal
  `[blobs/run:<reason>]`
  ([API-blob-lists-written-and-pinned](adr/API-blob-lists-written-and-pinned.md)). `shell::blobs`
  finds the
  root, reads the list and the files it names through the tree, has git hash them as
  `docs/base-blobs` and `hooks/pin` do, refusing one under a filter, and writes the one file in
  `write`, which `shell::budget` shares. It refuses a path that stands beside the list, and
  writes through `shell::whole`.
- **Budget** — `src/budget.rs` reads the list of counts and the items of the rule text for the
  rules `budget/list` and `budget/size`, and `budget::lower` turns them into the new bytes of
  `docs/budget.txt` with no effect
  ([API-budget-silent-on-derived-trees](adr/API-budget-silent-on-derived-trees.md)).
  `shell::budget` refuses the tree where `nuc check` does and without `TEMPLATE-SETUP.md`, reads
  the list and its items through the tree, prints the rises as the two rules give them, and writes
  the list through no symbolic link.
- **Remap** — `src/remap.rs` ports `.agents/skills/normalize/remap.sh` of template release v0.17.0
  with its contract
  ([API-remap-lists-what-it-leaves](adr/API-remap-lists-what-it-leaves.md)): it reads
  the arguments, judges the map into one refusal line per bad line, and rewrites the bytes of one
  file as the script's awk program does under `LC_ALL=C`, match by match, with the moves `--check`
  lists, the references left for the hand, and the citations of a section of an ADR moved whole,
  listed to read, or kept and listed as left where a section line of the map marks the section.
  `Map::holding` marks the lines of a `NUC-` ADR that also move under `docs/adr/`, by the files
  the shell lists, and those whose new file the tree lacks, which move nowhere and are listed as
  left. `Map::accepting` marks the accepted project ADRs they move in, in each file and in its row
  of the index. `shell::remap` reads the map from the working directory in `read_map`, and in
  `read_files` the tree's files as `git ls-files` lists them, each it does not skip through the
  tree. It reads every status before it rewrites a file, and writes those the core changed in
  `write_file`, after every file was read. It reads no `nuc.toml`, prints on the streams the
  script prints on, the citations of a section after the references left, ends the standard error
  of a run without `--check` with the closing line of `remap::closing`, and exits 0, 2, or 1 as
  the script does. `nuc gate` never runs it.
- **Setup** — `src/setup.rs` is the core's part of `nuc setup`, which does the template setup's
  two acts as its two setup scripts of v0.18.0 did
  ([API-setup-close-removes-budget-list](adr/API-setup-close-removes-budget-list.md)): it reads
  the arguments, words the refusal of a tree that still ships a script, and turns what `nuc check`
  writes on the view without `TEMPLATE-SETUP.md`, `nuc.toml`, the specification, and the overview
  into the lines of `--open`, as the core's script's grep, awk, and sed keep them. It names no
  file of the host. `src/setup/github.rs` is the GitHub adapter's part: step 6, read from the
  README and `checks.yml` as the adapter's script's awk reads them. `shell::setup` refuses a tree
  that holds either script by a test of existence before it reads anything else, runs the rules
  in-process on `Tree::without`, a view whose reads, tests, and git listings answer the setup file
  as missing, and a link to it as dangling, as on a copy without it, so that nothing is copied or
  written (Q-8), and prints the core's lines, then the adapter's where the tree holds `.github/`.
  `src/setup/close.rs` plans the core's part of `--close` from values: the README,
  `CONTRIBUTING.md`, `nuc.toml`, the listing of `docs/plan/` and `docs/backlog/`, and the paths the
  commit of the setup file added, and whether something stands at the template's budget ADR, read
  without following a link. It returns the removals and the rewritten files as a plan, as the
  core of `nuc upgrade` does; the removal of `docs/budget.txt`, where nothing stands at the budget
  ADR, is its last step and prints no line
  ([API-setup-close-removes-budget-list](adr/API-setup-close-removes-budget-list.md)).
  `src/setup/github.rs` plans the adapter's part, the removal of the issue template for findings.
  `shell::setup` reads those values and adds the adapter's plan where the tree holds `.github/`.
  It refuses each path of either that resolves outside the repository, and each path that stands
  beside a file it edits, and then writes both in order, so a refusal of either part writes
  nothing. It writes each file through `shell::whole`.
- **Branch** — `src/branch.rs` lists the subcommands of `nuc branch`, `branch::ALL`, each the port
  of one of the template's git workflow scripts and a module beside it, as `src/branch/drop.rs`
  ([API-command-line-explains-clauses](adr/API-command-line-explains-clauses.md)).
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
  ([SEC-branch-driver-and-identity](adr/SEC-branch-driver-and-identity.md)).
  Before the rebase, `src/branch/ready.rs` also refuses a hand-off without the five sections in
  their order, where the merge base or `origin/main` holds the template's ADR of the sections
  accepted ([API-ready-judges-base-and-main](adr/API-ready-judges-base-and-main.md)), and one
  without a single trailer `Lane:` or with a lane below the higher one `[lanes]` of the
  `nuc.toml` at the merge base and at `origin/main` call for by the paths of the branch, where
  either holds the template's ADR of the lanes accepted
  ([API-ready-judges-base-and-main](adr/API-ready-judges-base-and-main.md)); `nuc explain
  branch/ready` gives both. What the branch does to those files changes neither check.
  `nuc branch claim` writes the one commit `nuc` writes for a remote, and refuses before it a
  committer git does not know and a signer the clone names where the push is to be signed. Its push
  goes to the one URL the checks resolved, or is refused. `ready` also refuses a Measures line
  ending in `tokens -` where `shell::measure::branch_tokens`, `nuc measure`'s own reads, finds
  requests of the branch. `nuc branch handoff`, in `src/branch/handoff.rs`, ports no script: its
  `handoff::Repo` extends `ready::Repo`, and it writes the hand-off from a draft after it judged
  the message with `ready`'s own functions. It takes the seconds from the record `nuc gate` writes
  of a run that passed on a clean tree, `nuc/gate-last` in the worktree's git directory, and the
  tokens from `branch_tokens`. It writes the commit by `commit-tree` and moves the branch by
  `update-ref`, so no hook runs
  ([API-branch-handoff-fills-measures](adr/API-branch-handoff-fills-measures.md)).
- **Gate** — `src/gate.rs` decides `nuc gate`
  ([API-gate-runs-lists-per-release](adr/API-gate-runs-lists-per-release.md)): its plan and its
  report, its unit tests in `src/gate/tests.rs`. Which list a run takes is `lists::source` of
  `src/gate/lists.rs`, once `placement::refused` kept the tree: the list of the release the README
  names, read as the latest `nuc` carries at or before it, or for `unreleased` the newest; a tree
  whose README names no release `nuc` can place is not decided. An entry of a list is a label and a
  port of the table `PORTED`, `List::plan` plans each in-process, and an entry of rules names those
  `nuc.toml` leaves off, or is skipped where it leaves all of them off. `lists::LISTS`, what the
  binary carries, holds the list of v0.16.0, the earliest release `nuc` decides, which is the list
  of v0.15.0, the first release without `scripts/`, and the list of v0.17.0, built from it as a
  constant without `docs/check-lists` in the entry `Documentation consistency`; its unit tests in
  `src/gate/lists/tests.rs` hold the first to the last runner, the template's at the commit of the
  copies, kept as `tests/runners/check-all.v0-15-0`, and the second to the first but for that rule
  ([API-gate-runs-lists-per-release](adr/API-gate-runs-lists-per-release.md)). The lists are a
  constant of the core, and no variable or option hands the gate one, since a caller could then
  choose what the gate runs. The table `PORTED` maps each check to its rules: the documentation,
  traceability, Dev Container, hooks pin, budget, and boundary checks and the GitHub adapter's
  check; each sensor to its name in `nuc sense`, whose arguments `sense::takes` accepts; and the
  fixups check to `gate::fixups`, on the commits of a pull request into `main` that `git::subjects`
  lists, as it does for `hook/push-fixups`, each fixup a finding `history/fixups` that no `nuc.toml`
  lists, and to a pass that runs no process without one
  ([API-gate-runs-lists-per-release](adr/API-gate-runs-lists-per-release.md)), the table naming no
  release by a literal. The report of a run on the standard error is worded as the last runner
  worded it; under `--findings`, `gate::Report` leaves out a check that passed and skipped nothing,
  and a sensor that did not fail and reports no finding
  ([API-gate-findings-shows-sensor-findings](adr/API-gate-findings-shows-sensor-findings.md)).
  `shell::gate` reads `nuc.toml` through the `Tree` and runs the checks of the plan side by side, as
  many at once as `gate::jobs` reads from `NUC_GATE_JOBS`: in-process on a thread each, through the
  run `nuc check` makes or the one `shell::sense::sensed` makes for `nuc sense`, or as the program
  of a declared check; the findings and the report follow the order of the list, each check's
  written through `gate::Report` once it and every check before it have ended. While it runs, it
  holds a lock, a directory in the common git directory or where `NUC_GATE_LOCK` names, whose file
  the platform locks and releases when the process ends, with the holder's process id beside it; a
  run beneath the holder takes none. It installs no signal handler: Ctrl-C reaches its programs
  through the foreground process group, and the next run takes over the `pid` file a killed run
  leaves. A program that has exited takes no place while the run awaits the rest of its output. No
  module of `src/` uses `unsafe` or declares a foreign function
  ([ARCH-rules-ported-gh-for-settings](adr/ARCH-rules-ported-gh-for-settings.md)). Beside
  `shell/gh.rs`, which starts `gh` for `nuc sense repo-settings` alone, it is the one module of
  `nuc` that spawns a process other than git
  ([SEC-checks-and-gh-spawned-directly](adr/SEC-checks-and-gh-spawned-directly.md)): after the
  list, the program of each check `nuc.toml` declares, found on the first absolute entry of the
  `PATH` that holds it, `.exe` appended on Windows, spawned directly from the root with its
  arguments, without the variables `git rev-parse --local-env-vars` names, its output kept in one
  pipe and passed on as bytes. `src/config.rs` reads the `[[check]]` tables, refuses a program or an
  argument the ADR refuses, and alone builds a `config::Declared`, whose program is the one name
  `shell::gate` resolves; the structural tests hold both. `gate::declared` puts the checks after the
  list, each that no step of `checks.yml` runs failed with the finding of `checks/declared` instead
  of run, and `gate::clash` refuses one with the label of an entry of the list, or with the label
  `split_check_lists` gives. Both rules decide a gate step by `check_lists::gate_run`, which reads
  the `run:` in YAML quotes or as a block of one line and holds the one reader of the `--only`
  grammar. With `--only`, `gate::only` refuses a label no check or two checks carry, and the shell
  keeps the checks of the plan of the whole list it names. Without `--ci` it leaves out each
  declared check but the one selected; beside `--ci`, where `--only` may stand once or more,
  `gate::held` still holds each declared check it leaves out to `checks.yml`, and
  `gate::lists::split_check_lists` adds `github/check-lists`, so that each gate job of a split finds
  a check no job runs. On a tree without `.github/`, which `Tree::has_adapter` tests for and
  `CheckLists::without_adapter` carries, `gate::unheld` runs each declared check held to no step,
  the rules of `check_lists::WITHOUT_ADAPTER_RULES` report nothing, and `nuc check` and `nuc gate`
  write the note of `check_lists::without_adapter_note` once. `--changed`, and `--ci` without
  `--only`, select no check: every entry and every declared check runs.
- **Binary** — `src/main.rs` calls the shell and nothing else.
- **Table runner** — `tests/tables.rs` builds the tree of each case of the template's fixture
  tables, copied under `tests/tables/` from the last runner of v0.15.0 and pinned by their blobs in
  `tests/tables.blobs`, the record of the bash since the parity harness is retired, runs `nuc
  check` on it, or `nuc sense plain-rules` for the sensor's table, and compares the exit and the
  keys and subjects each case expects; a case that does not agree stands in `tests/tables.cases`,
  pending on the ticket that ports it, not ported,
  or decided by an ADR in force
  ([TEST-copied-tables-record-the-bash](adr/TEST-copied-tables-record-the-bash.md)).
- **Release tooling** — `release/` builds a binary per target, writes `SHA256SUMS`, checks the
  trigger tag against the crate's version and the release tags, writes the release commit, and
  moves the major tag;
  `release/install-nuc.sh` is the installer the Action runs, of which `hivevm/features` carries a
  copy, and refuses a binary whose checksum differs. The tag, the asset names, `SHA256SUMS`, and
  the attestations are the interface `hivevm/features` takes a release by, which changes only with
  a major release ([OPS-release-tag-on-pinned-commit](adr/OPS-release-tag-on-pinned-commit.md)).
  `scripts/test-release.sh` tests the tooling, as a check `nuc.toml` declares and in the release
  workflow before each build;
  `release-test.yml` builds every target on a pull request that changes it, and publishes nothing.
- **Action** — `action.yml` installs the `nuc` of the release its release commit carries and runs it
  with its input `args`; at any other commit the installation fails and nothing runs.
- **Gates** — this repository's own gates are `nuc gate` and the hooks under `.githooks/`. The
  hooks are the reference shims of the release that `.githooks/nuc.blobs` pins, and the rule
  `hooks/pin` fails on a hook that differs from its blob. The hooks run a released `nuc`, never the
  one being built ([SEC-gates-run-a-released-nuc](adr/SEC-gates-run-a-released-nuc.md)), and
  without one they only guard `main`. They run `nuc gate`, which runs the list `nuc` carries for
  the template release the README names: the rules `nuc.toml` turns on, in-process, and the checks
  its `[[check]]` tables declare, each a program with its arguments and no shell. The tables hold
  this project's own checks, the list carrying the template's, each under the label its line of
  the runner had
  ([OPS-toolchain-checks-held-without-parity](adr/OPS-toolchain-checks-held-without-parity.md)). CI
  runs `nuc gate --verbose --ci` in the one job `checks` of `checks.yml`, where a declared check
  counts by that step. That job installs `nuc` by `release/install-nuc.sh` from the `SHA256SUMS`
  and `VERSION` of one release committed under `release/gate/`. The Dev Container installs it by
  the Feature `ghcr.io/hivevm/features/nuc`, which its lock pins. The four workflows that are no
  gate stand under `not_gates` of `nuc.toml`. One of them, `parity-and-platforms.yml`, its name
  kept from the parity harness it ran, runs beside the job what does not fit one job on Linux:
  `scripts/check-build.sh` on Linux arm64 and Windows. Each of its check runs is a required check.
  On macOS, the build job of
  the release workflow and of `release-test.yml` runs `scripts/check-build.sh` before it builds
  the binary. Two libraries of the template stay at v0.14.5 under `scripts/lib/`, `check.sh` and
  `git.sh`, since the own scripts source them; the others come from `.agents/lib/`, which
  template release v0.19.0 deleted and this project keeps as its own.
  Besides `scripts/check-build.sh`, these checks are this project's own:
  `scripts/check-compose.sh`, the development stacks under `.devcontainer/`;
  `scripts/check-git-settings.sh`, the four git settings of the Dev Container in one command;
  `scripts/check-deps.sh`, cargo-deny and cargo-audit; the table `Own ShellCheck`, ShellCheck
  on every shell script, hook, and shim of the repository by its `files`; the table
  `github: action-refs`, the actions pinned by SHA through `nuc sense action-refs --require sha`
  ([SEC-action-shas-declared-in-toml](adr/SEC-action-shas-declared-in-toml.md)); under
  `.github/scripts/`, `check-macos-floor.sh`, no macOS step
  that runs a script sourcing `lib/bash.sh`, and `check-workflows.sh`, the workflows'
  credentials; and these two:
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

  Three sensors are this project's own too. `scripts/sensor-unrun-lines.sh` runs the suite under
  cargo-llvm-cov and names each line a change adds under `src/` that no test runs, and fails on none
  of them ([OPS-unrun-lines-sensor-in-toml](adr/OPS-unrun-lines-sensor-in-toml.md)). The Dev
  Container and the job `checks` install the cargo-llvm-cov it runs by
  `.devcontainer/install-cargo-llvm-cov.sh`, which pins it by checksum.
  `scripts/sensor-surviving-mutants.sh` runs cargo-mutants over the same change and names each
  mutant that survives the tests
  ([DEV-mutants-sensor-runs-on-instruction](adr/DEV-mutants-sensor-runs-on-instruction.md)).
  It costs a run of the tests per mutant, so the `review` skill names it as a step, and no gate
  runs it. Its copies, build, and output stand under `target/mutants/`. The Dev Container alone
  installs its tool, by `.devcontainer/install-cargo-mutants.sh`. `scripts/sensor-short-lines.sh`
  names each line a change adds that ends before a word that would fit, in prose and in comments,
  and fails on none of them
  ([OPS-short-lines-sensor-in-toml](adr/OPS-short-lines-sensor-in-toml.md)).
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
  3. its row in `tests/releases.tsv`, the function it ports, or several,
     and the releases it changed at.
- **The test pattern** — `tests/check.rs`: a fixture repository built through git by
  `tests/support/`, whose `Fixture::new` turns `core.autocrlf`, background maintenance, and the
  file-system monitor off in the repository's own configuration, `nuc` run on it as a process under
  a cleared environment whose `HOME` is an empty directory of the test process's own
  ([TEST-fixtures-keep-own-home](adr/TEST-fixtures-keep-own-home.md)), and its exit code and output
  asserted. Of the parent's variables it passes `PATH` and `SystemRoot`, and in a build with
  `cfg(coverage)` `LLVM_PROFILE_FILE` as well, so that the `nuc` a test runs writes its profile
  where cargo-llvm-cov reads it, not into the fixture
  ([OPS-unrun-lines-sensor-in-toml](adr/OPS-unrun-lines-sensor-in-toml.md));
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
  rule IDs that stay (G-6), with the cases of the template's self-tests of the repository
  settings sensor, against the stand-in of `gh` that `examples/gh_stand_in.rs` builds on every
  platform of Q-4, and of the two setup scripts, in `tests/contract/repo_settings.rs` and
  `tests/contract/setup.rs`. `tests/formats.rs` and `tests/measure.rs` run `--format` and
  `nuc measure` end to end, `tests/remap.rs` runs each case of the template's `test-remap.sh` of
  v0.17.0 against `nuc remap`, and `tests/git_cli.rs` runs git under the cleared environment against
  the keys `tests/git_cli.neutralized` lists; `tests/fixtures.rs` runs the fixture helpers under a
  decoy environment; `tests/devcontainer.rs` reads the Dev Container's definition; and the
  fixtures of `nuc branch` are built by `tests/support/branch.rs`. `tests/hooks.rs` runs the shims
  through git with the built `nuc` or a stand-in, and calls `nuc hook` directly for every shim, on
  every platform of Q-4 (G-2, G-3, G-5, Q-1, Q-7 to Q-11). The tests of `nuc gate` in
  `tests/contract.rs` and `tests/hooks.rs` build their trees through `tests/support/gate.rs`, a tree
  of v0.16.0 without `scripts/`; the last runner's copy under `tests/runners/`, held to its blob,
  is the one copy of a template script they keep. The hooks of `nuc` 0.15.0 under
  `tests/shims/v0-15-0/`, held to their row of `pin::SHIMS`, stand for a release older than the
  running `nuc` in `tests/check.rs` and `tests/tables.rs`, since CI checks out no tags. A copy
  holds a mark in place of each citation of an ADR this repository's record lacks or superseded,
  which `tests/support/gate.rs` restores.
  `tests/declared_steps.rs` holds that each declared check that runs cargo names no toolchain and
  that the step `nuc gate` of the job `checks` of `checks.yml`, which runs it, stays at the root on
  the pinned toolchain
  ([OPS-toolchain-checks-held-without-parity](adr/OPS-toolchain-checks-held-without-parity.md));
  it reads the workflow through `checks_declared::read`, the reading `checks/declared` decides on.
  `tests/adr_citations.rs` fails on a citation of a superseded or rejected ADR outside `docs/adr/`
  and `docs/plan/`, but where its list `tests/adr_citations.template` names it.

## How it runs

The few paths worth following end to end, such as a request, a job, or a build, and where state
lives between them. Only what a newcomer would otherwise reconstruct from code.

`nuc check` finds the root of the working tree with `git rev-parse --show-toplevel`, refuses a
tree below the floor before anything else, reads `nuc.toml` there and selects the rules it turns
on, and reads the inputs those rules name and no others: `README.md` and the release it carries,
`CONTRIBUTING.md`, the record under `docs/adr/`, the text files git lists, without the hooks
`.githooks/nuc.blobs` pins, the targets of relative links, `AGENTS.md`, the workflows and
scripts, the Project Layout's paths, the skills and their pointers, the identity files, the
attributes that mark a file generated, the specification, the files that carry a `Verifies:`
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
release, a tree below the floor or a tag past the range of a version, whatever rules are turned
on, an input that resolves outside the repository, one the bash would read otherwise, a release a
rule that checks by it cannot place; after the rules run, before any finding is printed, for a
rule's own refusal, for a finding a rule reports under another rule's ID, and for a finding that
names a path of no UTF-8. A panic ends it with exit 101, non-zero as well (Q-1). Nothing is written
and no state is kept between runs.

`nuc gate` finds the root, refuses a tree below the floor, reads `nuc.toml` and the README's
release, and takes the list `nuc` carries for that release, as `lists::source` decides. It plans
each entry in-process and adds each declared check after the list. It holds its lock while the
checks run, as many at once as `NUC_GATE_JOBS` says, reports in the list's order on the standard
error, and exits 1 where a check fails. `--ci <target> <base> <head>` hands each range word its
part of the range and judges the fixups of a pull request into `main`; an empty target, as on a
push, passes no range. `--only <label>`, once or more beside `--ci`, runs the entries and declared
checks of those labels alone, and `gate::held` still holds every declared check to `checks.yml`;
on a tree without `.github/` the rules of the adapter report nothing, and the run says so once.
`nuc sense <name>` refuses a tree below the floor, for a sensor it ports, before it reads
`nuc.toml`; it then places the tree for a sensor as `src/placement.rs` decides, gathers its
inputs, or answers its core's questions through `SensorGit`, prints the report byte for byte, and
exits 1 where a sensor given `--require` fails.

`nuc hook pre-commit` runs in the directory git runs the hook in. Without `nuc.toml` every `hook/`
rule that ports a bash hook is on, and `hook/push-fixups` is off; with one, it is read as
`nuc check` reads it and its list governs. Where git hands it a git directory other than the one it
finds from there, it does not decide. Like every hook, it first refuses a tree below the floor
with exit 2, reading the README and testing whether `scripts/check-all.sh` exists; a README it
cannot read is not decided. It asks git for the branch and `MERGE_HEAD`, tests whether `nuc.toml`
exists, and exits 1 with a finding at `refs/heads/main` on `main`; 1 as well on the commit that
concludes a merge on a `feat/` branch; 3 on the commit that concludes any other merge where the
check runs; 4 on any other commit with a `nuc.toml`; and 0 otherwise. The shim runs the check on 3
and the documentation check on 4, with git's local variables unset, and refuses on red.
`nuc hook pre-merge-commit` refuses a merge on `main`, and one on a `feat/` branch as well, and
answers 3 on any other merge whose work tree has a `nuc.toml`, where its rule is on; its shim runs
that check.
`nuc hook pre-push` reads git's refs from the standard input, refuses a push to the remote's `main`,
and, where `hook/push-fixups` is on, refuses each fixup a ref bound for `main` sends, whatever the
record holds and whatever release the README names. It reads
the commits with one `git log` a ref, bounded by `origin/main`, else `main`, and does not decide
where the sent object or the bound names no commit the repository has, or git cannot list them. It
passes a push that only deletes, and passes a push whose tree of `HEAD` `checks-green-trees` of the
common git directory holds, unless the working tree cannot be told clean. Otherwise, where a
`nuc.toml` lies in the work tree and `hook/push-checks` is on, it refuses a working tree with
uncommitted paths as `[hook/push-checks:dirty]`, naming the first 20 and counting the rest
([API-pre-push-names-uncommitted-paths](adr/API-pre-push-names-uncommitted-paths.md)); it writes
the tree of a clean `HEAD` to `checks-pending-tree` of the worktree's git directory, with the run
its shim names in `NUC_HOOK_RUN`, and answers 3; its shim runs the checks and, on green,
calls `nuc hook pre-push --record`, which moves that tree into the record and keeps the last 50,
and records nothing where another run's push replaced it. These two files are the only state `nuc`
keeps between runs. A tree is clean where it is decidable and git's status, every active filter
neutralized, lists nothing. It is not decidable, so that its checks run with a notice that says why
and the record is not read, where one of these holds: the caller's environment names a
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
skill a request belongs to and which requests carried an output, and builds the line
`tokens <fresh> + <cache reads> cached` after the breakdown and the draft of a finding where they
are asked for, and with `--split` the sum `tokens <n>` after it; for the draft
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
ls-tree`, and has the core plan the take-up. It reads the own scripts as the plan leaves them,
and the own scripts it deletes, and has the core keep each file one of them sources, a kept one
read in turn. Before anything is written, it refuses a path the guards refuse, reads what the
working tree holds at each path of the plan and above it, has the core settle the plan against
that, and reads, in one `git cat-file --batch`, every blob the plan writes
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
a hand-off without its five sections or without a `Lane:` that fits `[lanes]`, where the template's
ADR of each stands accepted, read at the merge base and at `origin/main`
([API-ready-judges-base-and-main](adr/API-ready-judges-base-and-main.md)), and it refuses
a merge driver other than the template's ADR-index driver, a signer the clone names, and a
committer git does not know. Each step that writes the working tree reads its attributes from
`origin/main` and runs no filter driver. The rebase keeps a commit that starts empty, as the
hand-off is. The shell prints the lines the core returns, the push `ready` names among
them, and the host's step that marks the pull request ready. It pushes nothing and keeps no state.

`nuc branch claim <ticket> [<remote>]` refuses a path that is no ticket, and ends with exit 3
where the ticket's branch exists here: another session was first. Without a remote it creates the
branch at `main`. With one, it fetches the remote's `main`, refuses a ticket that is not on it,
and pushes a commit of its own on top of it under a lease that lets the push through only while
the branch does not exist there, with no pre-push hook; where the push fails and the branch exists
there, it ends with exit 3. It then creates the local branch at that commit and prints it. A
transport the user's configuration does not set alone is not decided, exit 2, before the fetch; a
committer git does not know and a signer the clone names are not decided before the commit; and a
push that would go elsewhere than the URL the fetch's check resolved is not decided before the
push. The push carries the branch alone: unlike the script's, no tag `push.followTags` would
add. The remote's own hooks and configuration are the remote's, also for a remote on the same
machine, and run as they run for the script's push.

A release starts when a human pushes a trigger tag `source/vX.Y.Z` that names the version of
`Cargo.toml` ([OPS-release-tag-on-pinned-commit](adr/OPS-release-tag-on-pinned-commit.md)). Its
major and minor are those of the floor, the first entry of `KNOWN` in `src/placement.rs`; a release
that keeps the floor is a patch, and `tests/releases.rs` holds the two numbers
([OPS-nuc-minor-names-its-floor](adr/OPS-nuc-minor-names-its-floor.md)).
`release.yml` first refuses a version whose release tag `vX.Y.Z` exists. It builds the four
targets, writes `SHA256SUMS`, attests each binary and verifies the attestations, and creates the
release as a draft. It writes the release commit, whose one parent is the source commit, carrying
the checksums and the version for the Action, and tags it `vX.Y.Z`. It makes the release public,
and only then moves the major tag `vN` to it unless `vN` names a later release. No other tag
moves; up to 0.16.0, `vX.Y.Z` named the source commit and `pinned/vX.Y.Z` the release commit. A
project on `@vN` gets the new release through the moved tag, and one on the SHA of a `vX.Y.Z`
through Dependabot; its Dependabot raises the next major.
`hivevm/features` takes the release from there, by its own record.
