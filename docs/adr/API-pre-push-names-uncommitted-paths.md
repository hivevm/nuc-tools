# API-pre-push-names-uncommitted-paths: A POSIX sh shim hands each hook to `nuc hook <name>`, which answers 0 to 4 from the git state and refuses a push from a working tree with uncommitted paths, the shim runs the hook's check through `nuc gate` on 3 and 4 and without `nuc` refuses only what would change `main`, each line of its own ending in its key

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc hook` command and its source, the reference shims under `shims/`, the `hook/` rule IDs, the files `nuc hook` writes in the git directory, and the merge driver of the ADR index, the keys and wording of the shims' own refusals and warnings, what a shim does without `nuc`, the command each shim runs as its check, the refusal of a push from a working tree that is not clean, and the `--only` option of `nuc gate` without `--ci`

## Context

G-2 asks that a hook through the shim refuse or pass exactly as the bash hook of the last runner of
v0.15.0 does. G-3 asks the same for the merge driver of the ADR index. Q-7 forbids `nuc hook` to
run repository content. Three of the four bash hooks ran repository content, and they had to:

- `pre-commit` ran the full checks in changed mode on a commit that concludes a conflicted merge,
  and the documentation check on every other commit off `main`;
- `pre-merge-commit` ran the documentation check;
- `pre-push` ran the full checks in changed mode unless the tree is in the record of green trees,
  and recorded the tree once the checks passed.

So the work is split. `nuc hook` decides from the git state. The shim runs the check through
`nuc gate`, which runs the list `nuc` carries and the checks `nuc.toml` declares (G-11).
`pre-commit` runs one of two checks by the git state, so the answer that the checks run now has to
say which. The documentation check is the entry labelled `Documentation consistency` of the list,
so the shim names it by its label.

The command line gives every command the exit codes 0, 1, and 2 and keeps the standard output for
findings. So "the checks run now" needs a code of its own, which
API-command-line-explains-clauses §7 gives `nuc hook` alone. Git hands a hook its standard input
once, so a second call cannot read
the refs again. The bash hook decided the green tree before it cleared git's variables and ran the
checks, and recorded that same tree afterwards. A tree computed after the checks could differ,
because a check may touch the working tree. It could be missing, because the variables of a
linked worktree are already cleared.

The template drops its bash scripts and its runner. Every tree `nuc` decides is a release without
a runner (API-floor-at-v0-16-0 §1). On such a release every commit, merge, and push would pass
unchecked, against Q-1, if a hook answered 0 where the runner is missing, as the bash hook did. So
a hook runs its check wherever `nuc.toml` is at the root. The bash hooks never read `nuc.toml`, and
the fixtures of the template's hook self-test carry none. The maintainer decided that a hook works
without `nuc.toml`, on defaults, and answers there as the bash hook did without a check.

A clone is also worked on where nobody can install `nuc`: a web editor, a locked-down machine, the
sandbox of a hosted agent, or a contributor who fixes one typo. A shim that refuses there leaves
git unusable. The contributor then learns `--no-verify`, which drops the guard of `main` as well.
CI runs the checks on every pull request, so off `main` a hook is the earlier answer, not the last
one. `main` is the exception: the template ships no setting of the host that protects it. The
template decided this for its hooks in clause 7 of its NUC-hooks-and-index-run-nuc (hivevm/nuc#123).
The
maintainer changed G-5 and Q-1 for it on 2026-12-20: G-5 decides a missing `nuc` apart from one
that is too old. This repository carries
[NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md) as of v0.13.3.
Its clause 5 still has a hook without `nuc` refuse. That clause binds the hooks under `.githooks/`,
which stay those of the release `.githooks/nuc.blobs` names.

The template copies the shims into its `.githooks/`, pinned by their blobs
([NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md)). This repository's own hooks are
those shims, run on
a released `nuc` (SEC-gates-run-a-released-nuc). Git for Windows runs hooks with the sh it
bundles, and Q-4 tests with no bash on the `PATH`.

Every finding of `nuc hook` ends in its key (API-command-line-explains-clauses §6). A shim speaks
on its own as well: without `nuc`, on a code it does not know, where git names no work tree, and
where the check it runs is red. The template's self-test of the hooks asserts keys and exit codes,
not wording. So each of those lines needs a key, the warnings included.

A red refusal cites `NUC-checks-run-by-nuc §3`, which runs the checks before a commit, a merge,
and a push. Every tree `nuc` decides carries that ADR in its base (API-floor-at-v0-16-0). The
template's ADR that kept the checks in bash, *the bash ADR*, is superseded by it, and template
release v0.17.0 deletes its file. So this record names the bash ADR by topic, not by its
identifier: `docs/adr-refs` would fail the identifier as `unmatched`.

`nuc hook pre-push` once decided the tree of `HEAD` only where the working tree was clean. With a
dirty one, the shim ran `nuc gate --changed` on the working tree (hivevm/nuc-tools#255). An
uncommitted change that the push does not carry so decided the push. On 2026-12-27 a push of
commits that had all passed on a clean worktree was refused as red, for an uncommitted edit of
`.devcontainer/devcontainer.json`. The refusal did not say that the failing file was uncommitted.
The other way, an uncommitted fix could make a red push pass. #255 offers two ways: the gate on the
tree of the pushed head in a temporary worktree, or a refusal of a dirty tree that names its
uncommitted paths. The maintainer chose the second on 2026-12-28, after a review of the costs of
the first.

SEC-repository-commands-neutralized-in-submodules decides how the working tree is read without a
command of the repository. Where it cannot be told clean, that ADR takes the side that never
passes: the checks run. This ADR follows it there.

## Decision

We will have a reference shim in POSIX sh hand each hook to `nuc hook <name>`, run its check through
`nuc gate`, and without `nuc` refuse only what would change `main`.

- **The hand-over:** the shim hands `nuc hook <name>` git's arguments and standard input. `nuc`
  decides everything the git state decides. It answers with one of five exit codes:
  - 0, pass;
  - 1, refuse;
  - 2, cannot decide;
  - 3, pass so far, and the hook's check runs now;
  - 4, pass so far, and the documentation check runs now.

  The shim runs the hook's check through `nuc gate` on 3. It runs the documentation check through
  `nuc gate --only` on 4. It refuses on every code it does not name. Each refusal and each
  warning of its own ends in its key.
- **What `nuc hook` decides:**
  - the branch;
  - `MERGE_HEAD`;
  - the refs a push sends, and the deletions among them;
  - the updates of a reference transaction and `origin/main` as the transaction leaves it;
  - the draft notice in the wording of the carried release;
  - the record of green trees;
  - whether the hook runs a check, and which.

  It answers 3 or 4 only where the bash would run the check. That needs all of these:
  - a work tree;
  - `nuc.toml` at the root;
  - the `hook/` rule that runs the check turned on;
  - for `pre-push`, a tree the record does not hold.

  There the hook answers its check: `pre-commit` 3 or 4, `pre-merge-commit` 3, and `pre-push` 3.
  `nuc gate` then runs the list `nuc` carries for the tree. Where it finds none for the tree, it
  exits 2, and the shim refuses red (Q-1).

  Where `nuc.toml` is missing, the hook answers as the bash hook does without the documentation
  check. So `pre-commit` answers 0 there in place of 4, and `pre-merge-commit` answers 0 in place
  of 3, where they do not refuse (G-2). A `nuc.toml` that is there and cannot be read, a directory
  among them, is not decided, as API-toml-minimum-rules-workflows §5 says.

  The sentences that decided a tree with the runner decide no tree. Such a tree is below the
  floor, and `nuc hook` refuses it (API-floor-at-v0-16-0 §1). They are these:
  - the hook's check script present as a condition;
  - the label on a `run` line of the runner's list, read from `scripts/check-all.sh`;
  - a runner whose list lacks the label;
  - a runner `nuc hook` or `nuc gate` cannot read, or one that leads outside the repository;
  - the README read to learn whether a release ships a runner.

  Otherwise the hook answers 0 where it does not refuse. Only `pre-commit` answers 4, on a commit
  off `main` that concludes no merge.

  `nuc hook` runs no script and no command but git (SEC-git-transport-on-users-route). Besides
  `nuc.toml` and the README the floor reads, it reads no file of the repository for a check. A
  check `nuc.toml` declares under the label `Documentation consistency` does not count.
- **What the shim runs:** on 3, the check of its hook:
  - `nuc gate --changed` for `pre-commit` and `pre-push`;
  - `nuc gate --only "Documentation consistency" --verbose` for `pre-merge-commit`.

  On 4, `nuc gate --only "Documentation consistency" --verbose`. A shim of a hook that never
  answers 4 refuses on it as on any code it does not name. With `--verbose`, the shim shows all
  the documentation check prints, as the bash hook did.

  The shim runs `nuc gate` from the root of the work tree, as `cd "$root"` reaches it. It runs the
  check with the variables `git rev-parse --local-env-vars` names unset, as the bash does. On red
  it refuses with a line that cites `NUC-checks-run-by-nuc §3`, on every tree. That clause runs the
  checks before a commit, a merge, and a push.

  The shim tests no file for it and asks nothing of `nuc`. The line ends in the key of the `hook/`
  rule that ran the check, with the reason `red`:
  - `[hook/merge-checks:red]` and `[hook/commit-docs:red]` from `pre-commit`;
  - `[hook/merge-docs:red]` from `pre-merge-commit`;
  - `[hook/push-checks:red]` from `pre-push`.

  A check the shim cannot run is red. Such are an exit 2 of `nuc gate`, bash missing for a check
  `nuc gate` runs as bash, and any other cause.
- **`--only <label>`:** `nuc gate --only <label>` runs exactly one check. This item decides
  `--only` without `--ci`, as the shims run it. Beside `--ci`, `--only` may be given once or more,
  as SEC-gate-jobs-split-declared-checks §10 decides.
  - The check is one whose label equals `<label>` byte for byte. It is an entry of the list `nuc`
    carries, or a check `nuc.toml` declares.
  - Where no check has that label, or more than one has, `nuc gate` exits 2 before any check runs.
    Its refusal names the label.
  - `nuc gate` exits 2 as well before any check runs, and before it takes the lock, in these cases:
    - `--only` without a label, given twice, or written `--only=<label>`;
    - a `nuc.toml` it cannot read, which hides the labels it declares.

    A full run exits 1 on such a `nuc.toml`, with one check that fails in place of the declared
    ones. Under `--only` no label can be decided, so the run is not decided. The case of a `run`
    line of the runner's list that `nuc gate` cannot read decides no tree, since a tree with the
    runner is below the floor.
  - A declared check that `--only` leaves out is not run. Without `--ci` it is not held to
    `checks.yml` either. Under `--ci` every declared check is held to it, as
    SEC-gate-jobs-split-declared-checks §10 decides.
  - The check runs as it runs in a full run: in-process, as bash, or skipped. A self-test left to CI
    is skipped, and so is an entry whose rules `nuc.toml` all leaves off. A skipped check exits 0.
  - With `--changed`, changed mode holds for that one check as for every entry. A self-test whose
    inputs the branch left alone is skipped, and every other check runs.
  - `--only` takes the lock and prints the summary as a full run does.
- **Exit codes of `nuc hook`:** 0, 1, and 2 as for every command.
  - It exits 3 only from a hook whose bash runs a check, and 4 only from `pre-commit`.
  - A panic exits 101.
  - The shim treats every code other than 0, 3, and 4 as a refusal, 101 and codes a later `nuc`
    adds included (Q-1).
  - A shim of an earlier contract, which knows no 4, refuses where a newer `nuc` answers it. So a
    commit is never let through unchecked.
- **The green tree:**
  - `nuc hook pre-push` decides the tree before it answers: the tree of `HEAD` when the working
    tree is clean, otherwise none. Where the working tree is not clean, it reads the record for the
    tree of `HEAD` all the same, and writes no pending tree.
  - A tree the record holds answers 0, with the skip notice, the tree of `HEAD` beside a working
    tree that is not clean among them.
  - Where the working tree cannot be told clean, SEC-repository-commands-neutralized-in-submodules
    wins over this item. The hook takes the tree as not clean and runs the checks. It does not read
    the record.
  - Where it answers 3, it writes the tree it decided to `checks-pending-tree` in the git directory
    of the worktree. It removes that file when there is no tree.
  - Once the checks pass, the shim calls `nuc hook pre-push --record` with git's variables as git
    handed them.
  - That call moves the pending tree into `checks-green-trees` of the common git directory. It
    keeps the file and the limit of 50 the bash keeps, and computes no tree of its own.
  - `--record` exits 0 when it recorded and when there was no pending tree, and 2 when it cannot
    write.
  - The shim ignores the exit status of `--record` and lets the push pass, as the bash ignores a
    failed write of the record. A lost record costs only a second run of the checks.
- **Uncommitted paths:** where `nuc hook pre-push` would answer 3 and the working tree is not
  clean, it refuses the push in its place, exit 1.
  - The paths are those git's status lists, read as the clean tree is read: `git status
    --porcelain` with every active filter neutralized and no submodule left out. No command of the
    repository runs (Q-7).
  - The refusal is a finding at the ref the push sends, under `hook/push-checks` with the reason
    `dirty`. It names each path, the first 20 and the count of the rest. It says that the checks
    would judge the working tree, not what the push sends, and to commit, stash, or push from a
    clean worktree.
  - Where the tree cannot be told clean without a command of the repository, no path is read. The
    hook answers 3, whatever the record holds, and writes no pending tree
    (SEC-repository-commands-neutralized-in-submodules). Such a tree is one where the caller's
    environment names a command, or a submodule is checked out. So is one where an active filter
    cannot be neutralized, or a path under an active filter is stat-dirty or racily clean. A
    notice then says that the checks judge the working tree, and why.
  - So the reading has three outcomes: clean, not clean with its paths, and not decidable. The
    shell gives all three from one call that keeps the preconditions of the clean tree.
  - Where `hook/push-checks` is off, the check does not run, and nothing is refused for the
    working tree. The same holds where the record holds the tree of `HEAD` and the working tree
    can be told clean or not.
  - A clean working tree runs as before: its tree is decided, kept by `--record` once green, and
    skipped while the record holds it.
- **Findings:** a refusal is a finding in the line form of API-command-line-explains-clauses §3,
  its key included.
  - Its location for a hook is the ref it guards, such as `refs/heads/main`.
  - Its rule ID is in the area `hook/`.
  - The check a hook runs is a `hook/` rule as well. So a `nuc.toml` that turns it off keeps the
    shim from running the check.
  - Notices go to the standard error and decide nothing. They are no rule, and `nuc` writes them
    whatever `nuc.toml` lists.
- **`nuc.toml` and the release:** clause 5 of API-toml-minimum-rules-workflows decides how `nuc
  hook` reads them, with and without `nuc.toml`. It is stated there only. The exit codes 3 and 4
  and the ref as location are stated in API-command-line-explains-clauses.
- **Merge driver:** `.gitattributes` names the driver `adr-index` for `docs/adr/README.md`. The git
  configuration `merge.adr-index.driver` names its shim, or `nuc` itself as
  API-index-driver-is-nuc decides.
  - Git calls the shim with the base, ours, theirs, and the three labels.
  - `nuc` writes the merged file into ours.
  - It exits 0 on a merge, 1 on a conflict, and 2 when it cannot decide.
  - The shim passes the code through, and git takes every non-zero code as a conflict.
- **The shims:** one per hook of the template and one for the merge driver, under `shims/`, in
  POSIX sh.
  - Each finds `nuc` on the `PATH`. Without it, the next item decides.
  - `nuc` itself reports a `nuc` too old for `nuc.toml`, and the shim refuses.
- **Without `nuc`:** a shim needs only a POSIX sh and git. It runs no check, reads no file of the
  repository, and falls back to no bash.

  | Shim | Refuses, exit 1 | Passes, exit 0 |
  |---|---|---|
  | `pre-commit` | a commit while `HEAD` is the branch `main` | every other commit, with a warning |
  | `pre-merge-commit` | a merge while `HEAD` is the branch `main` | every other merge, with a warning |
  | `pre-push` | a push with a line whose remote ref is `refs/heads/main`, a deletion included | every other push, with a warning |
  | `reference-transaction` | nothing | every update, without a warning |
  | `merge-adr-index` | the merge, as a conflict, where the text merge of the index has one | the text merge without a conflict; it warns in both cases |

  - `git symbolic-ref -q HEAD` names the branch. A detached `HEAD` names none and passes.
  - `pre-push` reads its standard input to the end. It takes the remote ref as the last field but
    one of a line. The local ref of a push by an expression may hold blanks.
  - `reference-transaction` gives no warning, since git runs it on every update of a ref.
  - `merge-adr-index` merges with `git merge-file`, with the three labels git hands it, and writes
    into ours.
  - Each refusal and each warning names where to install `nuc`: its releases
    (OPS-release-tag-on-pinned-commit). Each warning says that CI runs the checks on the pull
    request.
- **The keys of a shim's own lines:** in the area `shim/`, under the name of the hook, so that
  no `nuc.toml` lists them:
  - `[shim/<hook>:absent]` for a warning without `nuc`;
  - `[shim/<hook>:absent-main]` for a refusal without `nuc`, from the three hooks that guard `main`;
  - `[shim/<hook>:unknown]` on a code the shim does not know;
  - `[shim/<hook>:outside]` where git names no work tree.

  The list of keys beside the contract's test holds them with the keys of `nuc`. They are no keys of
  a finding, so this ADR decides them, not API-command-line-explains-clauses §6. A reason here may
  join words of lower-case letters by hyphens. `[shim/<hook>:missing]` is dropped, since no shim
  refuses for a missing `nuc` alone any more. Its name is not used again.

**Out of scope:**
- the names of the `hook/` rules, set where each hook was ported;
- what `nuc gate` runs and how, which API-gate-runs-lists-per-release decides;
- how gate jobs split the declared checks by `--only` beside `--ci`, which
  SEC-gate-jobs-split-declared-checks decides;
- the wording of the messages, beyond what the tests compare;
- this repository's and the template's take-up of the shims;
- a name of the guarded branch other than `main`;
- the installation of `nuc`;
- the refs a push sends: the record is kept by the tree of `HEAD`, not by those refs.

## Latitude

None.

## Alternatives considered

- **The tree of the working tree** — what an earlier ADR decided, whose decision this
  ADR carries. An uncommitted change that the push does not carry then decides the push (#255).
- **The gate on the tree of `HEAD` in a temporary worktree** — option 1 of #255, chosen first. It
  judges what is pushed. The review of 2026-12-28 found its costs:
  - each push from a dirty tree builds `cargo` from nothing in the fresh worktree, for minutes;
  - a red push leaves the worktree, with a full `target/` of gigabytes, under `.git/`, since the
    shim calls `nuc` no more after a red check;
  - `cargo` and `rustfmt` read their configuration from the parent directories too, so a worktree
    under `.git/` still reads the dirty working tree's;
  - a second push from the same worktree removes the worktree of a first one that still runs;
  - making the worktree checks files out, so every checkout hook and filter has to be neutralized
    (Q-7);
  - `nuc hook` may spawn no `nuc gate` (SEC-gate-jobs-split-declared-checks §1 and §7), so the gate
    has to find the worktree by a variable of the shim.
- **Stash the uncommitted changes, and restore them after the check** — no second tree. But
  `nuc hook` would write the user's working tree, and a kill half way leaves the changes in the
  stash.
- **A warning in place of a refusal** — the push goes on. But the checks still judge the working
  tree, and a red push the uncommitted fix hides passes.
- **Refuse every dirty tree, the record and a rule turned off included** — one condition. But a
  push whose tree passed before, or that runs no check, has nothing for the working tree to decide.
- **Read the record where the tree cannot be told clean** — the green tree's item said so. But
  the checks would then pass over a working tree that may hold what a recorded push lacks, and
  SEC-repository-commands-neutralized-in-submodules takes the side that never passes.
- **Name the bash ADR by its identifier** — what an earlier ADR did. Template release
  v0.17.0 deletes that ADR's file, and `docs/adr-refs` then fails each mention as `unmatched`.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But the text names the bash ADR as what `nuc` reads, and the moved text would say what
  `nuc` does not do.
- **Reword in place** — no new identifier, and no marker moves. But a decision in force of this
  repository changed only by a supersession then
  (NUC-decisions-are-proposed-then-accepted §6).
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **Cite by the tree's file** — what an earlier ADR decided:
  `NUC-checks-run-by-nuc §3` where the tree has its file, clause 6 of the bash ADR otherwise. But no
  tree `nuc` decides
  lacks `NUC-checks-run-by-nuc`, so the second branch cites an ADR for no tree.
- **The red refusal always cites clause 6 of the bash ADR** — what an earlier ADR
  decided. A record that has deleted that ADR finds a citation it cannot follow.
- **The shim asks `nuc` which ADR is in force** — one answer for the shim and the rules. But it is a
  second call to `nuc` after a red check, and a refusal whose wording waits on a command that may
  fail.
- **Both citations in one line.** No test at all, but every refusal names an ADR the record may
  lack.
- **Check without a runner only where the README names no release that ships one** — what
  an earlier ADR decided, so that a project that deleted its runner on an earlier
  release kept its hooks. Every tree above the floor ships no runner, so the condition decides no
  tree.
- **Check without a runner in every repository, `nuc.toml` or not.** No condition at all. But each
  repository without the template, and every fixture of the bash hooks, would refuse every commit.
- **Pass without a runner, with a warning** — git stays usable. But Q-1 lets a hook pass undecided
  only without `nuc`, and here `nuc` is there.
- **Every shim refuses without `nuc`** — what the contract decided before, accepted on 2026-12-13.
  It leaves git unusable where nobody can install `nuc`, and teaches `--no-verify`, which drops the
  guard of `main` too.
- **Every shim passes without `nuc`, with a warning.** The least code, but nothing on the machine
  then keeps a commit, a merge, or a push off `main`.
- **The shim falls back to the bash checks.** It keeps the checks, but as a second gate that would
  have to agree with `nuc gate`. A machine without `nuc` may lack bash as well.
- **`reference-transaction` guards the local `main` in sh.** It would close the gap named under
  *Consequences*. But it would repeat in sh what `nuc` decides from `origin/main` and the whole
  transaction, and no test through `nuc` would compare it.
- **One key for the warning and the refusal.** The exit code tells them apart, but a reader of a log
  sees the line alone.
- **Keep the key `missing` for the refusal.** No key would go, but a reader that takes it for "every
  hook refuses" would be wrong.
- **The shim runs the bash runner and the bash documentation check** — what the contract decided
  before 2026-12-13. The hooks kept needing bash for checks `nuc` ports.
- **An option per check, such as `nuc gate --docs`.** Short, but each check the shims run would add
  an option, and the template names its checks by label already.
- **Select the check by its script, `--only scripts/check-docs.sh`.** A path the release kept, but
  a declared check has no script, and the label is what the summary prints.
- **`nuc check` for the documentation check.** No new option, but it runs only the rules
  `nuc.toml` turns on. A project that has not turned the rules on would get no documentation check.
- **The shim's own refusals without a key** — what the contract decided before 2026-11-15. A test
  of the hooks could assert those refusals only by their wording.
- **Every refusal of a shim under `hook/<hook>`** — one area for all, but `hook/pre-push` is no
  rule ID, and `nuc.toml` and `nuc explain` know only rule IDs.
- **One code for "the checks run now", the check fixed per hook** — what the first hook contract
  decided. `pre-commit` runs one of two checks by the git state, and one code cannot say which.
- **The shim chooses by `MERGE_HEAD`** — no new code. But the shim would read the git state itself,
  which `nuc` decides, and the choice would be split between the two.
- **The name of the check in a file of the git directory** — no new code. But it is one more write
  and one more file of state between two calls, for a choice an exit code carries.
- **Two calls, no new exit code.** `nuc hook pre-push` refuses or passes, and a second call,
  `--needs-checks`, answers 0 or 1. The shim would have to buffer standard input, which git hands
  over once, and 1 would mean "no" here but "finding" everywhere else.
- **A verdict on the standard output.** No new code would be needed. But the command line keeps
  the standard output for findings, and a shim would have to parse text.
- **`nuc hook` runs the checks itself.** The shim would be the simplest. But `nuc hook` would
  execute repository content, which Q-7 allows `nuc gate` alone.
- **The green-tree record left in the shim.** It would not be ported, and the shim would carry
  logic that no test reaches through `nuc`.
- **The tree recomputed at `--record`.** No file is needed, but a check that touches the working
  tree, or a call from a linked worktree, records another tree or none.
- **Shims in bash.** Closer to the bash hooks, but they need bash on Windows and break Q-4's "no
  bash on the `PATH`" for every hook, the ones that run no check included.
- **The hooks refuse without `nuc.toml`, as `nuc check` does.** One rule for every command, but
  the template's fixtures and every project without `nuc.toml` would refuse every commit.

## Sources / Prior art

- hivevm/nuc-tools#255, the review of 2026-12-28 of the worktree, and the maintainer's answers of
  2026-12-28.
- git-status(1), `--porcelain` — <https://git-scm.com/docs/git-status>.
- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- [githooks(5)](https://git-scm.com/docs/githooks):
  - the arguments and the standard input of `pre-commit`, `pre-merge-commit`, `pre-push`, and
    `reference-transaction`;
  - that a non-zero exit refuses.
- gitattributes(5), *Defining a custom merge driver*, for the placeholders and that a non-zero exit
  is a conflict:
  <https://git-scm.com/docs/gitattributes#_defining_a_custom_merge_driver>.
- POSIX, *Shell Command Language*, the language of the shims:
  <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html>.
- The template's `.githooks/` and `scripts/test-git-hooks.sh` at v0.11.0 and v0.11.1, the last
  releases with bash hooks, identical in behaviour. Their `pre-commit` runs the documentation check
  on every commit off `main` that concludes no merge.
- git-merge-file(1), for the order of the labels and the exit status:
  <https://git-scm.com/docs/git-merge-file>.
- Three tools that put a thin script in the hooks directory, read on 2026-12-20, for what it does
  without its binary:
  - pre-commit refuses:
    <https://github.com/pre-commit/pre-commit/blob/main/pre_commit/resources/hook-tmpl>;
  - git-lfs refuses: <https://github.com/git-lfs/git-lfs/blob/main/lfs/hook.go>;
  - lefthook says so and passes, unless its setting `assert_lefthook_installed` is on:
    <https://github.com/evilmartians/lefthook/blob/master/internal/templates/hook.tmpl>.
- Issue #161, and the template's hivevm/nuc#123 and hivevm/nuc#124.
- `NUC-checks-run-by-nuc §3` of template release v0.16.0 and its map of the bash ADR, read at its
  tag; and #229, point 3.

## Consequences

- Positive:
  - a tree without a runner keeps its checks in the hooks (Q-1);
  - git stays usable on a machine without `nuc`, and `main` stays guarded there (G-5);
  - every decision a hook takes is ported, the record of green trees included (G-2);
  - `nuc hook` runs no repository content, and `nuc gate` runs only what Q-7 allows it;
  - an unknown or crashing answer stops the hook (Q-1);
  - a commit, merge, or move of `main` that runs no check needs no bash;
  - where the tree can be told clean, a push is never decided by a change it does not carry, and
    the refusal names the paths and the way out (#255);
  - a clean tree runs as before.
- Negative / trade-offs:
  - a project that loses its `nuc.toml` passes its commits, merges, and pushes off `main`
    unchecked and without a word. CI finds it, since `nuc gate` fails there;
  - without `nuc`, a commit, a merge, or a push off `main` passes unchecked until CI runs, the
    exception Q-1 names;
  - without `nuc`, three guards are gone: the rules of `feat/` branches, the refusal of fixups, and
    the guard of the local `main` against a commit `origin/main` lacks. So a fast-forward, a
    cherry-pick, or a reset moves the local `main` without a word. The push to the remote's `main`
    is refused still, and the pull request holds the rest;
  - a red refusal cites `NUC-checks-run-by-nuc §3` on every tree. A tree whose base lacks that ADR
    reads a citation it cannot follow, and `docs/base-blobs` fails such a base;
  - `nuc hook` has two exit codes more than every other command, as
    API-command-line-explains-clauses states;
  - the hooks read `nuc.toml` differently from `nuc check`, as API-toml-minimum-rules-workflows
    states;
  - a new shim needs a `nuc` that knows `nuc gate`, which the `minimum` of `nuc.toml` names with
    the shims' release;
  - the shims name a check by its label, which the list `nuc` carries keeps;
  - a second file in the git directory carries state between two calls, and a push the user
    aborts leaves it behind, which only a later push overwrites;
  - every check a hook runs takes the lock of `nuc gate`. A commit off `main` or a merge waits
    while another `nuc gate` runs in any worktree of the repository, a full run for minutes. The
    lock keeps the check from running beside one that writes the tree. A run that inherits
    `NUC_GATE_LOCK_HOLDER` takes no lock;
  - a push from a dirty tree needs a commit, a stash, a clean worktree, or `--no-verify`. An
    untracked file that git does not ignore counts;
  - where the tree cannot be told clean without a command of the repository, the checks still
    judge the working tree, and a recorded tree of `HEAD` does not spare them.
- Follow-ups: the template's take-up of these shims, and then this repository's, whose hooks are
  still the shims of v0.3.0.

## Enforcement

Tests in `tests/hooks.rs`, cited with `Verifies: API-pre-push-names-uncommitted-paths`, check:

- that each shim exits non-zero on exit 1, 2, 101, and an unnamed code from a stand-in `nuc`;
- that without `nuc` each row of the table above holds by its exit code and key;
- that `reference-transaction` then prints nothing, and that no check runs;
- that without `nuc` a commit on a detached `HEAD` passes, and so does a push whose local ref alone
  is `main`;
- that without `nuc` a push is refused where the line of `main` is not the last, and where its local
  ref holds blanks;
- that each shim exits non-zero with a `nuc` older than `nuc.toml` requires;
- that each refusal of a shim's own ends in its key under `shim/` for an unknown code and no work
  tree;
- that a red check's refusal ends in the key of the check's `hook/` rule;
- that a red check's refusal cites `NUC-checks-run-by-nuc §3`, on a tree with that ADR's file and
  on one without it;
- that the list of keys beside the contract's test holds every key a shim writes;
- that a shim runs `nuc gate --changed` or `nuc gate --only "Documentation consistency"` only
  where this ADR says;
- that the shims of the hooks other than `pre-commit` refuse on 4;
- that a red or unrunnable check refuses, a `nuc` without `nuc gate` included;
- that `nuc hook pre-commit` answers 4 on a commit off `main` that concludes no merge;
- that each of the three hooks answers 0 in place of its check where `nuc.toml` is missing;
- that each of them, its rule on in `nuc.toml`, answers its check where the README names v0.16.0,
  a later release, or `unreleased` (`a_hook_checks_where_nuc_toml_turns_its_rule_on`);
- that the shims then refuse red where the README names no release;
- that `nuc gate --only "Documentation consistency"` runs the entry of the list of v0.16.0
  (`the_shims_run_ported_checks_with_no_bash_and_refuse_them_red`);
- that a canary script stays unrun when `nuc hook <name>` is called directly
  (`nuc_hook_runs_no_script_of_the_repository_for_any_shim`);
- that `--record` records the pending tree, not one computed after a check changed the working
  tree;
- that a failed `--record` lets the push pass;
- that `nuc hook pre-commit` without `nuc.toml` refuses a commit on `main` and exits 0 on a
  branch;
- that `nuc hook pre-commit` with a `nuc.toml` that lists no `hook/` rule exits 0 on `main` and on
  a conflicted merge, without running the check;
- that a push from a tree with an uncommitted change is refused with `[hook/push-checks:dirty]`,
  names the path, and runs no check;
- that it passes where the record holds the tree of `HEAD`, and where `hook/push-checks` is off;
- that a clean tree runs the check and records its tree as before;
- that a tree that cannot be told clean runs the check and writes no pending tree
  (`an_undecided_tree_writes_no_pending_tree`).

The tests of SEC-repository-commands-neutralized-in-submodules hold the rest of that case. A tree
with a checked-out submodule runs the check with the notice. So does a recorded tree where a
driver of the caller's environment names a command.

`src/hook.rs` holds, in `a_dirty_tree_is_refused_and_an_undecided_one_runs_the_checks`, that a
tree no reading decides runs the checks whatever the record holds. `src/gate/lists/tests.rs`
holds, in `with_nuc_toml_each_hook_answers_its_check`, the answer of each hook with and without
`nuc.toml`.

`tests/isolation.rs` cites this ADR and checks that a canary filter stays unrun while the
uncommitted paths are read (Q-7). `tests/contract.rule-keys` lists `hook/push-checks:dirty`.

Tests in `tests/contract.rs`, cited with `Verifies: API-pre-push-names-uncommitted-paths`, check:

- that `nuc gate --only` runs exactly the check of its label;
- that `nuc gate --only` given twice without `--ci` exits 2;
- that it exits 2 on a label no check carries or two checks carry;
- that it skips a self-test the branch left alone under `--changed`.
