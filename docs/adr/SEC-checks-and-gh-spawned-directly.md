# SEC-checks-and-gh-spawned-directly: `nuc gate` alone executes repository content: the checks `nuc.toml` declares, as argument vectors spawned directly and never through a shell, with the files git lists for their pathspecs that the work tree has, on the call of a user, a shim, or a job of CI that runs a released `nuc`, the gate jobs of `checks.yml` may split them by label, and `nuc sense repo-settings` alone spawns `gh` beside git, found on the `PATH` alone and run from the root without git's repository variables

- **Status:** 🟢 accepted
- **Date:** 2026-12-30
- **Deciders:** Markus Brigl
- **Applies to:** every process `nuc` spawns other than git, the checks `nuc.toml` declares and how `nuc` reads them, the environment, the working directory, and the output of each process `nuc gate` spawns, the rule that holds the declared checks to `.github/workflows/checks.yml`, the jobs of CI that run `nuc gate --ci`, the option `--only` of `nuc gate --ci`, the rule `github/check-lists` where it reads a gate job that runs a subset, the cases of `tests/tables.cases` this ADR moves, the canary tests of Q-7, and how `nuc sense repo-settings` finds `gh`, with the environment, the working directory, and the output of the process
- **Supersedes:** [SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md)
- **Extends:** [NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md)

## Context

Q-7 forbids `nuc` to execute repository content, and *Threats* names it among what the system must
never do. Both except `nuc gate`: it executes only the checks `nuc.toml` declares, each spawned
directly and never through a shell. The constraints name the git CLI as the runtime dependency of
`nuc`, and let `nuc gate` alone spawn the programs the declared checks name. Every other command
spawns git alone, with command-running configuration neutralized
([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md),
[SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md)).
[ARCH-rules-ported-gh-for-settings](ARCH-rules-ported-gh-for-settings.md) records that exception for
`src/`.

From template release v0.16.0 on, the template ships no bash, and `nuc` runs the list it carries
in-process ([API-gate-runs-lists-per-release](API-gate-runs-lists-per-release.md)). A project
keeps each check `nuc` does not port, the shell lint among them, as a check it declares in
`nuc.toml`. The maintainer decided on 2026-12-13 that a declared check is a command with its
arguments and no shell. A declared check is repository content, so `nuc gate` executes repository
content by design.

The contributor who commits or pushes on a branch already runs whatever that branch's checks say.
Before `nuc`, the shim ran the template's scripts, and they ran every script the branch carried.
`nuc gate` adds no actor and no boundary: the trust is the contributor's in the branch they work
on. In this repository, CI runs `nuc gate --ci` of a released `nuc`, as
[SEC-gates-run-a-released-nuc](SEC-gates-run-a-released-nuc.md) decides.

A shell would add one more interpreter of repository content: quoting, expansion, and redirection
the declared text could use to do what no reviewer reads as a check. An argument vector, spawned
directly, runs exactly the program and the arguments it names.

The name of a program is no safer than the way it is found. Under POSIX, an empty entry of the
`PATH` names the current working directory, and `nuc gate` runs from the root of the repository.
On Windows, `std::process::Command` resolves a name that is no absolute path itself. It searches
the directory of the running executable and two system directories before the parent's `PATH`.
`cmd.exe` runs a batch file, `.bat` or `.cmd`, and splits its arguments by rules of its own. Rust
before 1.77.2 escaped those arguments wrongly (CVE-2024-24576), and later releases refuse an
argument they cannot escape.

A lint over the project's own scripts lists every file, and a list written out falls behind a new
script. This repository and a derived project each wrote a script that lists the files by
`git ls-files` and runs the lint on them. The maintainer decided on 2026-12-26 that a declared
check names a pathspec, which `nuc` expands by git into arguments, with no shell. git reads a
pathspec as data: it matches the paths of its index and the working tree, and runs nothing.
`git ls-files` also lists a tracked file the work tree has deleted and the index still holds. A
program handed such a path fails on a file that is not there. A review of the take-up of `nuc`
0.14.0 found that on 2026-12-26.

The template's CI job runs `nuc gate --ci`. The maintainer decided on 2026-12-21 that a step
`nuc gate --ci` counts for every declared check, since it runs them all. The design revision of
2026-12-22 found that the code lets a declared check whose own words name `nuc gate` be run by a
step of the same words, and reads no `on:`. The human decided that day that the record says what
the code does. What holds a CI job that executes a change is what it can reach. A job without a
secret and without write access gives a hostile change nothing to take.

Template release v0.18.0 still ships `.github/scripts/sensor-repo-settings.sh`, which asks the host
through `gh` (nuc-tools#288). The maintainer decided on 2026-12-30 that `nuc sense repo-settings`
ports it and spawns `gh` for it, on a maintainer's instruction alone. Two things decide how safe
that spawn is. The first is which program runs. The script ran the command its variable `GH` named,
a test's stand-in or any other. The second is which repository `gh` resolves. `gh repo view` asks
git of the directory it runs in. A caller's `GIT_DIR` or `GIT_WORK_TREE` would point that git at
another repository, against Q-9. With `gh` 2.106.1, read on 2026-12-30 under `GIT_TRACE`,
`gh repo view` runs `git config --get-regexp` for the remotes `gh` resolved, and `git remote -v`.
`gh api` with a path of its own runs no git. Neither git command runs a command the configuration
names. `gh` signs in through its own web flow and keeps its credentials in its own configuration
(NUC-main-only-via-pr §3).

The rule of the one list ([NUC-checks-run-by-nuc §3](NUC-checks-run-by-nuc.md)) holds the entries
of the list `nuc` carries, the workflows, and the required checks together. A declared check is no
entry of that list. Without a rule of its own it could run in the local gate and nowhere in CI.

A derived project on template release v0.15.0 builds and tests its product on three platforms and
two stores, one job each in `checks.yml` (hivevm/nuc#174, nuc-tools#227). `checks/declared` and
`github/check-lists` accepted one step `nuc gate --ci` for every declared check, in one job. So
the project moved its jobs to a second workflow. It then needed an ADR of its own on where they
run, and a structural test of some 350 lines that the second workflow runs each declared check. It
needed an environment variable by which the checks job skips those checks, and required checks
that name the jobs of the second workflow by hand. The finding reports 274 s of checks and two
review rounds for it.

On 2026-12-26 the maintainer decided that each gate job of `checks.yml` may run
`nuc gate --ci <target> <base> <head> --only <label>`, the option repeated. Every declared check
still runs in CI, and no job decides a check another skips. On 2026-12-27 the maintainer decided
that under `--ci` each gate job holds every declared check to `checks.yml` and runs
`github/check-lists`, whatever `--only` selects. Without that, a split in which every job names its
checks would leave a check no job runs, and CI would pass it in silence.

The base of the template has CI run the checks in one job
([NUC-host-is-an-adapter §4](NUC-host-is-an-adapter.md), `NUC-checks-run-by-nuc §3`). Until a
template release lets that clause split the gate, a project that splits narrows it in an ADR of its
own (NUC-base-is-fixed §1). The maintainer decided so on 2026-12-27, and raises the split in the
template (DEV-checks-change-here-against-copies §3). A change of what a check decides is this
repository's to make (DEV-checks-change-here-against-copies §2).

## Decision

We will have `nuc gate` alone execute repository content, spawned directly as argument vectors, for
a user, a shim, or a CI job. The gate jobs of CI may split the declared checks by label. Beside git,
`nuc sense repo-settings` alone spawns `gh`, found on the `PATH` alone.

1. **One command.** `nuc gate` is the only command of `nuc` that executes repository content. Beside
   it, only `nuc sense repo-settings` spawns a process other than git, `gh`, as clause 12 decides.
   Every other command spawns git alone and executes no repository content.
   [ARCH-rules-ported-gh-for-settings](ARCH-rules-ported-gh-for-settings.md) records both exceptions
   for `src/`.
2. **What it executes.** `nuc gate` executes each check `nuc.toml` declares, and nothing else.
   - A tree whose template release ships a runner had `nuc gate` run each `run` line of
     `scripts/check-all.sh` it did not port, as bash. Such a tree is below the floor v0.16.0, which
     `nuc` refuses (API-floor-at-v0-16-0). So `nuc gate` executes no script of a runner.
3. **The declared checks.** `nuc.toml` declares each check with a label and an argument vector. The
   vector is a program and its arguments, each a string. `nuc` must refuse a declared check with an
   empty vector, as it refuses any other malformed key.
   - `nuc` must refuse a program that names a path, such as one with a slash or a backslash. A
     script of the repository runs only as an argument to a program on the `PATH`.
   - `nuc gate` must resolve each program itself, over the absolute entries of the `PATH`, in their
     order. It must skip an empty entry and a relative one.
   - `nuc gate` must spawn the absolute path it found, so that no search of the platform runs.
   - On Windows, `nuc gate` must append `.exe` to a name without an ending, such as `cargo`, and
     look up `cargo.exe`. It must accept only a file ending in `.exe`.
   - On Windows, `nuc` must refuse a program named with another ending, such as `.bat` or `.cmd`.
   - A program found nowhere is a check that cannot run.
4. **No shell.** `nuc gate` must spawn each process directly, with the vector as its arguments. It
   must never hand a declared check to a shell or expand anything in it, but its `files` as clause 9
   decides.
5. **The process.** Each process runs from the root of the repository. It gets the environment
   `nuc gate` got, without the variables `git rev-parse --local-env-vars` names. `nuc gate`
   relays its output and its exit code, and decides nothing on its content.
6. **Its writes.** `nuc gate` itself writes only its lock. By default the lock lies inside the git
   directory of the repository, so `nuc gate` writes nothing outside it (Q-8).
   - `NUC_GATE_LOCK` may name another place. That place is the user's own choice, as a path a
     user hands any command is, and Q-8 does not hold it.
   - What a process `nuc gate` spawns writes is that process's.
7. **On a call only.** `nuc gate` runs only where a user, a shim, or a job of CI calls it. No other
   command of `nuc` calls it. It trusts the checkout, as the contributor who runs the branch's
   checks does.
   - A job of CI may run `nuc gate --ci` as the gate of a change.
   - Such a job must run a released `nuc`, verified against the checksums of its release. It must
     not run a `nuc` built from the change.
   - Such a job must hold no secret and no token with write access, since it executes what the
     change brings. On GitHub, it must not run on `pull_request_target`.
   - The README of `nuc` must state these conditions where it describes `--ci`.
   - The gates of this repository run what
     [SEC-gates-run-a-released-nuc](SEC-gates-run-a-released-nuc.md) decides: `nuc gate` of a
     released `nuc`, in the hooks and in CI.
   - The tests run the `nuc gate` being built on fixtures, as
     [SEC-gates-run-a-released-nuc §5](SEC-gates-run-a-released-nuc.md) lets them run the build.
8. **The fourth list.** Each declared check must run in a job of `checks.yml`. A rule of `nuc` fails
   where one does not. Two kinds of step run it. One has the check itself as its `run`, with the
   same program and arguments. The other runs `nuc gate --ci`, which runs every declared check, or
   those its options `--only` name.
   - A step runs `nuc gate --ci` where its `run` is one line of the words `nuc gate --ci` and three
     words more, then none or more options `--only <label>`. `--verbose` may stand before `--ci` or
     at the end.
   - Each of the three words is a variable in double quotes, such as `"$BASE"`. Its name holds
     capital letters, digits, and `_` alone.
   - The label of each `--only` is one word in one of three forms. It is the label as it stands,
     where the label holds no blank and no character a POSIX shell reads specially. It is the label
     in double quotes, where the label holds no `"`, `$`, backtick, backslash, or line break. Or it
     is the label in single quotes, where the label holds no `'` and no line break.
   - A step `nuc gate --ci` without `--only` runs every declared check. A step with `--only` runs
     each declared check whose label one of its options names, and no other.
   - A declared check runs where some job of `checks.yml` runs it, by the whole list or by its
     label. Several jobs may each run a subset, and two jobs may run one check.
   - On a tree without `.github/`, no declared check is held to a job, as
     API-tree-without-adapter-reports-nothing decides.
   - Every other `run` that names `nuc gate` counts as no step `nuc gate --ci`. It runs a declared
     check whose own words it equals, as every `run` does, and no other.
   - What keeps a step from counting for a declared check, such as its own `shell:`, keeps it from
     counting as `nuc gate --ci` as well.
   - A step `nuc gate --ci` with an `if:` or a `continue-on-error:` counts for none, and so does one
     in a job with either.
   - A step `nuc gate --ci` in a job with a `needs:` counts for none. A job is skipped with a job it
     needs, and then no declared check runs.
   - A step that runs `nuc gate --ci` through the Action counts for none. The Action may install
     `nuc` for a later `run`.
   - A `run` matches a declared check where it is one line whose words, split at spaces, equal the
     vector.
   - The rule reads no `on:`. A step counts whatever event triggers its workflow, a workflow that
     only `workflow_dispatch` triggers included.
   - A `run` with a quote, a backslash, a `$`, or another character a shell reads specially
     matches no declared check. The rule reads no shell syntax.
   - `nuc` must refuse a declared argument with a space, a tab, a line break, or a character a
     POSIX shell reads specially, when it reads `nuc.toml`. The refusal names the check and the
     character. No `run` matches such an argument.
   - A declared check with `files` runs only in a step `nuc gate --ci`, by the whole list or by its
     label. No other `run` matches it, since the files it runs on are known only when the gate runs.
9. **The files of a declared check.** A declared check may name `files`, a list of git pathspecs.
   - `nuc gate` must list the files by git alone, as `git ls-files` lists them: tracked, and
     untracked but not ignored, for the pathspecs, their magic included.
   - It must run git as every other command of `nuc` runs it, with command-running configuration
     neutralized.
   - It must append each path git lists that the work tree has as a file to the vector. Each is one
     argument, in the order git lists them, and a symlink is not followed. A path the work tree
     lacks, or holds as a directory, is left out. No shell reads them, and `nuc` expands nothing in
     them.
   - A pathspec is no declared argument. The refusal of clause 8 of a character a shell reads
     does not read it, so `*` and `:!` stand in it.
   - A path git lists may hold any character, a space included. It reaches the program as one
     argument, as clause 4 asks.
   - A path that starts with `-` reaches the program as it stands. The project writes the `--`
     its program needs before the files, at the end of `run`.
   - Where git fails, the check cannot run, as a program found nowhere cannot.
10. **The split across jobs.** The split of clause 8 asks the following of every tree `nuc` decides.
    - `nuc gate --ci` takes `--only <label>` once or more. Each option names one check of the list
      `nuc` carries or one check `nuc.toml` declares. The run starts those checks, each once, and
      what the next item adds, with the range `--ci` gives. A label given twice, or one that no
      check or two checks carry, is not decided. `--ci` beside `--changed` stays not decided.
      Clauses 2 and 4 of API-gate-runs-lists-per-release give the options so.
    - Under `--ci`, whatever `--only` selects, `nuc gate` holds every declared check to
      `checks.yml`, as clause 8 decides, and runs `github/check-lists`, each where `nuc.toml` turns
      its rule on. A finding of either fails the run, as a check that fails. So each gate job finds
      a declared check or an entry of the list that no job runs.
    - Without `--ci`, `--only` stays as API-pre-push-names-uncommitted-paths decides it: once, for
      one check.
    - `github/check-lists` holds each entry of the list `nuc` carries to some job, as
      API-check-lists-hold-every-gate §3 decides, with the reasons `missed` and `label`.
    - The required checks between the markers of `CONTRIBUTING.md` name each gate job of
      `checks.yml`, as they name the one job without a split.
    - Every other condition on a gate step and its job stays as clause 8 and the rule's ADRs decide
      it.
11. **The checks it changes.** The split changes the check `checks/declared` of a release without
    bash, as DEV-checks-change-here-against-copies §2 asks to name.
    - The first release it decides is v0.16.0. A tree that was green before the split stays green:
      a step without `--only` counts as before.
    - No copy holds a case of `checks/declared`, so none moves for it. The change of
      `github/check-lists` and its case are those of API-check-lists-hold-every-gate §3.
12. **`gh`.** `nuc sense repo-settings` spawns `gh`, and only where a user calls it. No hook, no
    list `nuc` carries, and no other command spawns it.
    - `nuc` must resolve `gh` as clause 3 resolves the program of a declared check: over the
      absolute entries of the `PATH`, in their order, as `gh.exe` on Windows. It must spawn the
      absolute path it found.
    - No variable may name another program in place of `gh`, as the script's `GH` did. A test puts a
      stand-in first on the `PATH`.
    - Where the `PATH` holds no `gh`, the sensor must exit 2 and spawn nothing.
    - Each process runs from the root of the repository. It gets the environment `nuc` got, without
      the variables `git rev-parse --local-env-vars` names, as clause 5 decides for a declared
      check. So the git that `gh` asks reads the repository `nuc` was pointed at, and `gh` keeps its
      sign-in.
    - `nuc` must hand `gh` only arguments of its own and the repository `gh` resolved. No text of
      the tree reaches them.
    - `nuc` must read the standard output of `gh` only as data of the report. It must print of it
      only what the report holds, and must not pass on the standard error of `gh`, as the script
      discarded it.
    - What `gh` sends over the network and stores is `gh`'s own, as Q-11 holds no sensor a
      maintainer runs by hand.

**Out of scope:**

- how a project deals its checks to its jobs, and which jobs it keeps;
- the keys and the syntax that declare a check in `nuc.toml`, which
  [API-command-line-explains-clauses](API-command-line-explains-clauses.md) decides;
- the range `--ci` hands `nuc gate`, which
  [API-gate-runs-lists-per-release](API-gate-runs-lists-per-release.md) decides;
- whether a derived project that splits needs an ADR of its own, which the template's base decides;
- the workflows of derived projects, which the template and their own ADRs decide;
- a sandbox for a declared check, such as a namespace without network;
- what `nuc sense repo-settings` asks `gh` and reports, which API-sensors-ported-settings-through-gh
  decides.

## Latitude

None.

## Alternatives considered

- **Only a step `nuc gate --ci` without options counts, in one job** — what
  an earlier ADR decided. It needs no `--only` beside `--ci`. But a
  project with product jobs on several platforms then moves them to a second workflow, as the next
  entry but one says.
- **A key `job` per table `[[check]]`, run by `nuc gate --ci --job <name>`** — the split would stand
  in `nuc.toml`, beside each check. But it adds a key and an option that name a job of the host,
  and a check of the list `nuc` carries has no table to hold it. The label already names each
  check, and `--only` already selects by it.
- **A second workflow, as hivevm/nuc#174 took it** — no change of `nuc`. But each project then
  needs an ADR, a structural test, a variable that skips the checks in the one job, and required
  checks named by hand. The rule would be worked around in each project instead of saying what it
  holds.
- **A step that names the checks it leaves out, `--skip <label>`** — one job could run the rest by
  the whole list. But a check added later would run in the job that skips nothing and in no other
  by intent, and two jobs could each leave out what the other runs.
- **One job without `--only` required** — the whole list and every declared check would run in it,
  and `--only` would change nothing else. But the project must keep a job it does not need, and a
  job that forgets it passes. The maintainer chose on 2026-12-27 that every `--ci` run judges the
  whole tree instead.
- **`--ci --only` holds only the checks it selects, as without `--ci`** — the first draft of the
  split. But a split in which every job names its checks runs `checks/declared` and
  `github/check-lists` over no job's whole tree, and a check no job runs passes CI (Q-1).
- **`--only` given more than once without `--ci` too** — one form for both. But no one asked for
  it, and the shims run one check.
- **Labels in double quotes alone** — one quoting form. But single quotes are the plainer shell
  form, with no expansion, and every label of the list holds a blank.
- **Narrow the ADRs of the gate's lists, of the rules that read them, and of the shims from here**
  — then three earlier ADRs; now API-gate-runs-lists-per-release, API-check-lists-hold-every-gate,
  and API-pre-push-names-uncommitted-paths. No restatement. But
  NUC-decisions-are-proposed-then-accepted §6 has a project change an ADR in force only by
  superseding it, and the maintainer chose so on 2026-12-27.
- **A subset where only the declared checks split, the list's entries in one job** — the rule
  reads less. But a job of the product would still have to run the whole list, and `--only` already
  selects an entry of the list as it selects a declared check.
- **Every path git lists, a deleted one included** — what an earlier ADR
  decided. It matches `git ls-files` byte for byte. But a program reads each argument
  as a file, and a deleted one fails the check on a file that is not there, until the deletion is
  staged.
- **`git ls-files --deleted` taken away** — a second call to git that lists the deleted paths. It
  stays by git alone, but a path deleted and replaced by a directory still passes, and the work
  tree is what the program reads.
- **No pathspec; a script lists the files** — what an earlier ADR decided,
  until 2026-12-26. Each project that lints its own scripts writes and tests a script for it, which
  a key replaces.
- **A glob that `nuc` expands itself** — no git for it, but a pattern syntax of `nuc`'s own, which
  reads ignored files unless it reads `.gitignore` as git does.
- **The pathspec handed to the program**, as `shellcheck '*.sh'` — no expansion in `nuc`, but the
  program then needs a glob of its own, and most take a list of files.
- **A check with files matched by a step of its `run`** — the step would run the program without
  the files, so it would match a check it does not run.
- **Every other `run` that names `nuc gate` counts for no declared check** — what was decided
  until 2026-12-22. A declared check `nuc gate --changed` would then have no step that runs it but
  `nuc gate --ci`. The rule matches words and reads no shell, so a step of the same words runs what
  the check runs.
- **Count a step only under a trigger of pull requests** — the rule would read `on:` and its
  forms: a scalar, a list, and a mapping. The rule reads the workflow by its lines and columns,
  not as YAML, and no review asked for it.
- **Execute nothing; leave every script to the shim** — Q-7 would hold without an exception. But
  the hooks would keep needing bash for each script `nuc` does not port, and the project's own
  checks would need it as well.
- **A command line in `nuc.toml`, run by a shell** — one string per check, as a CI step writes it.
  A shell interprets the declared text, and `sh` on Windows is the one git bundles. A reviewer
  reads a check, and the shell may run more.
- **Declared checks run by `nuc check` as rules** — a rule decides on the tree by reading it; a
  process decides by what it does. One command that executes keeps every other command under Q-7
  as it stands.
- **A program named by a path in the repository** — it would run a file of the branch directly,
  which a reader takes for a program installed on the machine. A script still runs, but only as
  the argument of an interpreter the `PATH` names, where a reader sees it.
- **Trust only checks under a path `nuc` pins, such as `scripts/`** — a path pins nothing: a branch
  that changes a declared check changes the script as easily.
- **CI stays on the bash runner** — what an earlier record decided. A second program decides beside
  the port. But the template could then never drop its scripts, as v0.16.0 did.
- **`nuc gate --ci` leaves the declared checks out, and each stays a step of its own** — a project
  can spread them over jobs with their toolchains. But each check then stands in two places, and the
  local gate and CI run different lists.
- **Any `run` that names `nuc gate` counts for the declared checks** — a shorter rule, but a step
  `nuc gate --only <label>` runs one check, and `nuc gate --ci || true` never fails.
- **`nuc` refuses to run in a job that holds a secret** — `nuc` would have to guess from the
  environment what a secret is, and a wrong guess fails open.
- **`gh` named by a variable, as the script's `GH`** — a test sets a stand-in without touching the
  `PATH`. But any caller's environment could then run another program under the sensor's name. The
  template proposed on 2026-12-30 a stand-in first on the `PATH` instead.
- **`gh` with the environment cleared, as git's** — less reaches `gh`. But `gh` reads its sign-in
  and its host from variables such as `GH_TOKEN`, `GH_HOST`, and `XDG_CONFIG_HOME`. A list of what
  passes would fall behind each release of `gh`.
- **`gh` with git's repository variables kept, as the script ran it** — byte for byte the script.
  But a caller's `GIT_DIR` would have `gh` resolve another repository than the one `nuc` reads,
  against Q-9.
- **The repository named by `nuc` from the remote, handed to `gh` with `--repo`** — `gh` would run
  no git at all. But `nuc` would resolve the remote otherwise than `gh` does, which reads the remote
  `gh repo set-default` marked, and the report would name another repository than the script's.
- **The configuration of `gh`'s git neutralized by `GIT_CONFIG_COUNT`** — the keys `nuc` sets on its
  own git would reach `gh`'s too. But the two git commands `gh` runs start no command the
  configuration names, and a caller's own `GIT_CONFIG_COUNT` would have to be merged.
- **A list compared with the runner `scripts/check-all.sh` in place of `checks.yml`** — the runner
  ran scripts only. A declared check that is no script had no line there to match, and no release
  from v0.16.0 on ships a runner.

## Sources / Prior art

- [`docs/SPECIFICATION.md`](../SPECIFICATION.md): Q-7, Q-8, Q-10, Q-11, *Threats*, and the
  constraint on the runtime dependency.
- hivevm/nuc-tools#288 with the template's comment of 2026-12-30, and the maintainer's answers of
  that day. The template's `.github/scripts/sensor-repo-settings.sh` at v0.18.0.
- GitHub CLI 2.106.1, `gh repo view` and `gh api` run under `GIT_TRACE` on 2026-12-30; the manual of
  `gh environment` — <https://cli.github.com/manual/gh_help_environment>.
- Rust, `std::process::Command` — <https://doc.rust-lang.org/std/process/struct.Command.html>,
  read on 2026-12-13: an argument is passed literally, without a shell. On Windows, *Platform-
  specific behavior* lists the order of the search for a program that is no absolute path: the
  child's `PATH` where set, the directory of the current executable, the system directory, the
  Windows directory, then the parent's `PATH`. `cmd.exe` and `.bat` files decode arguments by
  rules of their own.
- The Rust Security Response WG, *Security advisory for the standard library (CVE-2024-24576)* —
  <https://blog.rust-lang.org/2024/04/09/cve-2024-24576/>, read on 2026-12-13: wrong escaping of
  the arguments of a batch file on Windows before Rust 1.77.2. Since then, spawning returns
  `InvalidInput` where an argument cannot be escaped.
- POSIX.1-2024, *Environment Variables*, `PATH` —
  <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap08.html>, read on 2026-12-13:
  "A zero-length prefix is a legacy feature that indicates the current working directory", and a
  name with a slash is not searched.
- pre-commit, *Creating new hooks* — <https://pre-commit.com/#creating-new-hooks> — and `hook_cmd`
  in its `pre_commit/lang_base.py`: a hook's `entry` and `args` run as an argument vector, without a
  shell.
- git, `git ls-files` — <https://git-scm.com/docs/git-ls-files>, and *gitglossary*, *pathspec*:
  the paths it lists for a pathspec, `--others --exclude-standard` for the untracked files that
  are not ignored.
- pre-commit, `files` and `types` of a hook, which pre-commit matches against the files git lists
  and hands to the hook's entry as arguments — <https://pre-commit.com/#hooks-files>.
- lefthook, *run* — <https://lefthook.dev/configuration/run/>: a command's `run` goes through `sh`,
  prior art for the alternative of a command line run by a shell.

## Consequences

- Positive: a project declares its checks as data a reviewer reads in full, and no shell sits
  between that data and the process (Q-7, Q-4).
- Positive: every command but `nuc gate` keeps executing nothing, and its canary tests stand as
  they are.
- Positive: where CI runs `nuc gate --ci`, a declared check stands in `nuc.toml` alone.
- Positive: a declared check runs on the files a pathspec names as they come and go, with no
  script of the project's own that lists them.
- Positive: a project with product jobs keeps them in `checks.yml`, each a gate job with its own
  setup. It needs no second workflow and no structural test of its own (G-11).
- Negative: `nuc` executes repository content. Q-7 and the constraint on the runtime dependency
  except `nuc gate` alone for it.
- Negative: `nuc sense repo-settings` needs `gh` and the network, and the constraint on the runtime
  dependency names `gh` only once the specification follows.
- Negative: `gh` runs git in the repository without the keys `nuc` neutralizes. A later release of
  `gh` that asks git more is held by no test of `nuc`.
- Negative: a stand-in for `gh` in a test must stand first on the `PATH`, on every platform.
- Negative: a process `nuc gate` spawns may write outside the repository, reach the network, or
  print a token, and `nuc` cannot hold it to Q-8, Q-10, or Q-11. The specification names that limit.
- Negative: the job that runs `nuc gate --ci` needs the program of every declared check it runs.
- Negative: that job waits for no other job, so it cannot follow a cheaper one.
- Negative: where CI runs a declared check as a step, the check and its step are two places for
  one command, held together by a rule.
- Negative: a change under review can edit `nuc.toml` and turn a rule off for its own run. The
  reviewer reads that file as part of the gate.
- Negative: `nuc` cannot see whether a derived project's job meets the conditions of clause 7.
- Negative: a check with `files` runs in CI only through `nuc gate --ci`.
- Negative: until a template release lets NUC-host-is-an-adapter §4 split the gate, a project that
  splits narrows that clause in an ADR of its own.
- Negative: a project that splits lists each label in some job. A check or an entry added later runs
  in no job until a job names it, and every gate job fails until then (Q-1).
- Negative: each gate job judges the whole of `nuc.toml` and the workflows, so a job of the product
  fails on a check another job forgot.
- Negative: a label with a `"`, `$`, backtick, or backslash cannot be named in a step. Its check
  runs only in a job without `--only`.
- Follow-ups:
  - whether a later declared check gets a sandbox;
  - the template's release that lets NUC-host-is-an-adapter §4 name several jobs, which the
    maintainer raises there.

## Enforcement

- The canary tests of Q-7 run every command of `nuc` but `nuc gate` on fixtures that would run a
  script, and the canary stays uncreated (clause 1). `no_command_but_gate_runs_a_declared_check`
  of `tests/contract.rs` cites this ADR.
- A structural test holds the processes of the shell (clauses 1 and 12). Only the module of
  `nuc gate` and the module that starts `gh` spawn one other than git. The test is
  `the_processes_src_starts_are_git_and_the_one_nuc_gate_resolves` of `tests/functional_core.rs`,
  and it cites this ADR.
- Contract tests of `nuc sense repo-settings` put a stand-in `gh` first on the `PATH` (clause 12).
  It records its working directory and its environment. They check that it runs from the root
  without `GIT_DIR`, and that a variable `GH` naming another program runs nothing. A `PATH` without
  `gh` exits 2. The stand-in's standard error does not reach the output. They cite this ADR.
- A contract test declares a check whose argument carries a space, a `$`, or a `;`, and `nuc`
  refuses it when it reads `nuc.toml`, naming the character (clause 8). It cites this ADR.
- A structural test holds that the module of `nuc gate` spawns the program it resolved and no
  shell, `sh -c` and `cmd /c` among them (clause 4). It cites this ADR.
- A contract test declares a check whose program names a path in the repository, and `nuc`
  refuses it before anything runs (clause 3). It cites this ADR.
- A contract test puts an empty entry and a relative entry first on the `PATH`. Each holds a
  program of the declared name that writes a canary. `nuc gate` runs the program of the first
  absolute entry, and the canary stays uncreated (clause 3). On Windows, a `.cmd` of that name is
  refused. It cites this ADR.
- A test of the rule of the fourth list holds each declared check to a step of `checks.yml`
  (clause 8). It holds a `run` with shell syntax to no match, and cites this ADR.
- The same test holds a step `nuc gate --ci "$INTO" "$BASE" "$HEAD_SHA"`, with and without
  `--verbose`, to a match for every declared check. It holds each of these to no match:
  - `nuc gate` without `--ci`;
  - a range word that is no variable in double quotes;
  - a line that goes on after the words, such as with `|| true`;
  - a step with its own `shell:` or `working-directory:`;
  - a step or a job with an `if:` or a `continue-on-error:`;
  - a step in a job with a `needs:`;
  - a `uses:` step of the Action.
- The same test reads two jobs that each run `nuc gate --ci` with `--only` (clause 8). It holds
  them to a match for each declared check one of them names, and to no match for one neither names.
  It holds a label in double quotes, one in single quotes, and a plain label to a match. It holds a
  label with a `$` in double quotes to no match. On a tree without `.github/`, it holds no declared
  check to a job.
- The contract tests of `nuc gate` run `--ci` with two options `--only` and check that only those
  checks run. They check that the run still fails on a declared check that no job of `checks.yml`
  runs. It fails as well on an entry of the list that no job runs. A label given twice, an unknown
  label, and `--ci` beside `--changed` exit 2 (clause 10). They cite this ADR.
- A second test holds a declared check `nuc gate --changed` to a match by a step of the same
  words. That step runs no other check. The test holds a step of a workflow that only
  `workflow_dispatch` triggers to a match too (clause 8). It cites this ADR.
- A contract test declares a check with `files`. Its tree holds a tracked file, an untracked one, an
  ignored one, and a path with a space. It also holds a tracked file removed from the work tree but
  not from the index. The program gets the tracked and the untracked file. It gets the path with a
  space as one argument, no ignored file, and no removed one (clause 9). It cites this ADR.
- A test of the rule of the fourth list holds a check with `files` to a step `nuc gate --ci`. It
  holds it to no step of its `run`'s words (clause 8). It cites this ADR.

**Not mechanically decidable:** the review holds these judgements:

- whether a job that runs `nuc gate --ci` runs a verified release and holds no secret and no write
  access (clause 7);
- whether the README of `nuc` states these conditions (clause 7);
- whether a workflow of this repository runs `nuc gate` as a gate under another name, such as a
  command assembled from variables (clause 7).
