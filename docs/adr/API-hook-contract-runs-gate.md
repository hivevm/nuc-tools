# API-hook-contract-runs-gate: A POSIX sh shim hands each hook to `nuc hook <name>`, which decides from the git state and answers 0, 1, 2, 3, or 4, the shim runs the hook's check through `nuc gate` on 3 and the documentation check through `nuc gate --only` on 4, and every refusal of a shim ends in its key

- **Status:** ⚪ superseded by API-hook-contract-without-nuc
- **Date:** 2026-12-20
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc hook` command and its source, the reference shims under `shims/`, the `hook/` rule IDs, the files `nuc hook` writes in the git directory, and the merge driver of the ADR index, the keys and wording of the shims' own refusals, the command each shim runs as its check, and the `--only` option of `nuc gate`
- **Supersedes:** [API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md)
## Context

[API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md) decided every clause below but
what the shim runs. It had the shim run the bash runner and the bash documentation check.
[API-gate-runs-check-all-list](API-gate-runs-check-all-list.md) adds `nuc gate`, which runs the
runner's list with each ported check in-process, and G-11 asks the hooks to run it. The
documentation check runs on every commit off `main` and in every merge. It is one line of the
runner's list, labelled `Documentation consistency` in every template tree of the parity corpus,
v0.11.0 to v0.12.0. So the shim names that line by its label, and `nuc gate` runs it alone. This
ADR restates the old decision with the shim's command changed and the option that selects one
line.

G-2 asks that a hook through the shim refuse or pass exactly as the bash hook of the release does.
G-3 asks the same for the merge driver of the ADR index. G-5 asks that a hook fail closed when
`nuc` is missing or too old. Q-7 forbids `nuc` to run repository content. Three of the four bash
hooks do run repository content, and they must:
- `pre-commit` runs `scripts/check-all.sh --changed` on a commit that concludes a conflicted merge,
  and from template release v0.9.0 `scripts/check-docs.sh` on every other commit off `main`;
- `pre-merge-commit` runs `scripts/check-docs.sh`;
- `pre-push` runs `scripts/check-all.sh --changed` unless the tree is in the record of green
  trees, and records the tree once the checks pass.

So the work is split. `nuc hook` decides from the git state, and the shim runs the check through
`nuc gate`. From
v0.9.0, one hook runs one of two checks by the git state, so the answer that the checks run now
has to say which.

The command line gives every command the exit codes 0, 1, and 2 and keeps the standard output for
findings, so "the checks run now" needs a code of its own, which
[API-command-line-with-measure](API-command-line-with-measure.md) gives `nuc hook` alone.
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
([API-command-line-with-measure](API-command-line-with-measure.md)), but a shim refuses on its own
in four cases: `nuc` is missing, it answers a code the shim does not know, git names no work tree,
and the check the shim runs is red. Those lines carry no key, and the clause they cite differs from
shim to shim: `NUC-checks-are-bash §6`, `AGENTS.md, section 6`, or `AGENTS.md, section 5`. The
template was to switch its hooks to the shims, which it did at release v0.12.0, and its self-test
of the hooks was to assert keys and exit codes, not wording, so that a normalization's map can
run over the tree while the messages of `nuc` are compiled. A refusal without a key cannot be
asserted that way.

## Decision

We will have a reference shim in POSIX sh hand each hook to `nuc hook <name>`, which answers from
the git state, and run the hook's check through `nuc gate`.

- **The hand-over:** the shim hands `nuc hook <name>` git's arguments and standard input. `nuc`
  decides everything the git state decides. It answers with one of five exit codes:
  - 0, pass;
  - 1, refuse;
  - 2, cannot decide;
  - 3, pass so far, and the hook's check runs now;
  - 4, pass so far, and the documentation check runs now.

  The shim runs the hook's check through `nuc gate` on 3. It runs the documentation check through
  `nuc gate --only` on 4. It refuses on every code it does not name. Each refusal of its own ends
  in its key.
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
  - the hook's check script present, a test of existence, which reads nothing (Q-12);
  - the `hook/` rule that runs the check turned on;
  - for `pre-push`, a tree the record does not hold;
  - for the documentation check, the label `Documentation consistency`, byte for byte, on a `run`
    line of the runner's list.

  For the label, `nuc hook` reads `scripts/check-all.sh` through the tree, inside the repository
  (Q-12). It reads no other file of the repository for a check. A check `nuc.toml` declares under
  that label does not count.

  Where the runner's list lacks that label, or the runner is missing, the hook answers as the bash
  hook does without the documentation check. So `pre-commit` answers 0 there in place of 4, and
  `pre-merge-commit` answers 0 in place of 3, where they do not refuse (G-2). A runner that is no
  file counts as missing, as the bash's `-f` finds it.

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
  it refuses with a line that cites [NUC-checks-are-bash §6](NUC-checks-are-bash.md), the clause
  that runs the checks before a commit, a merge, and a push. The line ends in the key of the
  `hook/` rule that ran the check, with the reason `red`:
  - `[hook/merge-checks:red]` and `[hook/commit-docs:red]` from `pre-commit`;
  - `[hook/merge-docs:red]` from `pre-merge-commit`;
  - `[hook/push-checks:red]` from `pre-push`.

  A check the shim cannot run is red. Such are an exit 2 of `nuc gate`, bash missing for a line
  `nuc gate` runs as bash, and any other cause.
- **`--only <label>`:** `nuc gate --only <label>` runs exactly one check.
  - The check is the line of the runner's list, or the check `nuc.toml` declares, whose label
    equals `<label>` byte for byte.
  - Where no check has that label, or more than one has, `nuc gate` exits 2 before any check runs.
    Its refusal names the label.
  - `nuc gate` exits 2 as well before any check runs, and before it takes the lock, in these cases:
    - `--only` without a label, given twice, or written `--only=<label>`;
    - a `run` line of the list it cannot read, as a full run reads the list whole;
    - a `nuc.toml` it cannot read, which hides the labels it declares.

    A full run exits 1 on such a `nuc.toml`, with one check that fails in place of the declared
    ones. Under `--only` no label can be decided, so the run is not decided.
  - A declared check that `--only` leaves out is neither held to `checks.yml` nor run.
  - The check runs as it runs in a full run: in-process, as bash, or skipped as a self-test left to
    CI.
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
    tree is clean, otherwise none.
  - A tree the record holds answers 0, with the skip notice.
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
- **Findings:** a refusal is a finding in the line form of
  [API-command-line-declares-checks](API-command-line-declares-checks.md), its key included.
  - Its location for a hook is the ref it guards, such as `refs/heads/main`.
  - Its rule ID is in the area `hook/`.
  - The check a hook runs is a `hook/` rule as well. So a `nuc.toml` that turns it off keeps the
    shim from running the check.
  - Notices go to the standard error and decide nothing. They are no rule, and `nuc` writes them
    whatever `nuc.toml` lists.
- **`nuc.toml` and the release:** the *Hooks* clause of
  [API-releases-decided-from-v0-11](API-releases-decided-from-v0-11.md) decides how `nuc
  hook` reads them, with and without `nuc.toml`. It is stated there only. The exit codes 3 and 4
  and the ref as location are stated in API-command-line-declares-checks.
- **Merge driver:** `.gitattributes` names the driver `adr-index` for `docs/adr/README.md`. The git
  configuration `merge.adr-index.driver` names its shim.
  - Git calls the shim with the base, ours, theirs, and the three labels.
  - `nuc` writes the merged file into ours.
  - It exits 0 on a merge, 1 on a conflict, and 2 when it cannot decide.
  - The shim passes the code through, and git takes every non-zero code as a conflict.
- **The shims:** one per hook of the template and one for the merge driver, under `shims/`, in
  POSIX sh.
  - Each finds `nuc` on the `PATH`. Without it, the shim exits 1 with a message naming how to
    install `nuc` from its releases
    ([OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md)).
  - `nuc` itself reports a `nuc` too old for `nuc.toml`.
- **The keys of a shim's own refusals:** in the area `shim/`, under the name of the hook, so that
  no `nuc.toml` lists them:
  - `[shim/<hook>:missing]` where `nuc` is missing;
  - `[shim/<hook>:unknown]` on a code the shim does not know;
  - `[shim/<hook>:outside]` where git names no work tree.

  The list of keys beside the contract's test holds them with the keys of `nuc`.

**Out of scope:**
- the names of the `hook/` rules, set where each hook was ported;
- what `nuc gate` runs and how, which API-gate-runs-check-all-list decides;
- the wording of the messages, beyond what the scenario harness compares;
- this repository's and the template's switch-over to the shims that run `nuc gate`;
- the installation of `nuc`.

## Alternatives considered

- **The shim runs the bash runner and the bash documentation check** — what the contract decided
  before, accepted on 2026-11-17 with every other clause of this one. The hooks kept needing bash
  for checks `nuc` ports, so this ADR replaced that clause.
- **An option per check, such as `nuc gate --docs`.** Short, but each check the shims run would add
  an option, and the template names its lines by label already.
- **Select the line by its script, `--only scripts/check-docs.sh`.** A path the release keeps, but
  a declared check has no script, and the label is what the summary prints.
- **`nuc check` for the documentation check.** No new option, but it runs only the rules
  `nuc.toml` turns on and never falls back to the bash. A project that has not turned the rules on
  would get no documentation check at all.

- **The shim's own refusals without a key** — what the contract decided before, accepted on
  2026-11-15 with every other clause of this one. A test of the hooks could assert those refusals
  only by their wording, and the template's self-test is to assert keys, so this ADR replaced that
  clause.
- **Every refusal of a shim under `hook/<hook>`** — one area for all, but `hook/pre-push` is no
  rule ID, and `nuc.toml` and `nuc explain` know only rule IDs.

- **One code for "the checks run now", the check fixed per hook** — what the first hook contract
  decided, accepted on 2026-11-06 with every other clause of this one. From v0.9.0 `pre-commit`
  runs one of two checks by the git state, and one code cannot say which, so this ADR replaced
  that clause.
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
- pre-commit and lefthook, from memory and not checked here: both put a thin generated script in
  the hooks directory that hands over to an installed binary and fails when it is missing.

## Consequences

- Positive:
  - every decision a hook takes is ported and compared, the record of green trees included
    (G-2, Q-2);
  - `nuc hook` runs no repository content, and `nuc gate` runs only what Q-7 allows it;
  - an unknown or crashing answer stops the hook (Q-1);
  - a commit, merge, or move of `main` that runs no check needs no bash.
- Negative / trade-offs:
  - `nuc hook` has two exit codes more than every other command, as
    [API-command-line-declares-checks](API-command-line-declares-checks.md) states;
  - the hooks read `nuc.toml` differently from `nuc check`, as API-releases-decided-from-v0-11
    states;
  - the checks a hook runs stay bash until they are ported, and a new shim needs a `nuc` that
    knows `nuc gate`, which the `minimum` of `nuc.toml` names with the shims' release;
  - the shims name a line of the runner by its label. A tree whose runner lacks the label runs no
    documentation check in its hooks, as a bash hook without the check;
  - a second file in the git directory carries state between two calls, and a push the user
    aborts leaves it behind, which only a later push overwrites;
  - every check a hook runs takes the lock of `nuc gate`. A commit off `main` or a merge waits
    while another `nuc gate` runs in any worktree of the repository, a full run for minutes. The
    bash documentation check took no lock. The lock keeps the check from running beside one that
    writes the tree. A run that inherits `NUC_GATE_LOCK_HOLDER` takes no lock.
- Follow-ups: the template's take-up of the shims that run `nuc gate`.

## Enforcement

The scenario harness of [TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md)
runs every hook through its shim.

Tests in `tests/hooks.rs`, cited with `Verifies: API-hook-contract-runs-gate`, check:

- that each shim exits non-zero on exit 1, 2, 101, and an unnamed code from a stand-in `nuc`;
- that each shim exits non-zero on a missing `nuc`, with the install message;
- that each refusal of a shim's own ends in its key under `shim/` for a missing `nuc`, an unknown
  code, and no work tree;
- that a red check's refusal ends in the key of the check's `hook/` rule;
- that the list of keys beside the contract's test holds every key a shim writes;
- that a shim runs `nuc gate --changed` or `nuc gate --only "Documentation consistency"` only
  where this ADR says;
- that the shims of the hooks other than `pre-commit` refuse on 4;
- that a red or unrunnable check refuses, a `nuc` without `nuc gate` included;
- that `nuc hook pre-commit` answers 4 on a commit off `main` that concludes no merge;
- that `nuc hook pre-commit` and `nuc hook pre-merge-commit` answer 0 in place of 4 and 3 where the
  runner's list lacks the label `Documentation consistency`, or the runner is missing;
- that they answer the check where the runner or its list cannot be read, or the runner leads
  outside the repository;
- that the shim then refuses red;
- that a canary script stays unrun when `nuc hook <name>` is called directly;
- that `--record` records the pending tree, not one computed after a check changed the working
  tree;
- that a failed `--record` lets the push pass;
- that `nuc hook pre-commit` without `nuc.toml` refuses a commit on `main` and exits 0 on a
  branch;
- that `nuc hook pre-commit` with a `nuc.toml` that lists no `hook/` rule exits 0 on `main` and on
  a conflicted merge, without running the check.

Tests in `tests/contract.rs`, cited with `Verifies: API-hook-contract-runs-gate`, check:

- that `nuc gate --only` runs exactly the check of its label;
- that it exits 2 on a label no check carries or two checks carry;
- that it skips a self-test the branch left alone under `--changed`.
