# API-pre-push-names-uncommitted-paths: A POSIX sh shim hands each hook to `nuc hook <name>`, which answers 0, 1, 2, 3, or 4 from the git state, runs the hook's check through `nuc gate` on 3 and 4, on a release without a runner too, and without `nuc` refuses only what would change `main`, each refusal and warning of its own ending in its key, the red one citing `NUC-checks-run-by-nuc §3`, and `nuc hook pre-push` refuses a push from a working tree with uncommitted paths, naming them, where its checks would run

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc hook` command and its source, the reference shims under `shims/`, the `hook/` rule IDs, the files `nuc hook` writes in the git directory, and the merge driver of the ADR index, the keys and wording of the shims' own refusals and warnings, what a shim does without `nuc`, the command each shim runs as its check, the refusal of a push from a working tree that is not clean, and the `--only` option of `nuc gate` without `--ci`
- **Supersedes:** [API-shims-cite-checks-adr](API-shims-cite-checks-adr.md)

## Context

This ADR carries the decision of API-shims-cite-checks-adr over word for word, with these changes:

- its clause *The green tree* reads the record for the tree of `HEAD` on a working tree that is not
  clean too;
- a new clause, *Uncommitted paths*, has `nuc hook pre-push` refuse a push from a working tree with
  uncommitted paths where its checks would run;
- the reasons `hook/push-checks` declares gain `dirty`, since `nuc` refuses a reason a rule does not
  declare;
- where the old ADR named an ADR since superseded, this ADR names its successor:
  API-command-line-and-claim-exits in place of API-command-line-and-check-keys, and
  OPS-release-tag-on-pinned-commit in place of OPS-feature-in-hivevm-features.

`nuc hook pre-push` decides the tree of `HEAD` only where the working tree is clean. With a dirty
one it decides none, and the shim runs `nuc gate --changed` on the working tree
(hivevm/nuc-tools#255). An uncommitted change that the push does not carry so decides the push. On
2026-12-27 a push of commits that had all passed on a clean worktree was refused as red, for an
uncommitted edit of `.devcontainer/devcontainer.json`. The refusal did not say that the failing file
was uncommitted. The same holds the other way: an uncommitted fix can make a red push pass.

#255 offers two ways. The first runs the gate on the tree of the pushed head in a temporary
worktree. The second refuses a dirty tree, names its uncommitted paths, and says to commit, stash,
or push from a clean worktree. The maintainer first chose the first, and on 2026-12-28, after a
review of its costs, the second. The alternatives below name those costs.

The shims run as before: `nuc hook pre-push` answers 1 for the new refusal, which every shim
already passes on as a refusal. At the acceptance of this ADR the five shims under `shims/` cite it
in their header comment, in place of API-shims-cite-checks-adr. Their blobs change with that, and
the row of 0.16.1 in `src/pin.rs`, not released yet, takes the new blobs.

The rest of this section is the context of API-shims-cite-checks-adr, as it stood.

This ADR carries the decision of API-shims-cite-one-adr over word for word, with one change. It
names the template's ADR that kept the checks in bash by topic, as *the bash ADR*, and not by its
identifier. Template release v0.16.0 superseded that ADR by `NUC-checks-run-by-nuc`, and v0.17.0
deletes its file. From then on, `docs/adr-refs` fails each mention of its identifier as `unmatched`,
and `docs/links` each link to its file. Neither reads a superseded ADR.

API-shims-cite-one-adr names the bash ADR as what `nuc` reads or writes, not as a rule it relies on.
A move of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would make its sentences
false. The clauses keep their numbers, so a citation of a clause of API-shims-cite-one-adr moves to
the same clause here. Where API-shims-cite-one-adr named an ADR this change supersedes, this ADR
names its successor.

The maintainer decided on 2026-12-28 that the ADRs of this repository that name the bash ADR so are
superseded, not reworded in place (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-shims-cite-one-adr, as it stood, but for the bash ADR
named by topic.

This ADR carries the decision of API-shims-cite-adr-in-force over word for word, with two
changes and a note on what is void:

- **One citation.** API-shims-cite-adr-in-force has a red refusal cite `NUC-checks-run-by-nuc §3`
  where the tree has that ADR as a file, and clause 6 of the bash ADR otherwise. From `nuc` 0.16.0,
  `nuc` decides the template releases from v0.16.0 on (API-floor-at-v0-16-0). The base of
  every such release carries `NUC-checks-run-by-nuc`. So a red refusal cites
  `NUC-checks-run-by-nuc §3` alone, and the shims test no file for it. The item *Check* changes.
- **`--only` per job.** Its item *`--only <label>`* has `nuc gate` exit 2 on `--only` given twice,
  and hold no declared check that `--only` leaves out to `checks.yml`. Issue #227 asks to split the
  declared checks between gate jobs. The maintainer decided on 2026-12-26 that a gate job runs
  `nuc gate --ci … --only <label>`, with `--only` once or more, and on 2026-12-27 that under `--ci`
  every declared check is held to `checks.yml` whatever `--only` selects
  (SEC-gate-jobs-split-declared-checks §10). The shims never pass `--ci`, so what they run stays.
  The item changes for `--ci` alone.
- **The runner's sentences.** API-floor-at-v0-16-0 §1 refuses every tree that has
  `scripts/check-all.sh` or whose README names a release before v0.16.0. So on every tree `nuc`
  decides, the runner is missing, and the README names no release that ships one. The sentences
  that decide only a tree with a runner are void under API-floor-at-v0-16-0 §10, and the next
  normalization drops them. They stand here word for word, as the rest of the decision does. They
  are these:
  - in *What `nuc hook` decides*, the label on a `run` line of the runner's list, and the read of
    `scripts/check-all.sh` for it;
  - the third condition of the case without a runner, which every decided tree meets, and the
    sentence on what `nuc` knows to ship a runner;
  - a runner whose list lacks the label;
  - a runner that `nuc hook` cannot read, one whose list `nuc gate` cannot read, and one that
    leads outside the repository;
  - in *`--only <label>`*, a line of the runner's list, and a `run` line of the list that `nuc
    gate` cannot read.

  What stays decides a live tree. The case without a runner holds where `nuc.toml` is at the root.
  Where `nuc.toml` is missing, the hook answers as the bash hook did without the documentation
  check. A `nuc.toml` that cannot be read is not decided.

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-shims-cite-adr-in-force, as it stood.

This ADR carries the decision of API-hook-checks-without-runner over word for word, with one
change, in what the shim runs. Template release v0.16.0 supersedes the bash ADR by
`NUC-checks-run-by-nuc`. Its map moves clause 6, which runs the checks before a commit, a merge,
and a push, to clause 3 of the successor. The shims are one text for every project. A project on
v0.15.0 has only the bash ADR in its record. A project on v0.16.0 has both, and a later
release that deletes the old ADR leaves only the successor (#229, point 3).

So a red refusal that always cites clause 6 of the bash ADR names an ADR that such a record lacks.
One that always cites `NUC-checks-run-by-nuc §3` names an ADR that a record of v0.15.0 lacks.
From then on, the shim cites `NUC-checks-run-by-nuc §3` where the tree has
`docs/adr/NUC-checks-run-by-nuc.md` as a file, and clause 6 of the bash ADR otherwise. The review
of ticket 04 of the plan nuc-0-15-0 found on 2026-12-26 that the shims had moved the citation
without an ADR. The maintainer decided the same day that a successor decides it.

The rest of this section is the context of API-hook-checks-without-runner, as it stood.

The template is to drop its bash scripts and its runner `scripts/check-all.sh`.
[API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) has `nuc gate` run a list of its own
on a release without a runner. The hook contract first had a hook answer 0 where the runner is
missing, as the bash hook does. On such a release every commit, merge, and push would then pass
unchecked and without a word, against Q-1.

The bash hook passes there because a repository without the runner is no tree of the template. Two
things tell such a repository from a project on a release without a runner: `nuc.toml`, and the
release line of the README. The maintainer decided on 2026-12-21 that a hook reads both. `nuc.toml`
alone would not do. The scenarios of
[TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md) run on trees with a
`nuc.toml` and without a runner, where the bash hook passes. A project that deleted its runner on an
earlier release would see its hooks turn red by an update of `nuc` alone, though its README tells
`nuc` that the bash hook passes there.

So a hook passes without its check only where the README names a release that ships a runner. A
project that loses its release line keeps its check, and so does one whose release its `nuc` is too
old to know. This ADR keeps every other clause of
that first contract.

G-2 has a hook pass exactly as the bash hook of the release does. A release without a runner has no
such hook. The specification wins over this ADR, so a human has to change G-2 before this ADR is
accepted.

A clone is also worked on where nobody can install `nuc`: a web editor, a locked-down machine, the
sandbox of a hosted agent, or a contributor who fixes one typo. A shim that refuses there leaves
git unusable. The contributor then learns `--no-verify`, which drops the guard of `main` as well.
CI runs the checks on every pull request, so off `main` a hook is the earlier answer, not the last
one. `main` is the exception: the template ships no setting of the host that protects it.

The template decided this for its hooks in clause 7 of its NUC-hooks-run-nuc, on its `main` after
release v0.13.3 (hivevm/nuc#123). It takes its hooks unchanged from the `shims/` of a release of
`nuc`, so the behaviour ships here (#161). The maintainer changed G-5 and Q-1 for it on 2026-12-20:
G-5 now decides a missing `nuc` apart from one that is too old.

This repository carries [NUC-hooks-run-nuc](NUC-hooks-run-nuc.md) as of v0.13.3. Its clause 5 still
has a hook without `nuc` refuse. That clause binds the hooks under `.githooks/`, which stay those of
the release `.githooks/nuc.blobs` names. They change when this repository takes up a template
release that carries the new clause.

G-2 asks that a hook through the shim refuse or pass exactly as the bash hook of the release does.
G-3 asks the same for the merge driver of the ADR index. Q-7 forbids `nuc hook` to run repository
content. Three of the four bash hooks do run repository content, and they must:

- `pre-commit` runs `scripts/check-all.sh --changed` on a commit that concludes a conflicted merge,
  and `scripts/check-docs.sh` on every other commit off `main`;
- `pre-merge-commit` runs `scripts/check-docs.sh`;
- `pre-push` runs `scripts/check-all.sh --changed` unless the tree is in the record of green
  trees, and records the tree once the checks pass.

So the work is split. `nuc hook` decides from the git state, and the shim runs the check through
`nuc gate`, which runs the runner's list (G-11). `pre-commit` runs one of two checks by the git
state, so the answer that the checks run now has to say which. The documentation check is one line
of the runner's list, labelled `Documentation consistency` in every template tree of the parity
corpus. So the shim names that line by its label.

The command line gives every command the exit codes 0, 1, and 2 and keeps the standard output for
findings, so "the checks run now" needs a code of its own, which
[API-command-line-and-exits](API-command-line-and-exits.md) gives `nuc hook` alone.
Git hands a hook its standard input once, so a second call cannot read the refs again. The bash
hook decides the green tree before it clears git's variables and runs the checks, and records that
same tree afterwards. A tree computed after the checks could differ, because a check may touch the
working tree, or could be missing, because the variables of a linked worktree are already cleared.

The bash hooks never read `nuc.toml` or the release line, and the fixtures of the template's hook
self-test carry neither. The maintainer decided that a hook works without `nuc.toml`, on defaults.

The template copies the shims into its `.githooks/` from release v0.12.0, pinned by their blobs
([NUC-hooks-run-nuc](NUC-hooks-run-nuc.md)), and this repository's own hooks are those shims, run
on a released `nuc` ([SEC-gates-switch-per-check](SEC-gates-switch-per-check.md)). Git for
Windows runs hooks with the sh it bundles, and Q-4 tests with no bash on the `PATH`.

Every finding of `nuc hook` ends in its key
([API-command-line-and-exits](API-command-line-and-exits.md)). A shim speaks on its own as well:
without `nuc`, on a code it does not know, where git names no work tree, and where the check it runs
is red. The template's self-test of the hooks asserts keys and exit codes, not wording. So each of
those lines needs a key, the warnings included.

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

  It answers 3 or 4 only where the bash would run the check, and on a release without a runner. That
  needs all of these:
  - a work tree;
  - the hook's check script present, a test of existence, which reads nothing (Q-12), or the case
    without a runner below;
  - the `hook/` rule that runs the check turned on;
  - for `pre-push`, a tree the record does not hold;
  - for the documentation check, the label `Documentation consistency`, byte for byte, on a `run`
    line of the runner's list, or the case without a runner below.

  For the label, `nuc hook` reads `scripts/check-all.sh` through the tree, inside the repository
  (Q-12). Besides the README in the case below, it reads no other file of the repository for a
  check. A check `nuc.toml` declares under that label does not count.

  The case without a runner holds where three things hold:
  - `scripts/check-all.sh` is missing;
  - `nuc.toml` is at the root;
  - the README names no release that `nuc` knows to ship a runner.

  `nuc` knows a release to ship a runner where it is no newer than the newest one `nuc` knows, and
  its list's release ships one. The list's release is that of clause 1 of
  [API-gate-runs-the-carried-list](API-gate-runs-the-carried-list.md). A README without a release
  line, or that says `unreleased`, names no release. This asks what the README names, not as which
  release the hook decides its other rules.

  There the hook answers its check where the other conditions above hold: `pre-commit` 3 or 4,
  `pre-merge-commit` 3, and `pre-push` 3. `nuc gate` then runs the list of a release without a
  runner. Where it finds none for the tree, it exits 2, and the shim refuses red (Q-1). The hook
  reads the README for this only where the first two things hold and the `hook/` rule that runs the
  check is turned on.

  Where the runner is missing otherwise, or its list lacks that label, the hook answers as the bash
  hook does without the documentation check. So `pre-commit` answers 0 there in place of 4, and
  `pre-merge-commit` answers 0 in place of 3, where they do not refuse (G-2). A runner that is no
  file counts as missing, as the bash's `-f` finds it. A `nuc.toml` that is there and cannot be
  read, a directory among them, is not decided, as API-toml-rules-and-hooks says.

  A runner `nuc hook` cannot read counts as carrying the label. So does a runner whose list `nuc
  gate` cannot read, and one that leads outside the repository. The hook then answers the check,
  `nuc gate` refuses the same runner, and the shim refuses red (Q-1).

  Otherwise the hook answers 0 where it does not refuse. Only `pre-commit` answers 4, on a commit
  off `main` that concludes no merge.

  `nuc hook` runs no script and no command but git
  ([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md)).
- **What the shim runs:** on 3, the check of its hook:
  - `nuc gate --changed` for `pre-commit` and `pre-push`;
  - `nuc gate --only "Documentation consistency" --verbose` for `pre-merge-commit`.

  On 4, `nuc gate --only "Documentation consistency" --verbose`. A shim of a hook that never
  answers 4 refuses on it as on any code it does not name. With `--verbose`, the shim shows all
  the documentation check prints, as the bash hook did when it ran `scripts/check-docs.sh` itself.

  The shim runs `nuc gate` from the root of the work tree, as `cd "$root"` reaches it. It runs the
  check with the variables `git rev-parse --local-env-vars` names unset, as the bash does. On red
  it refuses with a line that cites `NUC-checks-run-by-nuc §3`, on every tree. That clause runs the
  checks before a commit, a merge, and a push.

  The shim tests no file for it and asks nothing of `nuc`. The line ends in the key of the `hook/`
  rule that ran the check, with the reason `red`:
  - `[hook/merge-checks:red]` and `[hook/commit-docs:red]` from `pre-commit`;
  - `[hook/merge-docs:red]` from `pre-merge-commit`;
  - `[hook/push-checks:red]` from `pre-push`.

  A check the shim cannot run is red. Such are an exit 2 of `nuc gate`, bash missing for a line
  `nuc gate` runs as bash, and any other cause.
- **`--only <label>`:** `nuc gate --only <label>` runs exactly one check. This item decides
  `--only` without `--ci`, as the shims run it. Beside `--ci`, `--only` may be given once or more,
  as SEC-gate-jobs-split-declared-checks §10 decides.
  - The check is one whose label equals `<label>` byte for byte. It is a line of the runner's list,
    an entry of the list `nuc` carries for a release without a runner, or a check `nuc.toml`
    declares.
  - Where no check has that label, or more than one has, `nuc gate` exits 2 before any check runs.
    Its refusal names the label.
  - `nuc gate` exits 2 as well before any check runs, and before it takes the lock, in these cases:
    - `--only` without a label, given twice, or written `--only=<label>`;
    - a `run` line of the list it cannot read, as a full run reads the list whole;
    - a `nuc.toml` it cannot read, which hides the labels it declares.

    A full run exits 1 on such a `nuc.toml`, with one check that fails in place of the declared
    ones. Under `--only` no label can be decided, so the run is not decided.
  - A declared check that `--only` leaves out is not run. Without `--ci` it is not held to
    `checks.yml` either. Under `--ci` every declared check is held to it, as
    SEC-gate-jobs-split-declared-checks §10 decides.
  - The check runs as it runs in a full run: in-process, as bash, or skipped. A self-test left to CI
    is skipped, and so is an entry whose rules `nuc.toml` all leaves off. A skipped check exits 0.
  - With `--changed`, changed mode holds for that one check as for every line. A self-test whose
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
    hook answers 3, unless the record holds the tree of `HEAD`, and writes no pending tree. Such a
    tree is one where the caller's environment names a command, or a submodule is checked out. So
    is one where an active filter cannot be neutralized, or a path under an active filter is
    stat-dirty or racily clean. A notice then says that the checks judge the working tree, and why.
  - So the reading has three outcomes: clean, not clean with its paths, and not decidable. The
    shell gives all three from one call that keeps the preconditions of the clean tree.
  - Where `hook/push-checks` is off, or the record holds the tree of `HEAD`, the check does not run,
    and nothing is refused for the working tree.
  - A clean working tree runs as before: its tree is decided, kept by `--record` once green, and
    skipped while the record holds it.
- **Findings:** a refusal is a finding in the line form of
  [API-command-line-and-claim-exits](API-command-line-and-claim-exits.md), its key included.
  - Its location for a hook is the ref it guards, such as `refs/heads/main`.
  - Its rule ID is in the area `hook/`.
  - The check a hook runs is a `hook/` rule as well. So a `nuc.toml` that turns it off keeps the
    shim from running the check.
  - Notices go to the standard error and decide nothing. They are no rule, and `nuc` writes them
    whatever `nuc.toml` lists.
- **`nuc.toml` and the release:** the *Hooks* clause of
  [API-toml-rules-and-hooks](API-toml-rules-and-hooks.md) decides how `nuc
  hook` reads them, with and without `nuc.toml`. It is stated there only. The exit codes 3 and 4
  and the ref as location are stated in API-command-line-and-claim-exits.
- **Merge driver:** `.gitattributes` names the driver `adr-index` for `docs/adr/README.md`. The git
  configuration `merge.adr-index.driver` names its shim.
  - Git calls the shim with the base, ours, theirs, and the three labels.
  - `nuc` writes the merged file into ours.
  - It exits 0 on a merge, 1 on a conflict, and 2 when it cannot decide.
  - The shim passes the code through, and git takes every non-zero code as a conflict.
- **The shims:** one per hook of the template and one for the merge driver, under `shims/`, in
  POSIX sh.
  - Each finds `nuc` on the `PATH`. Without it, the next clause decides.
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
    ([OPS-release-tag-on-pinned-commit](OPS-release-tag-on-pinned-commit.md)). Each warning says
    that CI runs the checks on the pull request.
- **The keys of a shim's own lines:** in the area `shim/`, under the name of the hook, so that
  no `nuc.toml` lists them:
  - `[shim/<hook>:absent]` for a warning without `nuc`;
  - `[shim/<hook>:absent-main]` for a refusal without `nuc`, from the three hooks that guard `main`;
  - `[shim/<hook>:unknown]` on a code the shim does not know;
  - `[shim/<hook>:outside]` where git names no work tree.

  The list of keys beside the contract's test holds them with the keys of `nuc`. They are no keys of
  a finding, so this ADR decides them, not clause 6 of API-command-line-and-claim-exits. A reason
  here may join words of lower-case letters by hyphens. `[shim/<hook>:missing]` is dropped, since no
  shim refuses for a missing `nuc` alone any more. Its name is not used again.

**Out of scope:**
- the names of the `hook/` rules, set where each hook was ported;
- what `nuc gate` runs and how, which
  [API-gate-runs-the-carried-list](API-gate-runs-the-carried-list.md) decides;
- how gate jobs split the declared checks by `--only` beside `--ci`, which
  SEC-gate-jobs-split-declared-checks decides;
- the wording of the messages, beyond what the scenario harness compares;
- this repository's and the template's take-up of the shims;
- a name of the guarded branch other than `main`;
- the installation of `nuc`;
- the refs a push sends: the record is kept by the tree of `HEAD`, not by those refs, as before.

## Alternatives considered

- **The tree of the working tree, as before** — what API-shims-cite-checks-adr decided. An
  uncommitted change that the push does not carry then decides the push (#255).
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
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But API-shims-cite-one-adr names the bash ADR as what `nuc` reads, and the moved text
  would say what `nuc` does not do.
- **Reword API-shims-cite-one-adr in place** — no new identifier, and no marker moves. But a
  decision in force of this repository changes only by a supersession
  (NUC-decisions-are-proposed-then-accepted §6).
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **Keep the citation by the tree's file** — what API-shims-cite-adr-in-force decided. But no tree
  `nuc` 0.16.0 decides lacks `NUC-checks-run-by-nuc`, so the second branch cites an ADR for no
  tree.
- **The red refusal always cites clause 6 of the bash ADR** — what API-hook-checks-without-runner
  decided. A record that has deleted that ADR finds a citation it cannot follow.
- **The red refusal always cites `NUC-checks-run-by-nuc §3`** — one text, and the clause the map
  of v0.16.0 names. But a project on v0.15.0, which `nuc` 0.15.0 supports, finds a citation of
  an ADR its record lacks.
- **The shim asks `nuc` which ADR is in force,** as the rules do by the status line of the old
  ADR. One answer for the shim and the rules, but a second call to `nuc` after a red check, and
  a refusal whose wording waits on a command that may fail. A file the tree has or lacks is what
  a reader of the refusal can follow.
- **Both clauses in one line.** No test at all, but every refusal names an ADR the record may
  lack.
- **Check without a runner wherever `nuc.toml` is there, whatever the release.** No README to read,
  and a project that deleted its runner by mistake learns of it. But it turns hooks red by an update
  of `nuc` alone (Q-6), and differs from the bash hook on trees the scenarios hold (Q-2).
- **Check without a runner wherever the release ships none, without `nuc.toml` too.** One thing less
  to ask. But a repository with neither file decides as the newest release, so each one that is no
  project would refuse every commit.
- **Check without a runner in every repository.** No condition at all, but each repository without
  the template, and every fixture of the bash hooks, would refuse every commit.
- **Pass without a runner, with a warning** — git stays usable. But Q-1 lets a hook pass undecided
  only without `nuc`, and here `nuc` is there.
- **Every shim refuses without `nuc`** — what the contract decided before, accepted on 2026-12-13
  with every other clause of this one. It leaves git unusable where nobody can install `nuc`, and
  teaches `--no-verify`, which drops the guard of `main` too. So this ADR replaced that clause.
- **Every shim passes without `nuc`, with a warning.** The least code, but nothing on the machine
  then keeps a commit, a merge, or a push off `main`.
- **The shim falls back to the bash checks.** It keeps the checks, but as a second gate that would
  have to agree with `nuc gate`. A machine without `nuc` may lack bash as well.
- **`reference-transaction` guards the local `main` in sh.** It would close the gap named under
  *Consequences*. But it would repeat in sh what `nuc` decides from `origin/main` and the whole
  transaction, and no parity harness would compare it.
- **One key for the warning and the refusal.** The exit code tells them apart, but a reader of a log
  sees the line alone.
- **Keep the key `missing` for the refusal.** No key would go, but a reader that takes it for "every
  hook refuses" would be wrong.
- **The shim runs the bash runner and the bash documentation check** — what the contract decided
  before 2026-12-13. The hooks kept needing bash for checks `nuc` ports.
- **An option per check, such as `nuc gate --docs`.** Short, but each check the shims run would add
  an option, and the template names its lines by label already.
- **Select the line by its script, `--only scripts/check-docs.sh`.** A path the release keeps, but
  a declared check has no script, and the label is what the summary prints.
- **`nuc check` for the documentation check.** No new option, but it runs only the rules
  `nuc.toml` turns on and never falls back to the bash. A project that has not turned the rules on
  would get no documentation check at all.
- **The shim's own refusals without a key** — what the contract decided before
  2026-11-15. A test of the hooks could assert those refusals only by their wording.
- **Every refusal of a shim under `hook/<hook>`** — one area for all, but `hook/pre-push` is no
  rule ID, and `nuc.toml` and `nuc explain` know only rule IDs.
- **One code for "the checks run now", the check fixed per hook** — what the first hook contract
  decided. `pre-commit` runs one of two checks by the git state, and one code cannot say which.
- **The shim chooses by `MERGE_HEAD`** — no new code, but the shim would read the git state
  itself, which `nuc` decides and the scenario harness compares through `nuc`, and the choice
  would be split between the two.
- **The name of the check in a file of the git directory** — no new code, but one more write and
  one more file of state between two calls, for a choice an exit code carries.
- **Two calls, no new exit code.** `nuc hook pre-push` refuses or passes, and a second call,
  `--needs-checks`, answers 0 or 1. The shim would have to buffer standard input, which git hands
  over once, and 1 would mean "no" here but "finding" everywhere else.
- **A verdict on the standard output.** No new code would be needed, but the command line keeps
  the standard output for findings, and a shim would have to parse text.
- **`nuc hook` runs the checks itself.** The shim would be the simplest, but `nuc hook` would
  execute repository content, which Q-7 allows `nuc gate` alone. A hook's decision and the checks
  stay apart, and the scenario harness compares the decision alone.
- **The green-tree record left in the shim.** It is not ported and gets no parity, and the shim
  would carry logic that the scenario harness cannot reach through `nuc`.
- **The tree recomputed at `--record`.** No file is needed, but a check that touches the working
  tree, or a call from a linked worktree, records another tree or none.
- **Shims in bash.** Closer to the bash hooks, but they need bash on Windows and break Q-4's "no
  bash on the `PATH`" for every hook, the ones that run no check included.
- **The hooks refuse without `nuc.toml`, as `nuc check` does.** One rule for every command, but
  the template's fixtures and every project without `nuc.toml` would refuse every commit, and
  parity could not hold.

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
- The template's `.githooks/` and `scripts/test-git-hooks.sh` at v0.11.0 and v0.11.1, the
  releases the corpus pins with bash hooks, the oracle: identical in behaviour. Their `pre-commit`
  runs `scripts/check-docs.sh` on every commit off `main` that concludes no merge.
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
- `NUC-checks-run-by-nuc §3` of template release v0.16.0 and its map of the bash ADR,
  read at its tag; and #229, point 3.

## Consequences

- Positive:
  - a tree on a release without a runner keeps its checks in the hooks (Q-1);
  - the shims stay as they are, for they run the same commands on the same answers;
  - git stays usable on a machine without `nuc`, and `main` stays guarded there (G-5);
  - every decision a hook takes is ported and compared, the record of green trees included
    (G-2, Q-2);
  - `nuc hook` runs no repository content, and `nuc gate` runs only what Q-7 allows it;
  - an unknown or crashing answer stops the hook (Q-1);
  - a commit, merge, or move of `main` that runs no check needs no bash.
- Negative / trade-offs:
  - a project that deletes its runner on a release that ships one still passes its commits, merges,
    and pushes off `main` unchecked and without a word, as before;
  - so does a project on a release without a runner that loses its `nuc.toml`. CI finds both, since
    `nuc gate` fails there;
  - a project with `nuc.toml` and without a runner sees its hooks turn red by the update of `nuc` in
    three cases. Its README has no release line, says `unreleased`, or names a release newer than
    `nuc` knows. Its hooks had no check before. Such a project was not green, since `nuc gate` exits
    2 there before the update as well, so Q-6 holds;
  - such a project, its rule of a check on, has its commits, merges, and pushes off `main` stop as
    not decided, exit 2, where `nuc` cannot read its README, such as one with a NUL byte or a link
    outside the repository. Its hooks had no check there before either;
  - without `nuc`, a commit, a merge, or a push off `main` passes unchecked until CI runs, the
    exception Q-1 names;
  - without `nuc`, three guards are gone: the rules of `feat/` branches, the refusal of fixups, and
    the guard of the local `main` against a commit `origin/main` lacks. So a fast-forward, a
    cherry-pick, or a reset moves the local `main` without a word. The push to the remote's `main`
    is refused still, and the pull request holds the rest;
  - a red refusal cites `NUC-checks-run-by-nuc §3` on every tree. A tree whose base lacks that ADR
    reads a citation it cannot follow, and `docs/base-blobs` fails such a base;
  - a key goes in release 0.16.0, a minor, since it raised the floor to template v0.16.0
    ([OPS-nuc-minor-names-its-floor](OPS-nuc-minor-names-its-floor.md));
  - `nuc hook` has two exit codes more than every other command, as
    [API-command-line-and-claim-exits](API-command-line-and-claim-exits.md) states;
  - the hooks read `nuc.toml` differently from `nuc check`, as
    API-toml-rules-and-hooks states;
  - the checks a hook runs stay bash until they are ported, and a new shim needs a `nuc` that
    knows `nuc gate`, which the `minimum` of `nuc.toml` names with the shims' release;
  - the shims name a check by its label, which the list of a release without a runner keeps. A tree
    whose runner lacks the label runs no documentation check in its hooks, as a bash hook without
    the check;
  - a second file in the git directory carries state between two calls, and a push the user
    aborts leaves it behind, which only a later push overwrites;
  - every check a hook runs takes the lock of `nuc gate`. A commit off `main` or a merge waits
    while another `nuc gate` runs in any worktree of the repository, a full run for minutes. The
    bash documentation check took no lock. The lock keeps the check from running beside one that
    writes the tree. A run that inherits `NUC_GATE_LOCK_HOLDER` takes no lock.
- Positive: where the tree can be told clean, a push is never decided by a change it does not
  carry, and the refusal names the paths
  and the way out (#255).
- Positive: a clean tree runs as before, and the shims run as before.
- Negative: a push from a dirty tree needs a commit, a stash, a clean worktree, or `--no-verify`.
  An untracked file that git does not ignore counts.
- Negative: where the tree cannot be told clean without a command of the repository, the checks
  still judge the working tree, as before.
- Negative: the five shims change in their header comment alone, and the row of 0.16.1 of the pin
  table takes their new blobs.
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
- that each of them, its rule on in `nuc.toml`, answers its check without a runner where the README
  names a release newer than any `nuc` knows;
- that each of them does so where the README names v0.16.0;
- that a README no hook can read refuses nothing where the rule of the check is off;
- that each of them does so where the README names no release;
- that `nuc gate --only "Documentation consistency"` runs the entry of the list of v0.16.0;
- that a canary script stays unrun when `nuc hook <name>` is called directly;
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
- that a tree with a checked-out submodule runs the check, with the notice.

`tests/isolation.rs` cites this ADR and checks that a canary filter stays unrun while the
uncommitted paths are read (Q-7). `tests/contract.rule-keys` lists `hook/push-checks:dirty`.

Tests in `tests/contract.rs`, cited with `Verifies: API-pre-push-names-uncommitted-paths`, check:

- that `nuc gate --only` runs exactly the check of its label;
- that `nuc gate --only` given twice without `--ci` exits 2;
- that it exits 2 on a label no check carries or two checks carry;
- that it skips a self-test the branch left alone under `--changed`.
