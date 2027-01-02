# nuc-tools

[![Checks](https://github.com/hivevm/nuc-tools/actions/workflows/checks.yml/badge.svg)](https://github.com/hivevm/nuc-tools/actions/workflows/checks.yml)
[![Release](https://img.shields.io/github/v/release/hivevm/nuc-tools)](https://github.com/hivevm/nuc-tools/releases/latest)
[![License](https://img.shields.io/github/license/hivevm/nuc-tools)](LICENSE)

**nuc-tools** builds `nuc`, a Rust CLI that takes over the mechanical logic of the
[NUC](https://github.com/hivevm/nuc) template's bash scripts — checks, sensors, git hooks, the
ADR index merge driver, and the scripts run by hand — and ships it as one pinned binary for every
project derived from the template. The template keeps the rules a derived project follows; `nuc`
decides only what is mechanical. nuc-tools also governs the template: the rules for its releases,
its plans, and the answers to projects' findings live here. The work is driven by a written
**specification** ([`docs/SPECIFICATION.md`](docs/SPECIFICATION.md)) and **Architecture Decision
Records** ([`docs/adr/`](docs/adr/)).

> For agent instructions, see [`AGENTS.md`](AGENTS.md), the single source of truth for all coding
> agents.

## Overview

`nuc` takes over the mechanics of the NUC template — its checks, sensors, git hooks, ADR index
merge driver, and the scripts run by hand — so that a project derived from the template carries
its rules and a thin shim per hook instead of a copy of ~8,000 lines of bash. It is for the
maintainers of those projects and the agents working in them. The main goals: the same findings
as the bash checks of the template release a project carries, gates that fail closed, and one
pinned binary on Linux, macOS, and Windows without bash. The full problem statement and goals
live in [`docs/SPECIFICATION.md`](docs/SPECIFICATION.md), the vocabulary in
[`docs/GLOSSARY.md`](docs/GLOSSARY.md).

### Governing the template

This repository also governs the template
([OPS-nuc-tools-governs-the-template](docs/adr/OPS-nuc-tools-governs-the-template.md)). The
clauses that bind only the template's own repository live here as `OPS-` ADRs. They decide how the
template cuts its releases and how often: the pace is suspended until the maintainer resumes it
([OPS-template-pace-suspended-until-asked](docs/adr/OPS-template-pace-suspended-until-asked.md)).
They also decide how it budgets its rule text, how it answers findings, how it corrects its own
ADRs, and how its bash moves into `nuc`.

The template's backlog entries, plans, and design revisions lie beside this repository's own, under
[`docs/backlog/`](docs/backlog/) and [`docs/plan/`](docs/plan/); its goals stand in the
specification. hivevm/nuc keeps only what a derived project carries. Its changes arrive as pull
requests that a plan of this repository names. A session here opens one only on the maintainer's
instruction, and a maintainer of hivevm/nuc merges it. A derived project still reports its
findings to hivevm/nuc, through its [issue form](https://github.com/hivevm/nuc/issues/new/choose).

## Prerequisites

- [VS Code](https://code.visualstudio.com/) with the
  [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers)
  extension, or any DevContainer-compatible IDE
- Docker / Podman (rootless) available on the host
- Outside the Dev Container: [`nuc`](https://github.com/hivevm/nuc-tools/releases) for the git
  hooks, which without it run no check and only guard `main`
  ([NUC-hooks-and-index-run-nuc](docs/adr/NUC-hooks-and-index-run-nuc.md)), and bash 4.4 or
  later, which macOS does not ship, only for this project's own scripts and their self-tests
  ([NUC-checks-run-by-nuc §6](docs/adr/NUC-checks-run-by-nuc.md))

## Getting Started

1. Open the repository in VS Code and choose **Reopen in Container**. The Dev Container and the
   preconfigured agent extensions build automatically, and the container enables the repository's
   git hooks with the merge settings they rely on ([Git hooks](CONTRIBUTING.md#git-hooks)). Working
   outside the container? Run the commands listed there yourself, once per clone.
2. Authenticate your coding agent inside the container (for Claude Code: `claude login`).
3. Start working with the agent. Drive the work from the specification and the ADRs.

## Build, Test & Run

- **Build:** `cargo build --locked`
- **Test:** `cargo test --locked`
- **Lint:** `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, and
  for Windows `cargo clippy --all-targets --locked --target x86_64-pc-windows-gnu -- -D warnings`,
  on the target that [`rust-toolchain.toml`](rust-toolchain.toml) adds
- **Run:** `cargo run --locked -- <command>`, such as `cargo run --locked -- check`; for
  development only, since the gates never run the build
  ([SEC-gates-never-run-their-build](docs/adr/SEC-gates-never-run-their-build.md))

[`nuc.toml`](nuc.toml) declares the format, the lint, the lint for Windows, the build, and the tests
as five tables `[[check]]`, which `nuc gate` runs;
[`scripts/check-deps.sh`](scripts/check-deps.sh) audits the dependencies.

## Usage

Every release of `nuc` carries one binary per platform, named `nuc-<target>`, a `SHA256SUMS`
file, and a build-provenance attestation per binary
([OPS-release-tag-on-pinned-commit](docs/adr/OPS-release-tag-on-pinned-commit.md)).

### Install

**In a Dev Container**, the Feature `nuc` is to come from
[`hivevm/features`](https://github.com/hivevm/features), which takes each release from here and
publishes it under `ghcr.io/hivevm/features`; how it versions and verifies the Feature, that
repository says. This repository publishes no Feature
([OPS-release-tag-on-pinned-commit](docs/adr/OPS-release-tag-on-pinned-commit.md)).

**In a GitHub workflow**, run `nuc` through the Action. It installs the `nuc` of its release, checks
it against the checksums its release commit carries, and runs `nuc` with `args`, in the repository a
checkout step put on the runner. Reference it by the major tag, `v0`, which names the release commit
of the newest 0.x release, or by the full SHA of the commit a release tag `vX.Y.Z` names, `git
rev-parse vX.Y.Z^{commit}` since the tag is annotated, with the tag in a comment, as Dependabot
keeps such a pin and moves it. A SHA pin installs from release 0.16.1 on: up to 0.16.0, a tag
`vX.Y.Z` names the source commit, which, like `main`, carries no checksums and installs nothing. It
runs on the runners a release has a binary for, not on macOS on x64.

```yaml
- uses: actions/checkout@v7
- uses: hivevm/nuc-tools@v0 # or @<full SHA of the commit vX.Y.Z names> # vX.Y.Z
  with:
    args: check
```

**By hand**, download the binary for the platform and `SHA256SUMS` from the
[release](https://github.com/hivevm/nuc-tools/releases), check its checksum (on macOS
`shasum -a 256 -c` in place of `sha256sum -c`) and that the release workflow built it, then make
it executable and move it, as `nuc`, into a directory on the `PATH`, such as `~/.local/bin`:

```sh
grep ' nuc-x86_64-unknown-linux-musl$' SHA256SUMS | sha256sum -c
gh attestation verify nuc-x86_64-unknown-linux-musl --repo hivevm/nuc-tools \
  --signer-workflow hivevm/nuc-tools/.github/workflows/release.yml
chmod +x nuc-x86_64-unknown-linux-musl && mv nuc-x86_64-unknown-linux-musl ~/.local/bin/nuc
```

The targets are `x86_64-unknown-linux-musl`, `aarch64-unknown-linux-musl`,
`aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` (`nuc-x86_64-pc-windows-msvc.exe`).

### Configure

`nuc.toml`, at the root of the repository, names the minimum version of `nuc` and the rules it
turns on: the rules `nuc check` runs, and the `hook/` rules `nuc hook` decides
([API-toml-minimum-rules-workflows](docs/adr/API-toml-minimum-rules-workflows.md)):

```toml
minimum = "0.2.2"
rules = ["docs/template-release", "docs/prose-width"]
```

A `nuc` older than the minimum refuses to decide, and so does an unknown rule ID, so that a file
`nuc` does not understand never passes. Without a `nuc.toml` every `hook/` rule that ports a bash
hook is on; with one, each `hook/` rule its list leaves out is off, as the example above turns off
all ten: `hook/commit-on-main`, `hook/merge-checks`, `hook/merge-on-main`, `hook/commit-docs`,
`hook/concluded-merge-on-feat`, `hook/merge-on-feat`, `hook/merge-docs`, `hook/push-to-main`,
`hook/push-checks`, and `hook/main-moves`. `hook/push-fixups`, `nuc`'s own, ports no bash hook and
is on only where the list names it: the pre-push hook then refuses a branch bound for `main`
that carries a commit whose subject starts with `fixup! `, `squash! `, or
`amend! `
([API-hook-fixups-v0-14-2](docs/adr/API-hook-fixups-v0-14-2.md)).
`nuc explain <rule ID>` gives each one's reason. A `nuc` built from source carries the version of
its `Cargo.toml`, which the minimum holds like a release's.

From template release v0.15.0, which ships no runner, `nuc.toml` names the workflows that are no
gate, such as a release or a benchmark, where the runner's `# Not a gate:` lines named them
([API-toml-minimum-rules-workflows](docs/adr/API-toml-minimum-rules-workflows.md)):

```toml
minimum = "0.13.0"
rules = ["github/check-lists"]
not_gates = [".github/workflows/release.yml"]
```

`github/check-lists` then holds no job of such a workflow to the gate. From nuc 0.14.0, each script
such a workflow runs by a `run: bash scripts/….sh` step is one that a `run` of a `[[check]]` table
names, or that an entry of the list `nuc` carries ports. Any other fails at `nuc.toml` with
`[github/check-lists:unrun]`, since CI would run what the local gate does not
([API-check-lists-hold-all-gates](docs/adr/API-check-lists-hold-all-gates.md)). An entry that
names
`checks.yml` fails `[github/check-lists:gate]`, and one that names no file of `.github/workflows/`
fails `[github/check-lists:nonworkflow]`. A `nuc` before 0.13.0 refuses the key.

After `minimum`, `rules`, and `not_gates`, `nuc.toml` may declare checks of the project's own for
`nuc gate`, each a `[[check]]` table with a `label` and a `run`, the program and its arguments
([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)):

```toml
minimum = "0.3.0"
rules = ["checks/declared"]

[[check]]
label = "Rust formatting"
run = ["cargo", "fmt", "--all", "--check"]
```

A file with a table names `minimum` 0.3.0 or later, the first `nuc` that reads one. The program is a
name on the `PATH`, never a path, and on Windows ends in `.exe` or in nothing. Each argument holds
ASCII letters, digits, and `._-/=:,+@%` alone: no space, no `$`, and no other character a shell
reads specially
([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md)).
Every command refuses a table it cannot read, `[config/toml:unreadable]`. The rule
`checks/declared` holds each
declared check to a step of `.github/workflows/checks.yml` whose own `run` key is one line of the
same words, so that CI runs it as well. The step must run its words as `nuc gate` does, from the
root without a shell between. So a step that sets its own `shell:` or `working-directory:`, even
`shell: bash`, matches nothing; nor does a step of a job with `defaults:`, with a `runs-on:` that
names Windows, or with a `runs-on:` whose value stands on deeper lines (a mapping with `labels:`, a
block list), which is not read and holds the job's steps as Windows does; nor any step of a workflow
with `defaults:`. From 0.13.0, a `defaults:` of the workflow or the job whose only setting is `run:
shell: bash`, the value plain or quoted, keeps its steps standing, since their words run the same
under it ([SEC-bash-defaults-keep-the-step](docs/adr/SEC-bash-defaults-keep-the-step.md)). A
`runs-on:` an expression decides, such as `${{ matrix.os }}`, is not read. One step stands for every
declared check: `nuc gate --ci "$INTO" "$BASE" "$HEAD_SHA"`, on one line, which runs them all. Its
three words are variables in double quotes, named in capital letters, digits, and `_`, no digit
first, and `--verbose` may stand before `--ci` or at the end. What keeps a step from matching a
check keeps this one from counting too, and so does an `if:` or a `continue-on-error:` on the step
or its job, a `needs:` on its job, which is skipped with a job it needs, or a key of the step, its
job, or the workflow that is no plain lower-case name, such as `"if":`; only `on` may be quoted. The
job needs a POSIX shell: leave Windows out of a `runs-on:` that an expression decides, since the
rule does not see it there. Any other `run` of `nuc gate`, and a step that runs it through the
Action, counts for none
([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md)).
`nuc gate` holds each declared check to it whatever `rules` turns on: one without its step fails
with that finding and does not run.

From 0.16.0, gate jobs may split the declared checks between them. A step
`nuc gate --ci "$INTO" "$BASE" "$HEAD_SHA" --only <label>`, with one option `--only` or more after
the three words, runs the checks its labels name, and counts for those alone; several jobs together
run every check. A label is one word: as it stands, of the characters a declared argument holds; in
double quotes, without `"`, `$`, a backtick, or a backslash; or in single quotes, without `'`.
Both rules read the `run:` as YAML gives its value: plain, in YAML quotes, or a block `|` or `>` of
one line. A label that holds `: `, as `github: adapter check` does, needs the quotes or the block,
such as `run: 'nuc gate --ci "$INTO" "$BASE" "$HEAD_SHA" --only "github: adapter check"'`.
`github/check-lists` holds each entry of the list `nuc` carries to some job of `checks.yml` the
same way, `[github/check-lists:missed]` for one no job runs, and fails a label that names no check,
`[github/check-lists:label]`. Each job then runs `nuc gate --ci` with its own `--only` options, and
the required checks name each job. At template release v0.16.0, a project that splits its gate jobs
narrows NUC-host-is-an-adapter §4 in an ADR of its own.

From 0.16.0, a project on another host may delete `.github/` and write a CI file of its own that
runs `nuc gate --ci`, with every rule of the list on
([API-tree-without-adapter-reports-nothing](docs/adr/API-tree-without-adapter-reports-nothing.md)).
On a tree without a file or a directory `.github`, `checks/declared`, `github/check-lists`,
`github/opens-no-issue`, and `github/template-identity` report nothing, and `nuc gate` runs each
declared check, held to no job of CI. `nuc check` and `nuc gate` say so once on the standard error,
in a line that is no finding and changes no exit code. A tree with `.github/` and without
`checks.yml` fails as before.

From 0.14.0, a table may hold `files`, an array of git pathspecs, `:!` magic and globs included.
`nuc gate` appends the files `git ls-files` lists for them, tracked and untracked but not ignored,
to `run`, each one argument and in git's order; where none matches, the check runs with `run`
alone. From 0.15.0, a path the work tree lacks or holds as a directory is left out, such as a
tracked file deleted and not yet staged. Write the `--` the program needs before its files at the
end of `run`. A file with the key names `minimum` 0.14.0 or later, and a `files` that is no array
of strings, or an empty one, is refused. A check with `files` stands only in a step `nuc gate --ci`
([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md)):

```toml
[[check]]
label = "Own ShellCheck"
run = ["shellcheck", "-x", "--"]
files = ["*.sh", ":!tests/"]
```

From 0.14.0 too, `sensor = true` shows a check as the runner showed a sensor, `sensor: <label>`
with its first line and how many follow; its exit still decides. `alone = true` starts a check
only once every other check has ended, and nothing beside it; two such checks run one after the
other, in the order of the file, after the rest. Each key is `true` or `false`, `false` without
it, and any other value is refused.

From 0.16.0, one table `[lanes]` may stand after the keys, before or after the `[[check]]` tables.
Its keys `routine` and `risky` are each an array of git pathspecs, as for `files`, and each absent
key reads as no paths. A second table, another key, a key set twice, or a value of another type is
refused, naming the table and the key, and so is an empty string among its paths. A file with the
table names `minimum` 0.16.0 or later
([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)). `nuc branch
ready` reads the table, and the status of the template's ADR of the lanes, at the merge base of the
branch with `origin/main` and at `origin/main`, and takes the higher lane of the two tables. So a
branch cannot lower its own lane, nor escape a table `main` took up after it forked. A `nuc.toml`
at either that `nuc` cannot read refuses the lane, naming that commit
([API-ready-judges-base-and-main](docs/adr/API-ready-judges-base-and-main.md)):

```toml
[lanes]
routine = ["docs/", ":!docs/adr/"]
risky = [".github/", "src/core/**"]
```

### Commands

- `nuc check [--repo <path>] [--format text|json|sarif]` runs the rules `nuc.toml` turns on over the
  repository that contains the current directory or `<path>`. Each finding is a line
  `<file>[:<line>]: <rule ID>: <message> [<rule ID>:<reason>]`, ending in its key; with
  `--format json` the findings and notes are one JSON document,
  `{"format": "nuc-findings", "version": 1, "findings": [...], "notes": [...]}`, each finding with
  `rule`, `reason`, `file`, `line` (or `null`), and `message`; with `--format sarif` the findings
  are a SARIF 2.1.0 log, which GitHub's code scanning reads, each with its reason, and the notes
  stay on the standard error. The exit code is 0 without a finding, 1 with one, and 2 where `nuc`
  could not decide, as without a readable `nuc.toml`; then nothing is written on the standard
  output in any format. A refusal of `nuc.toml` ends in its key, `[config/toml:missing]`,
  `[config/toml:unreadable]`, `[config/toml:old]`, or `[config/toml:unknown]`
  ([API-toml-minimum-rules-workflows](docs/adr/API-toml-minimum-rules-workflows.md)).
- `nuc explain <rule ID>` gives the reason of a rule. `nuc explain branch/ready` gives the
  refusals of a hand-off by `nuc branch ready`: its five sections, its lane, and `tokens -`.
  `nuc explain <name>` for a sensor `nuc sense` ports, such as `plain-rules`, says what it reads
  and what it reports, and what its `--require` fails on where it takes the option.
  `nuc explain <ADR> [§n]`, such as `nuc explain NUC-main-only-via-pr §4`, lists the rules that
  decide the ADR or that clause, each with its keys, and the sensors; it exits 2 where none does
  ([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)). Each
  rule a template's `NUC-` ADR names in its Applies to, its Decision, or its Enforcement decides
  that ADR, by the clauses its Enforcement names beside the rule, else as a whole; a whole ADR
  answers `nuc explain <ADR>`, not a clause. An ADR that names only sensors is not held yet. A
  successor that keeps the clause numbers, such as `NUC-hooks-and-index-run-nuc`, answers as the
  ADR it supersedes for the clauses they share, and where a tree holds its file the findings cite it
  ([API-citations-name-homes-in-force](docs/adr/API-citations-name-homes-in-force.md)).
- `nuc gate [--changed] [--verbose] [--findings] [--only <label>]`, or `nuc gate [--verbose]
  [--findings] --ci <target> <base> <head>`, runs the list `nuc` carries for the template release
  the README names, the checks of the last runner in their order under its labels
  ([API-gate-runs-lists-at-floor](docs/adr/API-gate-runs-lists-at-floor.md),
  [API-floor-at-v0-19-0](docs/adr/API-floor-at-v0-19-0.md)). It runs each in-process: the
  documentation, traceability, Dev Container, hooks pin, budget, boundary, GitHub adapter, script
  modes, and comment width checks as their rules of `nuc check`, the sensors as `nuc sense` with
  the entry's arguments, and the fixups check. An entry all of whose rules `nuc.toml` leaves off is
  skipped and says so, and one with some of them off runs the rest and names those it leaves off.
  After the list it runs each check `nuc.toml` declares, its program with its arguments, from the
  root, with git's local variables unset; one that no step of `checks.yml` runs fails with the
  finding of `checks/declared`, on the standard output, instead of running; where `checks.yml`
  cannot be read, each declared check fails. It finds each program on an absolute entry of the
  `PATH` alone, `<name>.exe` on Windows, and spawns it with no shell between
  ([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md));
  a program it cannot start fails. `--changed` selects no check: every entry and every declared
  check runs. With
  `--only <label>` it runs the one check whose label is `<label>`, byte for byte, an entry of the
  list or a declared check, as a full run runs it; it takes the lock and prints the summary as a
  full run does
  ([API-pre-push-names-uncommitted-paths](docs/adr/API-pre-push-names-uncommitted-paths.md)). The
  shims run the documentation check so. With `--ci <target> <base> <head>` it runs the list for a
  pull request into the branch `<target>`, from the commit `<base>` to the commit `<head>`
  ([API-gate-runs-lists-at-floor](docs/adr/API-gate-runs-lists-at-floor.md)): each sensor
  whose entry takes a range gets the base, the base and the head, or all three, as the last runner
  passed them. Where `<target>` is `main`, the fixups check fails on each commit of the range whose
  subject starts with `fixup! `, `squash! `, or `amend! `, by a finding `[history/fixups:fixup]` at
  the commit, and where `<base>` or `<head>` names no commit; without a pull request into `main` it
  passes. `nuc explain history/fixups` gives its reason; it is no rule of `nuc check`, so
  `nuc.toml` cannot list it. An empty `<target>`, as on a push, is no pull request: each check runs
  without a range. Beside `--ci`, `--only <label>` may stand once or more: the run starts the
  checks it names, and first names on the standard error the checks it leaves to other jobs. Every
  declared check is still held to `checks.yml`, and `github/check-lists` runs where `nuc.toml`
  turns it on, so each job finds a check that no job runs. A CI job may run `nuc gate --ci` as the
  gate of a change under these conditions alone
  ([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md)), since
  it executes what the change brings: the job runs a released `nuc`, verified against the checksums
  of its release, never one built from the change; it holds no secret and no token with write
  access; and on GitHub it does not run on `pull_request_target`. The findings stand on the
  standard output as `nuc check` writes them. Each check's line, the slowest check, and the summary
  stand on the standard error, a sensor by its first line; with `--verbose`, all each check
  printed, byte for byte. With `--findings` it shows only the checks that failed, in full, and
  those that skipped something, by their lines, then the slowest check and the summary: a green run
  that skips nothing prints those two lines alone. A sensor whose first line reports findings,
  `<n> finding(s) for the reviewer`, shows all it printed, as `--verbose` does. A check that passed
  and any other sensor that did not fail show nothing; the findings on the standard output, the
  checks run, and the exit code are those of the run without it
  ([API-gate-findings-shows-sensor-findings](docs/adr/API-gate-findings-shows-sensor-findings.md)).
  It exits 0 when every check passes, 1 when one fails, a check whose `nuc.toml` cannot be read
  among them, and 2 where it cannot decide: an unknown argument, `--only` without a label or given
  twice without `--ci`, `--findings` given twice or beside `--verbose`, a label given twice beside
  it, `--ci` without its three values, given twice, or beside `--changed`, a
  tree below the floor (see below), a README that names no release `nuc` carries a list for, a
  `[[check]]` table it cannot read, a declared check with the label of an entry of the list, an
  `--only` label that no check or two checks carry, or one while `nuc.toml` cannot be read, which
  hides the labels it declares, or a job count that is no number from 1 up; each before any check
  runs. A tree whose README names a template release newer than any this `nuc` knows is run by the
  list of the newest it knows. Where `nuc.toml` cannot be read otherwise, one check under the label
  `The checks nuc.toml declares` fails in place of the checks it declares.
  It runs as many checks at once as the machine has processors, or as `NUC_GATE_JOBS=<n>` says, 1
  one after another, and shows them in the order of the list, each as soon as it and every check
  before it have ended; the slowest and the summary follow the last. One run holds a lock,
  `nuc-gate.lock` in the common git directory, and a second waits for it and says so; a lock whose
  run ended is taken over, and a run beneath the holder, which inherits `NUC_GATE_LOCK_HOLDER`,
  takes none. `NUC_GATE_LOCK=<dir>` names another place, the user's own choice, where `nuc gate`
  then writes. It installs no signal handler: Ctrl-C in a terminal stops its programs as well, and
  the next run takes over the lock of a run that was killed. A TERM sent to `nuc gate` alone, as by
  `kill <pid>` or `timeout --foreground`, ends it alone; a program it left running dies of SIGPIPE
  at its next write, and a silent one runs on. It is the one command of `nuc` that executes a
  declared check, and only on the call of a user, a shim, or a CI job under the conditions above.
- `nuc hook <name>` decides a git hook; the shims below call it.
- `nuc sense <name> [--repo <path>] [<argument>...]` prints the report the template's sensor
  `sensor-<name>.sh` of the tree's release prints, byte for byte, with the same exit
  ([API-sensors-revision-due-departs](docs/adr/API-sensors-revision-due-departs.md)):
  `action-refs`, `backlog`, `binding-adrs`, `plain-rules`, `plan-frontier`, `release-notes`,
  `review-binding`, `revision-due`, `tests-kept`, `work-measures`, and `rule-load`, which counts the
  words a session starts from through `nuc`'s port of `binding-adrs` where the tree's script and its
  libraries are the template's
  ([API-sensors-revision-due-departs](docs/adr/API-sensors-revision-due-departs.md)).
  `binding-adrs` takes two options of `nuc`'s own, which no bash parity holds: `--compact`, in place
  of `--sections`, prints each ADR that names a path as its `We will` sentence and the headings of
  its clauses, and each ADR of prose as its title; `--adr <ID>`, repeatable and alone, prints the
  header, the Decision, and the Enforcement of `docs/adr/<ID>.md`
  ([API-binding-adrs-prints-compact](docs/adr/API-binding-adrs-prints-compact.md)).
  `review-binding` leaves out of its list of mixed commits the template's removal of an accepted
  `NUC-` ADR with its line of the budget list, and a take-up: a commit whose message holds a line
  `ADR map:` alone, or one of a tree without `TEMPLATE-SETUP.md` that changes no ADR text but the
  base's `NUC-` ADRs
  ([API-review-binding-passes-take-ups](docs/adr/API-review-binding-passes-take-ups.md)).
  `action-refs` takes five options of `nuc`'s own, each changing nothing unless given:
  `--files <pathspec>`, repeatable, reads only the workflows `git ls-files` lists for the
  pathspecs, so that a form per workflow is two declared checks; `--owners <owner>[,<owner>]`, with
  either `--require`, fails a reference of another owner; with `--require sha`,
  `--first-party <owner>[,<owner>]` holds those owners on a major tag, `--version-comment` asks a
  comment `# v<version>` beside each SHA, and `--dependabot` asks the `github-actions` entry
  ([API-action-refs-forms-and-owners](docs/adr/API-action-refs-forms-and-owners.md)).
  `review-binding` takes `--require` of `nuc`'s own, before the base and the head, and then exits 1
  where the head holds a commit and no hand-off commit binds the review at the head; the report
  keeps its bytes
  ([API-review-binding-fails-unbound](docs/adr/API-review-binding-fails-unbound.md)).
  `repo-settings`,
  run on a maintainer's instruction alone, reports each setting of the host's repository that
  differs from *Repository settings* of `CONTRIBUTING.md`, as the template's
  `.github/scripts/sensor-repo-settings.sh` of v0.18.0 does: it asks `gh`, found on the `PATH` alone
  and run from the root without git's repository variables, the script's calls with their
  expressions for `--jq`, then Dependabot alerts and Dependabot security updates, reported after
  the script's points and each expected on
  ([API-repo-settings-reads-dependabot](docs/adr/API-repo-settings-reads-dependabot.md)),
  and exits 0 whatever differs, 2 where the `PATH` holds no `gh` or `gh` resolves no repository; a
  tree without `.github/` asks nothing and reports nothing
  ([SEC-checks-and-gh-spawned-directly](docs/adr/SEC-checks-and-gh-spawned-directly.md)).
  `citations` is a sensor of `nuc`'s own: one line for each accepted ADR with the files whose
  `Verifies:` markers cite it, `(1 file)` where one file alone does, and the ADRs not mechanically
  decidable or cited by `nuc`; it fails nothing and exits 0.
  `adr-text [--require] [base [head]]`, a sensor of `nuc`'s own, reads each commit of the range,
  merges left out, and reports each that changes an accepted project ADR beyond its Status and
  Date lines or deletes one, and each line a commit adds to a project ADR whose sentence names
  another ADR by a status that still moves, `proposed` or `accepted`; a commit whose message holds
  a line `ADR map:` alone passes, and `--require` exits 1 on a finding
  ([API-adr-text-holds-accepted-text](docs/adr/API-adr-text-holds-accepted-text.md)).
  `nuc sense` exits 2 where it cannot
  decide, and on a tree below the floor, each refusal ending in a key `[sense/<name>:<reason>]`.
- `nuc measure [--harness claude-code] [--transcripts <dir>] [--branch <name>]... [--since <time>]
  [--until <time>] [--breakdown] [--finding] [--split]` prints, as its last line without
  `--split`, `tokens <fresh> + <cache reads> cached`, the part of a hand-off's Measures line the
  harness knows, fresh being the input, cache written, and output tokens. It counts the tokens of
  every request the harness's sessions made on the current branch and on each branch
  `--branch` adds, subagents included, each request once on the branch of its first line. A
  `--branch` that selects no request is named on the standard error. A request counts by the
  branch its own line names, so a branch counts what a session sent on it before its first commit
  too. The current branch always counts, so a run on `main` counts the sessions on `main`: to
  measure other branches alone, as the tickets a `feat/` branch gathered, run it on a branch
  without sessions or on a detached HEAD. `--since` and `--until` take a date `YYYY-MM-DD` or a UTC
  time `YYYY-MM-DDTHH:MM[:SS]Z` and keep the requests from the first and before the second;
  `--since` at the branch's start leaves out an earlier branch of the same name. `--breakdown`
  prints before that line each session's and subagent's tokens in those four parts, the context
  its first request read, each tool's calls and output bytes, the three costliest subagents, and
  the three largest tool outputs. It also prints what
  fills the context:
  - for each tool, and for the three outputs that cost most, the bytes carried: the output's bytes
    times the requests that follow it up to the next compaction. It is an estimate of the cache
    reads, since a harness may drop an output without a trace;
  - for each skill, its invocations, the bytes of its files loaded, and the tokens of the requests
    from an invocation to the next one in the same transcript, or to its end; and the tokens
    before any skill, a subagent's counted in its own transcript. The bytes are those of the text
    the harness loads and of files read with its `Read` tool. A file a shell command prints is not
    among them, so they can be far too low. A skill with `invoked 0` and tokens was invoked
    outside the selection.

  `--finding` prints before it a draft of a template finding in
  the fields of the template's issue form: the README's Template release, the tokens and their four
  parts, and the tools and sizes of the largest outputs, an MCP tool as `mcp`, with no session,
  subagent, branch, or path; the human completes it and decides whether to send it. `--split`
  keeps the output of nuc 0.15.0: the split before the last line, and as the last line their sum,
  `tokens <n>` ([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)).
  It reads Claude Code's transcripts of this working tree, in the directory under
  `CLAUDE_CONFIG_DIR` or `~/.claude` that Claude Code names for the working tree's path, or
  `CLAUDE_CODE_PROJECT_DIR_NAME` under a set `CLAUDE_CONFIG_DIR`, or those in `<dir>`; a session
  started in a subdirectory or in another worktree has a directory of its own, which
  `--transcripts` names. It prints nothing of their text
  but a subagent's type and description and the names of tools and skills, a skill's as `unknown`
  where it is not lower-case letters, digits, `-`, `_`, and `:`, or where the human invoked it from
  a directory that lies under none whose name ends in `skills`. It exits 0, or 2 where a transcript
  does not read as it expects, no request was selected, or, for `--finding`, the README cannot be
  read, with nothing on the standard output
  ([API-reads-outside-measure-alone](docs/adr/API-reads-outside-measure-alone.md)).
- `nuc branch drop [--repo <path>]`, `nuc branch ready [--transcripts <dir>] [--repo <path>]`,
  and `nuc branch claim <ticket> [<remote>] [--repo <path>]` port the template's git workflow
  scripts of the tree's release and change the repository as they do
  ([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)).
  `ready` ports `scripts/ready-for-main.sh`: it fetches `origin`, refuses a branch that carries a
  fixup or a merge commit `origin/main` lacks, and one whose head is no hand-off commit with a
  Measures line in form, rebases the branch onto `origin/main` on git's merge backend, and names
  the push and the step that marks the pull request ready. `drop` ports
  `scripts/drop-merged-branch.sh`: it fetches `origin`, refuses unless `origin/main` has the
  branch's head, switches to `main`, fast-forwards it to `origin/main`, deletes the branch, and
  names the deletion of the remote's. `claim` ports the work-tickets skill's `claim.sh`: it claims
  the ticket by its branch `ticket/<spec>/<NN>-<slug>`, created at `main`, or with a remote first
  there, by an empty commit on the remote's `main` pushed under a lease that lets it through only
  while the branch does not exist there. Each takes `--repo <path>` in place of the script's
  `--root`, which it refuses. It writes on the standard output what its script prints there, byte
  for byte, and its refusals on the standard error. It runs no hook of the repository; the claim's
  push, the one push, passes `--no-verify`, `--no-follow-tags`, and `--no-recurse-submodules`, and
  the remote's hooks run on it as on the bash's push. It exits 0 where it is done, and 1 where it
  refuses as its script does or a step stops, as a rebase on a conflict, with no key; the first
  line `nuc` writes on the standard error then opens with the script's label. From 0.16.0,
  `nuc branch claim` exits 3 where another session claimed the ticket first, where its script
  exits 2, with no key, its last line opening with `claim:`. Every exit 2 is `nuc`'s own, its
  first line opening with `nuc:`. Each subcommand refuses a tree below the floor before it reads
  `nuc.toml`, whatever that holds. A refusal ends in a key `[branch/<name>:<reason>]`: `floor`, a
  tree below the floor; `transport` and `git` for each;
  `environment`, `filter`, and `submodule` for `drop` and `ready`; `driver` for `ready`; and
  `identity` and `sign` for `ready` and `claim`; and `sections` and `lane` for `ready`, a hand-off
  that breaks its five sections or names no lane, or one below the lane its paths call for, each
  where the merge base or `origin/main` holds its template ADR accepted; and `tokens` for `ready`,
  a Measures line that ends in `tokens -` where the harness's transcripts, as `nuc measure` reads
  them from its directory or the one `--transcripts <dir>` names, hold a request of the branch
  ([API-branch-handoff-fills-measures](docs/adr/API-branch-handoff-fills-measures.md)). A usage
  error, a refusal before the run, as outside a git working tree or of `nuc.toml` with its key
  `[config/toml:<reason>]`, and a standard output that cannot be written carry no `branch/` key.
  Outside a git working tree, `claim` exits 1 as its script does, its first line opening with
  `claim:`
  ([API-command-line-explains-clauses](docs/adr/API-command-line-explains-clauses.md)). A repository
  keeps the bash scripts where `nuc branch` refuses
  ([SEC-git-transport-on-users-route](docs/adr/SEC-git-transport-on-users-route.md),
  [SEC-branch-driver-and-identity](docs/adr/SEC-branch-driver-and-identity.md)):
  - a remote whose URL is of a scheme other than `https`, `ssh`, and `file` (`transport`);
  - a remote reached through a remote helper or a `remote.<name>.vcs`, a remote whose URL a file
    under `.git/remotes/` or `.git/branches/` gives, and a URL a rewrite of any scope turns into
    another (`transport`);
  - a clone whose own configuration names a credential helper, an SSH command or `ssh.variant`,
    an upload or receive pack, a protocol it allows, a proxy, or a key under `http.`, as a clone
    that `actions/checkout` made does with `http.<url>.extraheader` (`transport`);
  - for the claim's push: a `pushurl`, a second `url`, or a `pushInsteadOf`, which would send the
    push elsewhere than the fetch (`transport`);
  - a committer git does not know (`identity`), and a signing program the clone's own
    configuration names, for `claim` only where `push.gpgSign` asks for a signed push (`sign`);
  - a merge driver other than the template's ADR-index driver on a path the rebase may merge
    (`driver`);
  - a path the command would write under an active filter (`filter`), a filter or a diff driver
    the caller's environment names (`environment`), and a checked-out submodule (`submodule`);
  - a git before 2.43.0, which cannot read the attributes of a step from one commit (`filter` for
    `drop`, `driver` for `ready`), and a partial clone under a git before 2.45.0, which `nuc`
    refuses for every command that reads the repository.
- `nuc branch handoff <draft> [--transcripts <dir>] [--repo <path>]` writes the hand-off commit
  from a draft inside the working tree: the subject, the sections, and one line
  `- Measures: review rounds <n> | repeats <n>`, and optionally a last trailer `Lane:`. It fills
  the Measures line with the seconds of the last `nuc gate` that passed on the head's tree with
  no change in the working tree, which the gate records in its git directory, and with the tokens
  `nuc measure` counts for the branch, or `tokens -` where the transcripts hold none. It adds the
  trailers `Lane:` where the lanes are read, `Reviewed-tree:`, and `Reviewed-base:` at
  `origin/main`'s merge base. Before the commit it judges the message as `nuc branch ready` does
  and refuses with `ready`'s key, writing nothing; its own keys are `[branch/handoff:draft]`,
  `checks` where no run is recorded on the head's tree, and `transcripts` where they cannot be
  read. It writes one empty commit, prints `handoff: <commit>`, runs no hook, and pushes nothing
  ([API-branch-handoff-fills-measures](docs/adr/API-branch-handoff-fills-measures.md)).
- `nuc upgrade <tag>` takes up the template release `<tag>`
  ([API-upgrade-leaves-clean-merges](docs/adr/API-upgrade-leaves-clean-merges.md)).
  On a branch of its own, with a clean working tree, fetch the release the README's `Template
  release` line names and the one to take up, each into `refs/template/`:
  `git fetch --no-tags https://github.com/hivevm/nuc.git refs/tags/<tag>:refs/template/<tag>`.
  `nuc upgrade` then writes the base, the `NUC-` ADRs, `AGENTS.md`, and `docs/adr/NUC.blobs`, as
  the release has them, takes up each other file the project left as its release had it, moves
  the release line, and writes nothing else: no index, no ref, no commit. It never writes or
  deletes a path under `docs/plan/` or `docs/backlog/`, the template's own work, and lists each
  such path the release adds, changes, or deletes as `upgrade/file:template`, unless the project
  holds it as the new release does. In a project without `TEMPLATE-SETUP.md` it writes or deletes
  no setup part, the setup skill, the setup scripts, the issue form of a template finding, and the
  `Setup ` checks of `nuc.toml`, and lists each the release adds or changes as
  `upgrade/file:setup`. It merges the `rules` of `nuc.toml` three ways: the release's list without
  the rules the project turned off, then the project's own; `minimum` is the side's that changed
  it, and judged where both did. A check table the release drops goes where the project kept it as
  the old release had it, and is listed as `upgrade/file:kept` where the project changed it; the
  project's own tables follow at the end of a file written from the release's text. Each change it
  cannot decide is a finding line under `upgrade/file`, `upgrade/citation`, `upgrade/notes`,
  `upgrade/pin`, or `upgrade/path`: a file both sides changed, with the `git diff` to merge it by,
  and, but for `README.md` and `nuc.toml`, the `git merge-file` command that merges it three ways,
  the old release's as its base, which needs git 2.43.0 or later
  ([API-upgrade-leaves-clean-merges](docs/adr/API-upgrade-leaves-clean-merges.md)); a file whose
  merge by that command is clean and leaves it as the take-up leaves it is not listed
  ([API-upgrade-leaves-clean-merges](docs/adr/API-upgrade-leaves-clean-merges.md)); a citation
  of a `NUC-` ADR the old release has and the new one lacks, but none in a hook the blob list of
  the release or of the plan pins
  ([API-upgrade-leaves-clean-merges](docs/adr/API-upgrade-leaves-clean-merges.md)),
  and the notes of the releases a take-up skips. A file the release deletes that an own script, a
  `.sh` file the release does not have, sources by `source` or `.` stays, and each line that
  sources it is listed as `upgrade/file:sourced`. The command starts the line or follows `&&`,
  `||`, or `;`, a leading `then`, `do`, `else`, or `{` skipped, a line ending in `\` joined to the
  next, and is read in a heredoc, a string, or after a separator in a comment too; the word names
  the file from the root, behind
  `"$(dirname "${BASH_SOURCE[0]}")/"`, or behind `"$ROOT/"` or `"${ROOT}/"`. A library kept this
  way is an own script too, so the files it sources stay as well. A script listed for another
  reason keeps that reason alone, and its message names the files its lines keep. A file kept this
  way that only check tables the take-up leaves out of `nuc.toml` named is listed as
  `upgrade/file:unlinted`, with their labels. A line of a workflow directly under
  `.github/workflows/` that pins the nuc Action, `hivevm/nuc-tools@<ref> # v<X.Y.Z>`, below the
  `minimum` of the `nuc.toml` the take-up leaves is listed as `upgrade/pin:old`. Each line of a
  file neither release holds, but `nuc.toml`, that names from the root a path the release deletes
  or moves, is listed as `upgrade/path:named`, one judgment per line, with a message of its own in
  an accepted ADR; a file the hooks' blob list pins and a superseded or rejected ADR are not read
  ([API-upgrade-leaves-clean-merges](docs/adr/API-upgrade-leaves-clean-merges.md)). Where it
  writes a hook the release's `.githooks/nuc.blobs` names, and each hook that list names is the
  release's, it writes the list too, by the writer of `nuc blobs`. Where it deletes a file a check
  of `nuc.toml` names, it drops each such argument from the check's `run`. A check whose program,
  past `env`, is the file goes whole, with the comment lines above it. One that an interpreter
  such as `bash` runs on the file, or that it cannot edit so, stays. Each check that goes or stays
  is listed as `upgrade/file:check`. Settle each,
  read the notes of the release as the summary on the standard error names them, run the checks,
  and commit. It exits 0 with no
  finding, 1 with one, and 2 where it refuses, having written nothing; each refusal ends in a key
  `[upgrade/run:<reason>]`: `old` for a project of a release before v0.19.0, and `floor` for one
  with `scripts/check-all.sh`, each naming `nuc` 0.16.15, which takes it up to v0.19.0.
- `nuc remap [--check] <map file> [--repo <path>]` applies a map of ADR identifiers, clauses, and
  criteria to every reference in the tree, as `.agents/skills/normalize/remap.sh` of template
  release v0.17.0 does, with its contract
  ([API-remap-lists-what-it-leaves](docs/adr/API-remap-lists-what-it-leaves.md)). The
  map is a file of lines `OLD NEW`, read from the working directory, where a field that starts
  with `#` ends the line, and a line `<ID>#<section> -`, such as `<ID>#latitude -`, marks a
  section without a number of an ADR another line moves whole; the files are those
  `git ls-files` lists, but the map, a symbolic link, a file with a NUL byte, and a file the
  hooks' blob list pins. A line whose old one is a `NUC-` one
  and whose one new one has no file in the tree moves nothing, in any file, and leaves each
  citation for the hand. Under `docs/adr/`, an ADR identifier or clause moves only by a line whose
  old one is a `NUC-` one and whose every new one has its file in the tree, and only in an
  accepted project ADR and the row of the index that names it. No criterion moves in
  `docs/SPECIFICATION.md` or in the base, `docs/adr/NUC-*.md` and `docs/adr/NUC.blobs`. It prints
  each file it changed, or with `--check` each move as `file:line: OLD -> NEW` and changes nothing;
  a reference it leaves for the hand follows the line `remap: references left to rewrite by hand:`
  on the standard error, one whose new home the tree lacks as
  `file:line: OLD -> NEW, whose file the tree lacks`, and a citation of a marked section as
  `file:line: OLD#<section> has no successor`. A citation of a section of an ADR a line moves
  whole, on a line that names the section as a word or links `<ID>.md#<section>`, moves and
  follows the line `remap: citations of a section to read:` as `file:line: OLD#<section> -> NEW`.
  Without `--check`, the standard error ends in
  `remap: moved <n> citation<s> in <m> file<s>`, `<s>` dropped where a count is 1, or
  `remap: nothing to move`. It exits 0 where every
  reference moved, 2 where references are left, and 1 on a refusal, each a `remap: ` line on the
  standard error, and with `--check` where a reference would move. It reads no `nuc.toml`, takes
  `--repo <path>`, which the script does not, and a panic exits 101; `nuc gate` never runs it.
- `nuc setup --open|--close [--repo <path>]` does the template setup's two acts that the
  template's setup scripts of v0.18.0 did, the core's part and then the GitHub adapter's where the
  tree holds `.github/`
  ([API-close-always-removes-budget-list](docs/adr/API-close-always-removes-budget-list.md)). It
  refuses a tree that still ships `.agents/skills/setup-project/setup.sh` or
  `.github/scripts/setup.sh`, naming each, with `[setup/<mode>:script]`. `--open` changes nothing
  and lists, one line each, what the setup still leaves open: the findings of `docs/` and of each
  area of a `<area>/template-identity` rule that the rules of `nuc check` give on a view of the tree
  without `TEMPLATE-SETUP.md`, those about the setup file aside; each section of the specification
  that still reads `…`; step 7; and the adapter's step 6. Once the setup file is gone it prints that
  the setup is done. `--close` removes, of the core's part, the setup file, the README's note and
  paragraph that point at it, its row in the Project Layout, each `[[check]]` table of `nuc.toml`
  labelled `Setup `, the setup skill with its pointer, and the files under `docs/plan/` and
  `docs/backlog/` that the commit of the setup file added. It prints each file removed and kept
  there. Of the adapter's part, it removes `.github/ISSUE_TEMPLATE/template-finding.md` and prints
  that the adapter's part closed. It refuses the template's title, a setup file no commit holds,
  and a path outside the repository, each before its first write. A write that fails names what
  was written and what is left. It exits 0 once the listing is printed or the setup is closed, and
  2 on a usage error and each refusal.
- `nuc blobs <list>` writes a blob list from the files of the working tree
  ([API-blob-lists-pinned-at-floor](docs/adr/API-blob-lists-pinned-at-floor.md)).
  `docs/adr/NUC.blobs`
  gets one line `<blob> <name>` for each `NUC-` ADR, in the byte order of the names, and then
  `AGENTS.md`; it is the template's to rewrite, since a derived project keeps the list of its
  release. In `.githooks/nuc.blobs` only the blob of each hook line changes. It hashes each file
  as git would store it and refuses one under a filter. It refuses a base without a `NUC-` ADR,
  and a list that is, or lies below, a symbolic link. It writes nothing on the standard output,
  names the list and whether it changed on the standard error, and exits 0, or 2 where it refuses,
  having written nothing, with a key `[blobs/run:<reason>]`: `usage`, `missing`, `unreadable`, or
  `hash`.
- `nuc budget --lower` lowers each line of `docs/budget.txt` whose item now counts fewer words, and
  deletes the line of an item that is gone, a deleted file or a superseded or rejected `NUC-` ADR
  ([API-budget-silent-on-derived-trees](docs/adr/API-budget-silent-on-derived-trees.md)). It counts
  as `budget/size` does and never raises or adds a line: each rise is a finding on the standard
  output, `[budget/size:over]` or `[budget/list:missing]`, and the run exits 1, the cuts written all
  the same. A malformed line, a line of an item two lines name, and a count with a leading zero stay
  as they are. It runs in the template alone: a tree without `TEMPLATE-SETUP.md` is refused. It
  refuses where `nuc check` refuses, and a list that is, or lies below, a symbolic link, with a key
  `[budget/run:<reason>]`: `usage`, `floor`, `release`, `template`, `missing`, `unreadable`, or
  `unwritable`, having written nothing.
- `nuc --version` prints the version.

`nuc` decides the template releases v0.19.0 and v0.20.0, the newest it knows. The gate holds both
to the list of v0.19.0: the checks of the last runner of v0.15.0 without `docs/check-lists`, which
reports nothing on a tree without the runner, so its line never names the rule as left off
([API-gate-runs-lists-at-floor](docs/adr/API-gate-runs-lists-at-floor.md), clause 8). It
checks a tree that names a later release, or `unreleased`, as the newest
([API-floor-at-v0-19-0](docs/adr/API-floor-at-v0-19-0.md)). That is its floor: every command refuses
a tree whose README names an earlier release, and any tree that has `scripts/check-all.sh`, the
runner no release from v0.15.0 on ships, with exit 2 and a key whose reason is `floor`, such as
`[check/run:floor]`, and names `nuc` 0.16.15, which takes the tree up to v0.19.0; the hooks refuse
such a tree too, under `[hook/run:floor]`. A project before v0.14.2 takes up v0.14.2 with `nuc` 0.8
first, v0.15.0 with `nuc` 0.14.0 next, v0.16.0 with `nuc` 0.15.0 then, and v0.19.0 with `nuc`
0.16.15 last. The minor of `nuc` is that of its floor: `nuc` 0.19.x decides template releases from
v0.19.0 on, and a release that keeps the floor is a patch, even where it adds a rule or changes
what one decides; its notes name what a project acts on
([OPS-nuc-minor-names-its-floor](docs/adr/OPS-nuc-minor-names-its-floor.md)).
The rules port every check of the template's `check-docs.sh`, 1 to 16: `docs/adr-index`,
`docs/adr-numbering`, `docs/links`, `docs/section-refs`, `docs/adr-refs`, `docs/adr-link-targets`,
`docs/adr-header`, `docs/adr-supersessions`, `docs/check-lists`, `docs/project-layout`,
`docs/skill-pointers`, `docs/inherited-adrs`, `docs/template-identity`, `docs/prose-width`,
`docs/no-draft-on-main`, and `docs/template-release`; and the checks of `check-docs.sh` beside the
numbered ones, `docs/adr-identifiers`, `docs/base-blobs`, `docs/opens-no-issue`, and
`docs/check-tables`. `docs/adr-refs` passes a reference that names no ADR of the tree where
` of hivevm/nuc-tools` follows it, as `OPS-template-cuts-its-releases §2 of hivevm/nuc-tools`
([API-adr-refs-reads-qualified-homes](docs/adr/API-adr-refs-reads-qualified-homes.md)). They port
every part of the template's `check-traceability.sh` too: `traceability/criteria`,
`traceability/citations`, `traceability/coverage`, which names the criteria no test cites yet in
the summary on standard error, and `traceability/sensor-tests`.
`shell/mode` ports the one rule of `check-shell.sh` that needs only git. From 0.16.1,
`shell/sed-in-place` refuses GNU sed's `sed -i`, which BSD sed reads otherwise, and
`shell/grep-q-pipefail` a pipe into `grep -q` in a script that sets `pipefail`, each in the `.sh`
files git lists and the files under `.githooks/`, off until `nuc.toml` names it; the list runs them
under `Script modes` beside `shell/mode`
([ARCH-rules-ported-gh-for-settings](docs/adr/ARCH-rules-ported-gh-for-settings.md)).
`hooks/pin` and `hooks/toml` port `check-hooks.sh`: the blob list `.githooks/nuc.blobs` pins each
hook unchanged, and `nuc.toml` names a minimum no older than the hooks' release and every `hook/`
rule the list names. From 0.16.0, `hooks/pin` also holds the list to the release it names, by a
table of the shims and the `hook/` rules of each release from v0.11.0 on: a hook pinned by another
release's SHA-1 blob fails as `blob`, while a SHA-256 name is not held to the table; a rule line
missing, extra, or twice fails as `rule`, and a release the table lacks as `unknown`
([API-blob-lists-pinned-at-floor](docs/adr/API-blob-lists-pinned-at-floor.md)). The rules of
the area `devcontainer` port every rule of `check-devcontainer.sh`: `devcontainer/definition`,
`devcontainer/socket`, `devcontainer/lock`, `devcontainer/settings`, `devcontainer/git-settings`,
`devcontainer/mount-path`, and `devcontainer/nuc`, which also holds the version the lock pins for
`nuc` to the `minimum` of `nuc.toml`; a file of the Dev Container that is no JSON is a finding.
`budget/list` and `budget/size` port `check-budget.sh`, `boundary/core` ports
`check-boundary.sh`, and `github/check-lists`, `github/template-identity`, and
`github/opens-no-issue` port the GitHub adapter's `scripts/host/github/check-github.sh`.
`github/check-lists` sees a job by any name GitHub allows, with a capital or an underscore too,
and ends the jobs of a workflow at its next key of the top level. It counts a one-line `run: nuc
gate --ci` step with three variables in double quotes, `--verbose` before `--ci` or at the end, as
a run of the list, as the template's script does.
`docs/links`, `docs/adr-link-targets`, `docs/section-refs`, and `docs/prose-width` read fenced code
as Markdown does, and `traceability/coverage` reads an exemption in the section *Enforcement*
alone.
A tree without `.devcontainer/` has no Dev Container and is held to nothing,
its settings included, and a tree with it is held to its settings only with `.vscode/`.
`checks/declared` is `nuc`'s own and ports no bash check: it holds each check `nuc.toml` declares
to a step of `checks.yml`, the fourth list beside the three of `docs/check-lists`.
From 0.16.12, `docs/adr-clauses` is `nuc`'s own as well, and off until `nuc.toml` names it: outside
`docs/adr/`, it fails a citation such as `NUC-<slug> §2` of a clause the Decision of the tree's
file of that ADR does not hold, which a template release may empty while it keeps the file
([API-clause-citations-name-held-clauses](docs/adr/API-clause-citations-name-held-clauses.md)).
From 0.16.15, two more rules of `nuc`'s own are off until `nuc.toml` names them, and each asks
`minimum = "0.16.15"`. `docs/adr-applies-paths` fails a path that the *Applies to* of a proposed
project ADR names outside backticks, since `nuc sense binding-adrs` reads a path only in a code
span
([API-applies-paths-stand-in-backticks](docs/adr/API-applies-paths-stand-in-backticks.md)).
`docs/cited-commits` fails a commit that a tracked Markdown file under `docs/` cites where `HEAD`
does not reach it, such as one a rebase rewrote, and fails it as `shallow` in a shallow clone
([API-cited-template-commits-pass](docs/adr/API-cited-template-commits-pass.md)). A commit that
a ref under `refs/template/` reaches passes, as one of the template's
([API-cited-template-commits-pass](docs/adr/API-cited-template-commits-pass.md)).
`traceability/named-tests`, off until `nuc.toml` names it too, fails a test that an accepted
project ADR's *Enforcement* names where no file defines it, where the file the text names does
not, or where a Rust test of that name lacks the ADR's marker
([API-named-tests-exist-and-cite](docs/adr/API-named-tests-exist-and-cite.md)).
`comments/width` is `nuc`'s own too: it holds a comment line of code to the 100 columns of
`docs/prose-width`, in the `//` family of `.rs`, `.ts`, and `.js` and their kin, and the `#`
family of `.sh`, `.yml`, `.toml`, and their kin. From 0.16.0 it leaves out a file `.gitattributes`
marks `linguist-vendored`, as it leaves out one marked `linguist-generated`; every other rule still
reads a vendored file. From 0.16.1 three rules of the same width join it: `comments/python` holds
the `#` comments and the docstrings of `.py` files, `comments/proto` the `//` and `/* */` comments
of `.proto` files, and `workflows/width` every line of a workflow under `.github/workflows/`, but
one that cannot break, such as `uses: owner/action@<sha> # vX.Y.Z`. Where `comments/width` is on
too, a comment line of a workflow is its finding alone. Each is off until `nuc.toml` names it, and
the list of v0.19.0 runs them under `Comment line width`, skipped while all four are off
([API-comment-width-rules-per-kind](docs/adr/API-comment-width-rules-per-kind.md)).

### Git hooks

The shims under [`shims/`](shims/), in POSIX sh, are the reference hooks the template copies
unchanged and pins by their blobs
([API-pre-push-names-uncommitted-paths](docs/adr/API-pre-push-names-uncommitted-paths.md),
[NUC-hooks-and-index-run-nuc](docs/adr/NUC-hooks-and-index-run-nuc.md)); this repository's
`.githooks/` are those of the release of `nuc` that `.githooks/nuc.blobs` names, and run `nuc gate`.
Each shim hands its hook to `nuc hook <name>`: `nuc` decides, and where a hook's check is due
the shim has `nuc gate` run it from the root of the work tree, with git's local variables unset:
`nuc gate --changed`, the list `nuc` carries for the release the README names, on the commit that
concludes a conflicted merge and before a push, and `nuc gate --only "Documentation consistency"
--verbose`, the documentation check with all it prints, as the bash hooks showed it, on every other
commit off `main` and on a merge. On a tree with a `nuc.toml`, where `nuc` carries no list for the
release, the hook refuses red; without a `nuc.toml` it passes without a check. A hook refuses a tree
below the floor, and a README it cannot read, with exit 2
([API-pre-push-names-uncommitted-paths](docs/adr/API-pre-push-names-uncommitted-paths.md),
[API-floor-at-v0-19-0](docs/adr/API-floor-at-v0-19-0.md)).

A red check, or one that cannot run, refuses with the key of the hook's rule, such as
`[hook/commit-docs:red]`. A check waits while another run of `nuc gate` in the repository holds its
lock. The shims need a `nuc` that knows `nuc gate` and its `--only`, 0.3.0 or later. A project that
takes them up names at least the release they come from as the `minimum` of `nuc.toml`
([NUC-hooks-and-index-run-nuc §3](docs/adr/NUC-hooks-and-index-run-nuc.md)). An older `nuc` then
refuses with `[config/toml:old]` before any check, and without that minimum it refuses `nuc gate` as
a command it does not know, and the shim refuses red. The shims rely on the same git settings as the
template's hooks, listed under [Git hooks](CONTRIBUTING.md#git-hooks).

Without `nuc` on the `PATH` the shims keep git usable and refuse a commit, a merge commit, and a
push on `main`. They run no check, which CI then runs on the pull request, and each refusal and each
warning names where to install `nuc`. A fast-forward, a cherry-pick, or a reset then moves the local
`main` without a word; the push to the remote's `main` is refused:

| Shim | Without `nuc` | Key |
|---|---|---|
| `pre-commit` | refuses a commit on `main`; passes every other one with a warning | `[shim/pre-commit:absent-main]`, `[shim/pre-commit:absent]` |
| `pre-merge-commit` | refuses a merge commit on `main`; passes every other one with a warning | `[shim/pre-merge-commit:absent-main]`, `[shim/pre-merge-commit:absent]` |
| `pre-push` | refuses a push to the remote's `main`, a deletion included; passes every other one with a warning | `[shim/pre-push:absent-main]`, `[shim/pre-push:absent]` |
| `reference-transaction` | passes every update, without a warning | none |
| `merge-adr-index` | merges the ADR index as text, with a warning | `[shim/merge-adr-index:absent]` |

## Template

- **Template release:** v0.20.0 — the release of [NUC](https://github.com/hivevm/nuc) this
  repository carries; a project moves the line when it takes up a later one
  ([NUC-releases-are-semver-tags §5](docs/adr/NUC-releases-are-semver-tags.md)).

## Contributing

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for the workflow (specification- and ADR-driven, small
reviewable changes), the project layout, the Dev Container, the coding agents, the git hooks, the
integration branches, and the repository settings, and [`CODE_OF_CONDUCT.md`](CODE_OF_CONDUCT.md)
for the community standards we expect of everyone taking part. Security issues: please follow
[`SECURITY.md`](SECURITY.md) instead of opening a public issue.

## License

Released under the MIT License. See [`LICENSE`](LICENSE).
