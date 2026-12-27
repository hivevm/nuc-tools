# SEC-gate-runs-checks-on-files: `nuc gate` alone executes repository content: the scripts of `scripts/check-all.sh` it does not port and the checks `nuc.toml` declares as argument vectors, with the files git lists for their pathspecs that the work tree has, each spawned directly and never through `sh -c`, on the call of a user, a shim, or a job of CI that runs a released `nuc`

- **Status:** ⚪ superseded by SEC-gate-jobs-split-declared-checks
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** every process `nuc` spawns other than git, the checks `nuc.toml` declares and how `nuc` reads them, the environment, the working directory, and the output of each process `nuc gate` spawns, the rule that holds the declared checks to `.github/workflows/checks.yml`, the jobs of CI that run `nuc gate --ci`, and the canary tests of Q-7
- **Supersedes:** [SEC-gate-executes-declared-checks](SEC-gate-executes-declared-checks.md)
- **Extends:** [NUC-checks-are-bash §5](NUC-checks-are-bash.md)

## Context

This ADR carries the decision of SEC-gate-executes-declared-checks over word for word, with one
change in clause 9. `git ls-files` lists a tracked file the work tree has deleted and the index
still holds. `nuc gate` handed such a path to the program of a check with `files`, and ShellCheck
then failed on a file that is not there. The script this repository dropped for that table had
skipped each path that is no file. A review of the take-up of `nuc` 0.14.0 found it on
2026-12-26. From then on, clause 9 appends only a path the work tree has as a file.

The rest of this section is the context of SEC-gate-executes-declared-checks, as it stood.

That record carried the decision of SEC-gate-judges-in-ci over word for word, with three changes. It
adds clause 9, the files of a declared check. Clause 4 names that clause as the one expansion there
is, and clause 8 holds a check with files to the step `nuc gate --ci` alone. Clause 7 says what this
repository's gates run since its take-up of v0.15.0, which ended the bash runner in its CI.

A declared check is a program and its arguments, each written out. A lint over the project's own
scripts then lists every file, and the list falls behind a new script. This repository and a
derived project each wrote a script of their own that lists the files by `git ls-files` and runs
the lint on them. The maintainer decided on 2026-12-26 that a declared check names a pathspec, which
`nuc gate` expands by git into arguments, with no shell. git reads a pathspec as data: it matches
the paths of its index and the working tree, and runs nothing.

The template is to drop its bash scripts, its runner `scripts/check-all.sh` among them. Its CI job
then has to run `nuc gate --ci`, whose meaning
[API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) decides. The first record of the
declared checks kept `nuc gate` out of CI: the bash runner did that work, and nobody needed the
call. This ADR keeps every other clause of it, and changes who may call `nuc gate` and how a
declared check reaches CI. The maintainer decided on 2026-12-21 that a step `nuc gate --ci` counts
for every declared check, since it runs them all. The design revision of 2026-12-22 found that
clause 8 said every other `run` that names `nuc gate` counts for no declared check, while the code
lets a declared check whose own words name `nuc gate` be run by a step of the same words, and reads
no `on:`. The human decided that day that the record says what the code does.

The job that ran the bash runner executed the same content: every script the pull request brings,
its own changes to them included. `nuc gate --ci` executes less of it. What holds such a job is what
it can reach: a job without a secret and without write access gives a hostile change nothing to
take.

Q-7 forbids `nuc` to execute repository content, and *Threats* names it among what the system must
never do. The constraints name the git CLI as the runtime dependency of `nuc`. Besides git, they let
`nuc gate` alone spawn bash and the programs of the declared checks. Every other command spawns git
alone, with command-running configuration neutralized
([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md),
[SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md)).
[ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) leaves each rule that runs a
process to the bash for that reason.

[API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) has `nuc gate` run what
the hooks ran through `scripts/check-all.sh`. Part of it `nuc` runs in-process. The rest is a
process: a script of the repository by bash, and a check the project declares. Each is repository
content. The maintainer decided on 2026-12-13 that a project declares its own checks in `nuc.toml`,
each as a command with its arguments and no shell. So `nuc gate` executes repository content by
design.

Before `nuc gate`, the shim executed the same content: it ran `scripts/check-all.sh`, which runs
every script the branch carries. The contributor who commits or pushes on a branch already runs
whatever that branch's scripts say. `nuc gate` moved that execution from the shim into `nuc`. It
adds no actor and no boundary: the trust is the contributor's in the branch they work on. In this
repository, CI runs `nuc gate --ci` of a released `nuc`, as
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

The rule of the three lists ([NUC-checks-are-bash §5](NUC-checks-are-bash.md)) holds the scripts
of `scripts/check-all.sh`, the workflows, and the required checks together. A command a job of
`checks.yml` runs that is no script counts in none of them. A declared check is such a command,
and without a rule of its own it could run in the local gate and nowhere in CI.

The specification wins over an ADR
([NUC-decisions-are-proposed-then-accepted §7](NUC-decisions-are-proposed-then-accepted.md)). So Q-7
and the constraint on the runtime dependency make an exception for `nuc gate`. The *Threats* say
that `nuc gate` never runs in CI as the gate of a change. A human has to change that sentence before
this ADR is accepted.

## Decision

We will have `nuc gate` alone execute repository content, spawned directly as argument vectors, for
a user, a shim, or a CI job.

1. **One command.** `nuc gate` is the only command of `nuc` that spawns a process other than git.
   Every other command spawns git alone and executes no repository content.
   [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) records this exception for
   `src/`.
2. **What it executes.** `nuc gate` executes two things:
   - each `run` line of `scripts/check-all.sh` it does not run in-process, as `bash`, the script,
     and the line's arguments. On a tree whose template release ships no runner, there is none;
   - each check `nuc.toml` declares.
3. **The declared checks.** `nuc.toml` declares each check with a label and an argument vector. The
   vector is a program and its arguments, each a string. `nuc` must refuse a declared check with an
   empty vector, as it refuses any other malformed key.
   - `nuc` must refuse a program that names a path, such as one with a slash or a backslash. A
     script of the repository runs only as an argument to a program on the `PATH`.
   - `nuc gate` must resolve each program itself, `bash` included, over the absolute entries of
     the `PATH`, in their order. It must skip an empty entry and a relative one.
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
   command of `nuc` calls it. It trusts the checkout as the runner `scripts/check-all.sh` did.
   - A job of CI may run `nuc gate --ci` as the gate of a change.
   - Such a job must run a released `nuc`, verified against the checksums of its release. It must
     not run a `nuc` built from the change.
   - Such a job must hold no secret and no token with write access, since it executes what the
     change brings. On GitHub, it must not run on `pull_request_target`.
   - The README of `nuc` must state these conditions where it describes `--ci`.
   - The gates of this repository run what
     [SEC-gates-run-a-released-nuc](SEC-gates-run-a-released-nuc.md) decides: `nuc gate` of a
     released `nuc`, in the hooks and in CI.
   - The parity harness and the tests run the `nuc gate` being built on fixtures, as
     [SEC-gates-run-a-released-nuc §5](SEC-gates-run-a-released-nuc.md) lets them run the build.
8. **The fourth list.** Each declared check must run in a job of `checks.yml`. A rule of `nuc` fails
   where one does not. Two kinds of step run it. One has the check itself as its `run`, with the
   same program and arguments. The other runs `nuc gate --ci`, which runs every declared check.
   - A step runs `nuc gate --ci` where its `run` is one line of the words `nuc gate --ci` and three
     words more. `--verbose` may stand before `--ci` or at the end.
   - Each of the three words is a variable in double quotes, such as `"$BASE"`. Its name holds
     capital letters, digits, and `_` alone.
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
   - A declared check with `files` runs only in a step `nuc gate --ci`. No other `run` matches it,
     since the files it runs on are known only when the gate runs.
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

**Out of scope:**

- the keys and the syntax that declare a check in `nuc.toml`, which
  [API-command-line-and-check-keys](API-command-line-and-check-keys.md) decides;
- the range `--ci` hands `nuc gate`, which
  [API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) decides;
- the workflows of derived projects, which the template and their own ADRs decide;
- a sandbox for a declared check, such as a namespace without network.

## Latitude

None.

## Alternatives considered

- **Every path git lists, a deleted one included** — what SEC-gate-executes-declared-checks decided.
  It matches `git ls-files` byte for byte. But a program reads each argument as a file, and a
  deleted one fails the check on a file that is not there, until the deletion is staged.
- **`git ls-files --deleted` taken away** — a second call to git that lists the deleted paths. It
  stays by git alone, but a path deleted and replaced by a directory still passes, and the work
  tree is what the program reads.
- **No pathspec; a script lists the files** — what was decided until 2026-12-26. Each project that
  lints its own scripts writes and tests a script for it, which a key replaces.
- **A glob that `nuc` expands itself** — no git for it, but a pattern syntax of `nuc`'s own, which
  reads ignored files unless it reads `.gitignore` as git does.
- **The pathspec handed to the program**, as `shellcheck '*.sh'` — no expansion in `nuc`, but the
  program then needs a glob of its own, and most take a list of files.
- **A check with files matched by a step of its `run`** — the step would run the program without
  the files, so it would match a check it does not run.
- **Every other `run` that names `nuc gate` counts for no declared check** — what was decided
  until 2026-12-22. A declared check `nuc gate --changed` would then have no step
  that runs it but `nuc gate --ci`. The rule matches words and reads no shell, so a step of the
  same words runs what the check runs.
- **Count a step only under a trigger of pull requests** — the rule would read `on:` and its
  forms: a scalar, a list, and a mapping. The rule reads the workflow by its lines and columns,
  not as YAML, and no review asked for it.
- **Execute nothing; leave every script to the shim.** Q-7 stays as it is. The hooks keep needing
  bash for each script `nuc` does not port, and the project's own checks keep needing it as well.
- **A command line in `nuc.toml`, run by a shell.** One string per check, as a CI step writes it.
  A shell interprets the declared text, and `sh` on Windows is the one git bundles. A reviewer
  reads a check, and the shell may run more.
- **Declared checks run by `nuc check` as rules.** A rule decides on the tree by reading it; a
  process decides by what it does. One command that executes keeps every other command under Q-7
  as it stands.
- **A program named by a path in the repository.** It would run a file of the branch directly,
  which a reader takes for a program installed on the machine. A script still runs, but only as
  the argument of an interpreter the `PATH` names, where a reader sees it.
- **Trust only checks under a path `nuc` pins, such as `scripts/`.** A path pins nothing: a branch
  that changes a declared check changes the script as easily.
- **CI stays on the bash runner** — what an earlier record decided. A second program
  decides beside the port. But the template can then never drop its scripts.
- **`nuc gate --ci` leaves the declared checks out, and each stays a step of its own.** A project
  can spread them over jobs with their toolchains. But each check then stands in two places, and the
  local gate and CI run different lists.
- **Any `run` that names `nuc gate` counts for the declared checks.** A shorter rule, but a step
  `nuc gate --only <label>` runs one check, and `nuc gate --ci || true` never fails.
- **`nuc` refuses to run in a job that holds a secret.** `nuc` would have to guess from the
  environment what a secret is, and a wrong guess fails open.
- **A list compared with `scripts/check-all.sh` in place of `checks.yml`.** `scripts/check-all.sh`
  runs scripts only. A declared check that is no script has no line there to match.

## Sources / Prior art

- [`docs/SPECIFICATION.md`](../SPECIFICATION.md): Q-7, Q-8, Q-10, Q-11, *Threats*, and the
  constraint on the runtime dependency.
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
- Negative: `nuc` executes repository content. Q-7 and the constraint on the runtime dependency
  except `nuc gate` alone for it.
- Negative: a process `nuc gate` spawns may write outside the repository, reach the network, or
  print a token, and `nuc` cannot hold it to Q-8, Q-10, or Q-11. The specification names that limit.
- Positive: where CI runs `nuc gate --ci`, a declared check stands in `nuc.toml` alone.
- Negative: the job that runs `nuc gate --ci` needs the program of every declared check.
- Negative: that job waits for no other job, so it cannot follow a cheaper one.
- Negative: where CI runs each declared check as a step, the check and its step are two places for
  one command, held together by a rule.
- Negative: a change under review can edit `nuc.toml` and turn a rule off for its own run, as it was
  able to edit a bash script. The reviewer reads that file as part of the gate.
- Negative: `nuc` cannot see whether a derived project's job meets the conditions of clause 7.
- Positive: a declared check runs on the files a pathspec names as they come and go, with no
  script of the project's own that lists them.
- Negative: a check with `files` runs in CI only through `nuc gate --ci`.
- Follow-ups:
  - whether a later declared check gets a sandbox.

## Enforcement

- The canary tests of Q-7 run every command of `nuc` but `nuc gate` on fixtures that would run a
  script, and the canary stays uncreated (clause 1).
- A structural test holds that only the module of `nuc gate` in the shell spawns a process other
  than git (clause 1). It cites this ADR.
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
  - `nuc gate` without `--ci`, or with `--only`;
  - a range word that is no variable in double quotes;
  - a line that goes on after the words, such as with `|| true`;
  - a step with its own `shell:` or `working-directory:`;
  - a step or a job with an `if:` or a `continue-on-error:`;
  - a step in a job with a `needs:`;
  - a `uses:` step of the Action.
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
