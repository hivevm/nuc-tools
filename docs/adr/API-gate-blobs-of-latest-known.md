# API-gate-blobs-of-latest-known: `nuc gate` reads the list of `scripts/check-all.sh` as a closed set of forms, its range arrays as empty and its host loop as the scripts it finds under `scripts/host/`, runs each script `nuc` ports in-process and every other one as bash, leaves the self-tests of the ported scripts to CI, and is what the hooks run in its place, and tells a template's script by the blobs of the latest release `nuc` knows at or before the tree's

- **Status:** ⚪ superseded by API-gate-runs-without-runner
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc gate` command and its source in the shell and in the core, the forms of `scripts/check-all.sh` it reads and its discovery of the scripts under `scripts/host/`, the table of the scripts it runs in-process and of the self-tests it leaves to CI, the blobs of the template's scripts and of the libraries they source or run, which it carries per release, and their check in `scripts/check-parity.sh`, its options, its lock, and its job control, and the parity harness's comparison of `nuc gate` with `scripts/check-all.sh`
- **Supersedes:** [API-gate-forms-v0-14-2](API-gate-forms-v0-14-2.md)
- **Narrows:** [NUC-checks-are-bash §1](NUC-checks-are-bash.md), [NUC-checks-are-bash §2](NUC-checks-are-bash.md), [NUC-checks-are-bash §3](NUC-checks-are-bash.md), [NUC-checks-are-bash §6](NUC-checks-are-bash.md), [NUC-checks-are-bash §8](NUC-checks-are-bash.md)

## Context

The hooks ran `scripts/check-all.sh`, which needs bash 4.4. A contributor on macOS had to install a
bash first, and each gate ran the template's self-tests. `nuc gate` runs in its place there.

`nuc gate` first read the `run` lines of `scripts/check-all.sh` as `docs/check-lists` reads them,
with plain words as arguments. A line it could not read so was not decided, and the run exited 2.
The template's runner of v0.12.3 has only such lines.

Template releases v0.13.1 and v0.13.2 write two new forms into the runner:

- Five `run` lines pass an array as their last arguments: `"${range_base[@]}"`,
  `"${range_review[@]}"`, or `"${range_fixups[@]}"`. The runner fills the arrays only with its
  option `--ci <target> <base> <head>`, which CI passes. Without it, each array is empty, and the
  script gets no argument from it.
- A loop at the end of the list runs every script of a host's adapter. `host_scripts` of
  `scripts/lib/host.sh` finds them in each subdirectory of `scripts/host/`: each self-test and
  check, and each sensor whose header does not say it runs on instruction, in the order of the C
  locale. The loop labels each `<host>: <file>`, such as `github: check-github.sh`.

`nuc gate` of release 0.3.1 refuses both forms, so it exits 2 on every runner from v0.13.1 on.
`nuc hook` reads a runner whose list `nuc gate` cannot read as carrying the documentation check.
So the shims of `nuc` 0.3.0 and later refuse every commit and every merge in such a tree. v0.13.0
writes neither form.

The runner now also tells a self-test and a sensor by the name of the file, not by its path under
`scripts/`. A self-test in `scripts/host/github/` is a self-test as one in `scripts/` is. The host
scripts source the libraries as `../../lib/<file>`. The rule-load sensor of v0.13.2 runs the
binding ADRs sensor of the tree by bash and counts its output.
The fixups check of v0.13.0 judges a pull request into `main`, which CI hands it. Without
arguments, as the runner passes it without `--ci`, it passes on every tree.

This ADR keeps every clause of that first decision that still holds and changes the reading of the
list. It drops two of its sentences on CI on purpose, which *Alternatives* names. The maintainer
decided the reading on 2026-12-16: a closed list of forms, the host loop rebuilt as the discovery it
runs, and everything else not decided. `nuc gate` does not take `--ci`, and CI keeps the bash
runner.

The base binds this as before. [NUC-checks-are-bash §1](NUC-checks-are-bash.md) ships every check
as a bash script. [NUC-checks-are-bash §3](NUC-checks-are-bash.md) has a hook run those scripts.
[NUC-checks-are-bash §6](NUC-checks-are-bash.md) has the runner run in the hooks with `--changed`.
[NUC-checks-are-bash §8](NUC-checks-are-bash.md) lets a binary run in place of the scripts only
through an ADR that narrows clause 1. [NUC-checks-are-bash §9](NUC-checks-are-bash.md) still binds
every script, since `nuc gate` runs each script it does not port as the runner does.
[NUC-hooks-run-nuc §1](NUC-hooks-run-nuc.md) is touched through clause 6 of the base: a hook runs
the checks as [NUC-checks-are-bash §6](NUC-checks-are-bash.md) decides. Its pin of the shims stays
as it is.

Whatever `nuc gate` runs as a process is repository content.
[SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md) decides how that squares
with Q-7. This ADR decides what the gate runs and how.

The floor is v0.14.2 ([API-releases-from-v0-14-2](API-releases-from-v0-14-2.md)). A tree of an
earlier release runs each script as bash. Clause 3 keeps the blob of `scripts/lib/host.sh` for each
release whose runner has the host loop, from v0.13.1 on. So `nuc gate` still reads the runner of
such a tree. Clause 11 compares the gate on the template's trees from v0.14.2 on. The corpus keeps
its tree of v0.11.1 for the hook scenarios alone
([TEST-parity-corpus-v0-14-2](TEST-parity-corpus-v0-14-2.md)).

This ADR keeps API-gate-forms-v0-14-2 but for one part of its clause 4. That clause compared a
script with its blob at the very release the tree carries, and ran it as bash where `nuc` carried
no blob for that release. Template release v0.14.3 changes four files, and none of them is a
script. `nuc` 0.9.0 carries no blob for it, so `nuc gate` runs every script of such a tree as bash.
The self-tests of the ported scripts run with them.

`nuc check` places the same tree otherwise. It checks a release newer than any it knows as the
newest one it knows ([API-releases-from-v0-14-2 §7](API-releases-from-v0-14-2.md)). A rule checks a
tree as the latest release it knows at or before the tree's
([API-releases-from-v0-14-2 §6](API-releases-from-v0-14-2.md)). This ADR has the gate place a tree
the same way. The blob still tells whether the script is the one `nuc` ports.

## Decision

We will have `nuc gate` run the list of `scripts/check-all.sh` in the hooks in its place, read as
a closed set of forms.

1. **The list.** `nuc gate` reads its list from the `run` lines of `scripts/check-all.sh`, in
   their order, as the rule `docs/check-lists` reads them.
   - Each line is one check, with its label, its script, and its arguments.
   - An argument is a plain word, or one of the closed forms below.
   - Besides the list, `nuc gate` runs the checks `nuc.toml` declares, as
     SEC-gate-runs-declared-commands decides. It keeps no list of its own.
2. **The range arrays.** `nuc gate` must read each of these three words as no argument:
   `"${range_base[@]}"`, `"${range_review[@]}"`, and `"${range_fixups[@]}"`.
   - Each counts only as a whole word, written exactly so, after the script.
   - The runner passes them empty without `--ci`, and `nuc gate` runs as the runner without it.
   - Every other word that holds a `$`, a quote, a brace, or a backslash is not decided.
   - `nuc gate` must accept the three words only where the runner leaves the arrays empty without
     `--ci`. That holds where two things hold, and the runner is not decided otherwise.
   - First, the runner holds the template's four lines of the arrays, each exactly so, one after
     the other:

     ```bash
     range_base=() range_review=() range_fixups=()
     if [[ -n "${ci[0]:-}" ]]; then
       range_base=("${ci[1]}") range_review=("${ci[1]}" "${ci[2]}") range_fixups=("${ci[@]}")
     fi
     ```

     The runner also holds the template's line `ci=()` before them. Without it, a `ci` of the
     environment would reach the arrays.
   - Second, the four names `range_base`, `range_review`, `range_fixups`, and `ci` are closed.
     A line names one of them where it stands with no letter, digit, `_`, or `-` on either side.
   - A line of code that names one of them must be one of two kinds. Every other such line is not
     decided, whatever it does with the name.
     - It is a line of the template's runner of a release that has the arrays, byte for byte.
       `nuc` carries those lines of the template.
     - It is a `run` line that clause 1 reads. Such a line assigns nothing: its label holds no
       `$`, backtick, or backslash, and its arguments are plain words or the words of this
       clause. So a label or a plain word `ci` is no use of the name.
   - A comment line, whose first character past its blanks is `#`, is not read.
   - The closed names hold only for a runner that carries a word of this clause or the loop of
     clause 3. A runner without either is read as clause 1 reads it, whatever lines name them.
   - The closed names hold against an edit of the runner, not against an evasion. A name built at
     run time, as `eval "${p}fixups=(main)"` builds one, names no closed name on any line. Nor
     does a name split over a continuation line. A template line moved elsewhere
     stays a template line, since the rule checks a line, not its place. The rule compares a line
     with its indentation. So the example is the line `ci=("$2" "$3" "$4")` with the template's
     six blanks before it, in a function the runner calls. The gate sees none of these.
3. **The host loop.** `nuc gate` must recognise the host loop by these four lines alone, each
   exactly so, one after the other:

   ```bash
   while IFS= read -r script; do
     host="${script#scripts/host/}"
     run "${host%%/*}: ${script##*/}" "$script"
   done < <(host_scripts "$ROOT")
   ```

   - At the place of the loop, `nuc gate` puts one check for each host script it finds.
   - `nuc gate` finds the host scripts as `host_scripts` of `scripts/lib/host.sh` does:
     - in the working tree, untracked and ignored files included, not in git's index;
     - a path `scripts/host/<host>/<name>.sh`, where neither `<host>` nor `<name>` starts with a
       `.`, as bash's glob skips such names;
     - a regular file, or a symbolic link to one, as bash's `-f` tests it; a directory is none.
   - A directory `scripts/host/` or `scripts/host/<host>/` that is a symbolic link is followed, as
     bash's glob follows it.
   - A symbolic link, of a file or of such a directory, whose target lies outside the repository
     is not decided (Q-12).
   - Its name must match `test-*.sh` or `check-*.sh`, or `sensor-*.sh` without a line
     `# On instruction:` in its header.
   - The header is read as `host_on_instruction` reads it: from the first line on, while a line
     starts with `#` in its first column. The first other line ends it, a blank line or a line
     with blanks before its `#` included. A last line without a newline is not read.
   - `nuc gate` orders the host scripts by the bytes of their paths, as the C locale sorts them.
   - The label of each is `<host>: <name>.sh`. It runs without arguments.
   - `nuc gate` must accept the loop only where `scripts/lib/host.sh` is the template's file of a
     release whose runner has the loop, by its blob. `nuc` carries that blob for each such
     release, in a list of its own beside the blobs of clause 4.
   - The runner must source that file by the template's line, byte for byte:
     `source "$(dirname "${BASH_SOURCE[0]}")/lib/host.sh"`.
   - The names `host_scripts`, `host_on_instruction`, and `host.sh` are closed as the four names of
     clause 2 are, for a runner that carries the loop. A line of code that names one of them must be
     one of the two kinds of clause 2. It is a line of the template's runner, byte for byte, or a
     `run` line that clause 1 reads. So a runner that defines either function, or sources another
     file for it, is not decided. A line `run "Lint lib/host.sh" scripts/check-host-lib.sh` is read.
   - The names `shopt`, `GLOBIGNORE`, and `GLOBSORT` are closed the same way, for a runner that
     carries the loop. An option of `shopt`, `GLOBIGNORE`, or `GLOBSORT` changes what
     `host_scripts` finds, or its order. `shopt -s dotglob` finds a script in a hidden host
     directory such as `scripts/host/.x/`. With `shopt -s nocasematch`, the name test of
     `host_scripts` takes `CHECK-z.sh`. `GLOBSORT` of bash 5.3 orders the glob otherwise. So a
     runner that names one of them is not decided. The template's runners of v0.13.1 and v0.13.2
     name none of them.
   - The environment of `nuc gate` must set neither `BASHOPTS` nor `GLOBSORT`, for a runner that
     carries the loop. Bash enables each option `BASHOPTS` names in its environment when it
     starts, and `GLOBSORT` of bash 5.3 may come from it too. Through either, a caller sets the
     glob of the runner, and no line of the runner names it. So `nuc gate` exits 2 where either is
     set, and names it. A runner without the loop is read whatever the environment sets.
   - Any other line of the loop, and a loop whose library differs, is not decided.
4. **In-process.** A table beside the source of `nuc gate` maps a script to `nuc check` rules or
   to a `nuc sense` sensor. A script is a path the list names, under `scripts/` or under
   `scripts/host/<host>/`.
   - For a check, the table names the rules the bash script of each template release has. A rule
     the script of the carried release lacks is not named for that release.
   - `nuc gate` runs a check in-process only where `nuc.toml` turns on every rule the table names
     for the carried release. Otherwise it runs the script as bash.
   - A sensor has no rule ID. `nuc gate` runs a sensor in-process where `nuc sense` ports it with
     the arguments of the `run` line. `nuc.toml` turns nothing on for it.
   - The fixups check `scripts/check-fixups.sh` of v0.13.0 and later maps to its pass, since its
     bash judges nothing without a pull request. `nuc gate` passes its line only where the line
     carries no argument and the script is the template's by clause 4's blobs. A line with any
     plain argument runs as bash. `nuc.toml` turns nothing on for it. `nuc gate` compares it only
     where the README names a release, at the compared release. It runs it as bash on a tree placed
     otherwise.
   - Where `nuc check` or `nuc sense` cannot place the release of the tree, as before v0.14.2,
     `nuc gate` runs that script as bash instead. Its self-test runs with it.
   - A README without a release line places the tree only for a script whose rules include
     `docs/template-release`. That rule reports the missing line. Every other script with rules
     then runs as bash.
   - `nuc gate` runs a script in-process only where the tree's file is the template's own. Its
     blob must equal the template's blob of that script at the compared release.
   - The compared release is the latest release `nuc` carries blobs for, at or before the release
     the tree carries. For a release newer than any `nuc` knows, it is the newest one `nuc` knows.
   - The same holds for each library under `scripts/lib/` that the template's script of the
     compared release sources, by any relative path. A library that another library sources counts
     as well.
   - A script that the template's script of the compared release runs by bash counts as a library
     it sources. Its own libraries count as well.
   - `nuc` must carry these blobs for v0.14.2 and for each later release it knows at which a ported
     script or one of its libraries changed. It may carry them for any other release from v0.14.2
     on.
   - `nuc gate` reads those libraries from its own list, never from the tree's script.
   - A tree placed at the newest release compares with that release's blobs.
   - Where a blob differs, a file is missing, or git cannot hash a file, `nuc gate` runs the
     script as bash. It does so as well where `nuc` carries no blob of the script at
     the compared release. Its self-test runs with it.
   - Every other refusal of `nuc check` or `nuc sense` is a check that cannot run, and it fails
     (clause 9). Such are a `nuc.toml` that is unreadable, a minimum above the running `nuc`, and
     an unknown rule. Each fails closed, and no script falls back to bash for it.
   - A script with a rule that `nuc` leaves to the bash never runs in-process, as
     [ARCH-rules-git-gate-runs-bash](ARCH-rules-git-gate-runs-bash.md) decides.
5. **As bash.** `nuc gate` runs every other check of the list as `scripts/check-all.sh` does: the
   script by bash with its arguments, from the root of the repository.
6. **Self-tests and sensors.** `nuc gate` must tell a script's kind by the name of its file, as
   the runner does, wherever the file lies.
   - A self-test is a file `test-*.sh`. The self-test of `<dir>/<name>.sh` is
     `<dir>/test-<name>.sh`, in the same directory.
   - A sensor is a file `sensor-*.sh` whose line passes no `--require`. The report shows its first
     line, as the runner shows a sensor.
   - `nuc gate` skips the self-test of each script it runs in-process. It skips the self-tests of
     the scripts `nuc branch` and `nuc gate` port as well. It reports each as skipped, with CI as
     the place that runs it. How and when CI runs a self-test stays out of this ADR (clause 10).
   - The self-test of the git hooks still runs locally, since it tests the shims that run on every
     commit.
7. **Options.** `nuc gate` takes `--changed` and `--verbose`, each as `scripts/check-all.sh` reads
   it.
   - `--changed` reads the `# Inputs:` line of each self-test it runs as bash, the host scripts'
     included.
   - `--only <label>` runs one check by its label, as
     [API-hook-contract-without-nuc](API-hook-contract-without-nuc.md) decides. A host script's
     label counts as any other.
   - `nuc gate` must not take `--ci`. It runs as the runner does without it.
8. **Job control and lock.** `nuc gate` runs as many checks at once as `NUC_GATE_JOBS` names, by
   default as many as the machine has processors. It holds a lock while it runs, and a second run
   waits for it.
   - The lock lies in the git directory by default.
   - `NUC_GATE_LOCK` may name another place. That place is the user's own choice.
   - A run started beneath the holder inherits `NUC_GATE_LOCK_HOLDER` and takes no lock.
   - `nuc gate` reads none of the variables `CHECK_ALL_` of the runner.
   - The lock is released when its run ends. `nuc gate` must not delete the file it locks.
     Deleting it lets a second run lock a new file while the first holds the old one. Windows
     refuses the delete.
   - `nuc gate` must install no signal handler. Ctrl-C in a terminal reaches it and its scripts at
     once, as one foreground process group.
   - The operating system releases the lock when `nuc gate` ends, however it ends.
   - The next run takes over the `pid` file a run left behind, and says so.
   - A TERM sent to `nuc gate` alone, such as by `kill <pid>` or `timeout --foreground`, ends it
     alone. A forced end on Windows does the same.
   - On Unix, a script left running dies of SIGPIPE at its next write. A silent script runs on.
9. **Output and exit codes.** Each finding of a check `nuc gate` runs in-process stands on the
   standard output, in the line form of
   [API-command-line-with-branch](API-command-line-with-branch.md).
   - Everything else stands on the standard error: each check's line in the order of the list, the
     slowest check, and the summary. With `--verbose`, the whole output of each check stands there
     as well.
   - The runner prints these lines on the standard output. `nuc gate` moves them on purpose, since
     its standard output carries findings alone.
   - `nuc gate` exits 0 when every check passes, 1 when one of them fails, and 2 when it cannot
     decide.
   - A check that cannot run is a check that fails.
   - It cannot decide in these cases:
     - an unknown argument, `--ci` among them;
     - an option without its value, or one given twice, such as `--only`;
     - a job count that is no number from 1 up;
     - no readable `scripts/check-all.sh`;
     - a `run` line it cannot read, a word outside the closed forms included;
     - range arrays whose lines are not the template's, or that another line assigns;
     - a host loop it does not recognise, or one whose library is not the template's;
     - a host loop while the environment sets `BASHOPTS` or `GLOBSORT`;
     - a host script, or a directory of them, whose symbolic link leads outside the repository;
     - an `--only` label that no check or two checks carry;
     - an `--only` label while `nuc.toml` cannot be read;
     - a declared label equal to the label of a check of the runner's list.
   - A `nuc.toml` that cannot be read fails a full run with exit 1. One check fails there in place
     of the checks it declares. Under `--only` the same file is exit 2, since it hides the labels
     it declares.
10. **The hooks.** What the shims run, `nuc gate` among it, is decided by
    API-hook-contract-without-nuc. `nuc gate` is no gate of CI, and what CI runs stays out of this
    ADR.
11. **Parity.** The parity harness must compare `nuc gate` with `scripts/check-all.sh` of each
    template release of the corpus from v0.14.2 on, on fixture repositories.
    - The exit code and the result of each check must agree.
    - A self-test `nuc gate` leaves to CI agrees where the runner's run of it passes, or where the
      runner skips it in changed mode.
    - The wording, the order of the lines, and the timings may differ.
    - The runners of v0.13.1 and later are compared with their host loop and their range arrays.
12. **The narrowings.** This ADR narrows the base as follows:
    - clause 1: a script `nuc` ports runs in the local gate as `nuc`, not as bash;
    - clause 2: the self-test of such a script runs in CI, not before its script in the local
      gate;
    - clause 3: a hook may run `nuc gate`, as API-hook-contract-without-nuc decides, and `nuc gate`
      runs the scripts or their ports;
    - clause 6: the local gate is `nuc gate`, with `--changed` as the runner reads it;
    - clause 8: the binary replaces part of the scripts, not all of them.

    The binary must still pass the fixture tables of clause 8: each ported rule passes them, as
    [TEST-template-tables-v0-14-2](TEST-template-tables-v0-14-2.md) holds. The parity harness adds
    the comparison of the runner of clause 11.

**Out of scope:**

- what `nuc gate` may execute, and how that squares with Q-7
  ([SEC-gate-runs-declared-commands](SEC-gate-runs-declared-commands.md));
- the shim contract and the keys of `nuc.toml`;
- what CI runs, and in how many jobs;
- `--ci`, the range a pull request hands the runner;
- which scripts `nuc` ports, the scripts of a host's adapter among them;
- the gates of derived projects, which their own ADRs and the template decide.

## Latitude

None.

## Alternatives considered

- **The blobs of the carried release alone** — what API-gate-forms-v0-14-2 decided. Every template
  release then needs a release of `nuc`, one that changes no script included. Until it comes, the
  gate runs every script as bash, and only the time of the run shows it.
- **A line per script for v0.14.3 in the blob list** — no change of a decision, and the gate runs
  in-process again on v0.14.3. The next template release needs the same again.
- **Any release's blob, whichever the tree carries** — the lookup needs no release. But a tree that
  names a new release and keeps an old script would run in-process, as the port of the new one.
- **Keep the blobs from v0.11.0** — what API-gate-reads-closed-runner-forms decided. A tree of
  v0.11.0 to v0.14.1 would still find its scripts' blobs. But `nuc check` refuses such a tree, so
  `nuc gate` would run the script as bash all the same, and the blobs would be carried for nothing.
- **The list of plain words alone** — what this repository decided first, on 2026-12-13. It held
  every clause of this one but clauses 2, 3, and 6, the fixups pass and the scripts run by bash of
  clause 4, and the refusal of `--ci` of clause 7. It exits 2 on every runner from v0.13.1 on, so
  the shims refuse every commit and merge in such a tree. This ADR drops two of its sentences on
  purpose:
  - "CI must still run every self-test" of its clause 4. What CI runs is out of this ADR (clause
    10), and the base decides it (NUC-checks-are-bash §6).
  - "CI keeps each script as a step of its own" of its clause 9. For this repository,
    SEC-gates-switch-per-check §1 says how CI runs the checks.
- **An open list of the forms that assign to the arrays** — the first draft of clause 2 named
  `=`, `+=`, `[`, and some commands. It missed `printf -v`, `eval`, and `${ci[0]:=…}`, each of
  which fills an array the gate reads as empty. The closed rule names no form. It fails closed on
  every line that names a closed name as written and is neither a template line nor a `run` line
  clause 1 reads. It does not see a name built at run time, nor a template line moved elsewhere.
- **The range arrays as empty whatever the runner assigns to them** — one comparison less, but a
  project that fills `range_fixups` for its local run would fail a fixup in the runner, and the
  gate would pass the line without arguments. That fails open.
- **Read any `"${<name>[@]}"` as empty** — fewer lines of code, but it fails open. An array a
  project fills in its local run would vanish from the gate's line, and the gate would run the
  script with fewer arguments than the runner does.
- **Read the forms only where `scripts/check-all.sh` is the template's blob** — exact, but every
  project adds its own `run` lines, so no project's runner would be read.
- **Source `scripts/lib/host.sh`, or run the loop by bash, to find the host scripts** — the
  runner's own discovery, but `nuc gate` would execute repository content to read its list (Q-7),
  and the list would need bash where every listed check is ported.
- **A table of the host scripts per release in `nuc`** — no discovery, but a project's own host
  scripts, which the runner runs, would be missing from the gate. The gate would pass where the
  runner fails (Q-1).
- **Trust the loop whatever `scripts/lib/host.sh` holds** — one comparison less, but a project
  that changes `host_scripts` runs other scripts in the runner than in the gate, which fails open.
- **`nuc gate --ci <target> <base> <head>`** — the gate would read a pull request's range as CI
  does. CI keeps the bash runner, so nobody would call it yet.
- **The fixups check as a rule `history/fixups` of `nuc check`** — one more rule ID, but `nuc check`
  takes no pull request, so the rule could never fire. The parity harness needs an edit that makes
  each ported rule fire, and none exists for it.
- **`nuc check` with an option that names a pull request** — the rule could fire, but no caller
  would pass it: the gate takes no `--ci`, and CI keeps the bash runner.
- **The rule-load sensor's run of the binding ADRs sensor left out of the comparison** — one line
  less in the blob list, but a project that changes that sensor changes the rule-load report the
  runner shows, and the gate would show the template's.
- **Keep `scripts/check-all.sh` in the hooks.** No change, and a contributor on macOS keeps
  installing a bash. The template's self-tests keep running in each local gate.
- **A list of `nuc gate`'s own, kept in `nuc.toml`.** The local gate would read a fourth list, and
  the rule of the three lists would have to hold it as well. Reading the `run` lines keeps the three
  lists the only ones, and a project adds a check in one place.
- **A list compiled into `nuc` per template release.** It drops the project's own `run` lines, and a
  project could not add a check without a release of `nuc`.
- **Run every script by bash, and let `nuc gate` only replace the runner.** The runner would need no
  bash, but each check would. It removes the bash from the hook's own line and from nowhere else.
- **An opt-out in `nuc.toml` for a script the project changed.** The project would have to remember
  the line at each change of the script. A line it forgets runs the template's rules alone and
  passes where the runner fails, which fails open (Q-1). The blob decides it with no line to keep.
- **The template's rules alone, with CI to catch the rest.** A project's own rule in a ported script
  would run in CI and never in the local gate. The local gate would pass where the runner fails,
  against G-11's same verdict. The contributor would learn of it only after the push.
- **Compare the script alone, not the libraries it sources.** A project that changes a library, such
  as `scripts/lib/adr.sh`, changes what the template's script checks. `nuc gate` would run the
  template's rules where the runner runs the project's library. The local gate would pass where the
  runner fails, which fails open (Q-1).
- **Read the libraries from the `source` lines of the tree's script.** Where the script is the
  template's, its lines are the template's, so the list knows them already. Parsing bash at run time
  adds code and decides nothing more.
- **Compare with the project's own `scripts/template.blobs`.** The project writes that list itself,
  so it vouches for nothing. Not every tree carries it, and a stale list goes unnoticed.
- **Run in-process wherever `nuc` ports a rule, whatever `nuc.toml` turns on.** A project whose
  `nuc.toml` keeps a rule off would get a check the template release has not turned on, against Q-6.
- **Move the self-tests of the ported scripts out of `scripts/check-all.sh`.** The rule of the three
  lists needs each script the workflows run in `scripts/check-all.sh`. Skipping them in `nuc gate`
  keeps the list whole and still spares the local gate.
- **Catch TERM, INT, and HUP through FFI (`signal` and `kill`), and stop each script as the runner's
  trap does.** It closes the gap of a TERM to `nuc gate` alone. But it puts `unsafe` and a foreign
  block into `src/`. A crate such as `libc` or `signal-hook` reaches a process, which
  [OPS-crates-pass-deny-and-audit §1](OPS-crates-pass-deny-and-audit.md) refuses. A handler set by
  `signal` also catches a signal ignored at the start, as under `nohup`. The runner's trap leaves
  such a signal ignored, so that run goes on.
- **Compare by the existing parity harness alone.** It compares each rule, not the runner. The
  selection by `--changed`, the skips, and the exit code are the runner's, and only a comparison of
  the runner holds them.

## Sources / Prior art

- A run of `nuc gate` 0.9.0 on two copies of the template on 2026-12-21, with the check rules
  turned on. The copies differ in the README's release line alone. The one that names v0.14.2 ran 7
  checks in-process and skipped 22 self-tests. The one that names v0.14.3 ran no check in-process
  and skipped 3 self-tests.
- `git diff --stat v0.14.2 v0.14.3` of the template: the lock of the Dev Container,
  `.githooks/nuc.blobs`, the README, and `nuc.toml`.
- `scripts/check-all.sh` of template releases v0.13.1 and v0.13.2: the range arrays, the option
  `--ci`, the host loop, and the kind of a script by the name of its file.
- `scripts/lib/host.sh` of v0.13.1, unchanged in v0.13.2: `host_scripts` and
  `host_on_instruction`.
- `scripts/sensor-rule-load.sh` of v0.13.2, which runs the binding ADRs sensor by bash.
- Bash Reference Manual, *Arrays*: a quoted `${name[@]}` of an array without members expands to
  nothing. bash 5.2 under `set -u` passes no argument for it, as the runner's bash 4.4 floor does.
- `scripts/check-all.sh` of template release v0.12.3: its options, its lock, its job control, and
  its summary lines, which `nuc gate` follows.
- POSIX, *Shell Command Language*, `trap`: a signal ignored on entry to a non-interactive shell
  cannot be trapped or reset.
- [TEST-parity-corpus-v0-14-2](TEST-parity-corpus-v0-14-2.md) and
  [TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md): how this repository
  holds a port to its bash.
- [NUC-checks-are-bash](NUC-checks-are-bash.md): the checks, the local gate, and the binary in
  place of the scripts.

## Consequences

- Positive: the shims of `nuc` keep working in a tree of v0.13.1 and later (G-2, G-11).
- Negative / trade-offs: on a tree before v0.14.2 `nuc gate` runs every script as bash, so the gate
  there needs the bash 4.4 the runner needs, on macOS as well.
- Positive: the host scripts run in the gate as in the runner, each in-process once `nuc` ports
  it, and their self-tests leave the local gate with it.
- Positive: the local gate no longer runs the template's self-tests of the scripts `nuc` ports,
  which tested the template and not the project.
- Positive: a rule `nuc` ports reaches the local gate by the release of `nuc` and a line of
  `nuc.toml`, with no change to `scripts/check-all.sh`.
- Positive: a contributor on macOS commits and pushes without bash wherever the list runs only
  ported checks and declared commands (Q-4).
- Positive: a project that changes a ported script or a library it sources keeps the runner's
  verdict, since its script runs as bash. One that changes `scripts/lib/host.sh` or the runner's
  lines of the arrays or of the loop gets no pass the runner would not give, since the run is
  then not decided.
- Negative: `nuc gate` reads a bash file by a fixed set of forms. A template release that writes
  another form, or that changes `scripts/lib/host.sh`, makes the gate exit 2 there until a release
  of `nuc` reads the form or carries the library's blob.
- Negative: a project that changes `scripts/lib/host.sh` cannot run `nuc gate` while its runner
  carries the host loop. Its hooks refuse until it restores the library or drops the loop.
- Negative: CI runs the range a pull request hands the runner, and the local gate never does. A
  fixup a pull request into `main` carries shows only in CI.
- Negative: the hooks and CI run different code for a ported check, so their agreement rests on the
  parity harness (Q-2). A self-test of a ported script runs in CI alone, so a change that breaks it
  is found only after the push.
- Negative: the local gate runs bash for every script `nuc` does not port.
- Negative: the lock is per repository, where the runner's lock is per user and machine. Two clones,
  or two repositories, run their gates at once and may overload the machine.
- Negative: `nuc gate` installs no signal handler. A TERM sent to it alone, as `kill <pid>` or
  `timeout --foreground` sends, ends it alone. A script it left running dies at its next write, of
  SIGPIPE, and a silent one runs on.
- Negative: `nuc gate` prints its check lines and its summary on the standard error, where the
  runner prints them on the standard output. A caller that reads the runner's standard output reads
  the standard error of `nuc gate`.
- Negative: a project that changes a ported script, or a library it sources, needs bash for that
  script in the hooks.
- Negative: a template release that changes a ported script or one of its libraries needs a
  release of `nuc` that carries their blobs. Until then, that script runs as bash on trees of the
  new release.
- Positive: a template release that changes no ported script and no library of one needs no release
  of `nuc`.
- Negative: a blob is what git would store, after the tree's attributes convert the line endings.
  A script with CRLF line endings in a tree that normalizes them has the template's blob, while
  bash fails on it. The template's `.gitattributes` checks every text file out with LF, so only an
  edit after the checkout leaves such a script.
- Negative: a run of `scripts/check-all.sh` and a run of `nuc gate` do not exclude each other.
  Their locks lie in different places, so both may run at once and overload the machine.
- Negative: the gate trusts the runner outside its forms: its `run` function, its changed mode, and
  the libraries `scripts/lib/bash.sh` and `scripts/lib/git.sh` it sources.
  - A function there, such as one named `bash` or `git`, can change the arguments of every check.
  - A `shopt -s dotglob` in `scripts/lib/bash.sh` changes the discovery of the host scripts.
  - The gate sees neither. The closed names hold against an edit of the runner's own lines, not
    of those libraries. Clause 3 closes `shopt`, `GLOBIGNORE`, and `GLOBSORT` in the runner's own
    lines only.
  - The closed names hold against `shopt` and the glob's variables `GLOBIGNORE` and `GLOBSORT`, not
    against every edit that changes what `host_scripts` finds.
  - A function of the runner that shadows a builtin the library calls changes what it finds, or
    its order.
    Examples are `continue() { :; }`, `echo`, `read`, and `local`. Such a function is a plain edit
    through a name no rule closes, and the gate does not see it.
  - `set -f` and `set -o noglob` stay open: they make `host_scripts` find nothing, while the gate
    still runs every host script. There the gate is only stricter than the runner. So does
    `SHELLOPTS=noglob` in the environment, which stays open as well.
  - A caller's environment sets the options of the glob through `BASHOPTS`, and perhaps its order
    through `GLOBSORT` of bash 5.3. Clause 3 refuses the loop where either is set.
- Follow-ups: `--ci` for `nuc gate`, should CI run the gate; the template's take-up of the shims
  that run `nuc gate`.

## Enforcement

- A contract test runs `nuc gate` on fixture repositories with a runner of each form of clauses 1
  to 3. It cites this ADR. It holds:
  - the range arrays read as empty, and the host scripts in their place, order, and labels;
  - a sensor on instruction, a hidden name, and a directory named as a script left out;
  - an untracked and an ignored host script run, and a linked directory followed;
  - a sensor whose `# On instruction:` line follows a blank line runs, as the runner runs it;
  - so does one whose `# On instruction:` line follows a line with blanks before its `#`;
  - a `run` line whose label names `host.sh` read as any other line;
  - a `run` line whose label or plain argument is `ci` read as any other line;
  - a runner of v0.12.x with a line that names `ci` read as before.

  It holds the exit 2 on each of these:
  - another `${…}` word;
  - array lines that differ from the template's, or a runner without its `ci=()`;
  - another line that names a closed name, such as `printf -v range_fixups`;
  - the template's line `ci=("$2" "$3" "$4")` without its six blanks, at the top level of the
    runner, since a line is compared with its indentation;
  - a changed line of the loop, and a `scripts/lib/host.sh` that differs;
  - a runner that defines `host_scripts` or sources another file for it;
  - a runner with the loop that names `shopt`, `GLOBIGNORE`, or `GLOBSORT`, such as
    `shopt -s dotglob`, `shopt -s nocasematch`, `shopt -s nocaseglob`, `GLOBIGNORE=x`, or
    `GLOBSORT=-name`, while a runner of v0.12.x with such a line is read as before;
  - a runner with the loop where the environment of `nuc gate` sets `BASHOPTS` or `GLOBSORT`,
    while a runner of v0.12.x is read as before;
  - a host script, or a directory of them, whose link leads outside the repository.
- Contract tests hold the in-process mapping, the self-tests by the name of the file, and the
  options (clauses 4 to 7). They hold `--ci` refused, the output streams, and the exit codes
  (clause 9). They cite this ADR.
- A contract test holds the fixups check's line without arguments (clause 4). It passes
  in-process where the script is the template's, and runs as bash where it is not.
- Contract tests hold the rest of clause 4. Each runs as bash with its self-test:
  - a ported script that differs from the template's;
  - a ported script whose library differs;
  - every script with rules but the documentation check, where the README has no release line;
  - every script of a tree `nuc check` cannot place.
- Contract tests hold the compared release (clause 4), on a tree whose README names a release newer
  than any `nuc` knows:
  - a ported script with the blobs of the newest known release runs in-process, and its self-test is
    skipped;
  - a ported script that differs from it, or whose library differs, runs as bash with its
    self-test.
- A test of the blob list holds the compared release for a release between two the list names. It is
  the earlier of the two.
- The parity harness compares `nuc gate` with `scripts/check-all.sh` of each template release of the
  corpus from v0.14.2 on, on fixture repositories (clause 11). It compares the exit code and the
  result of each check, and cites this ADR.
- The test of the table holds each rule it names to a rule `nuc` knows, and each sensor to a name
  `nuc sense` knows (clause 4).
- `scripts/check-parity.sh` holds each blob `nuc` carries to the template's tag of its release,
  `scripts/lib/host.sh` included.
  - It holds the libraries of each script to the `source` lines of the file at that tag. It
    resolves a path such as `../../lib/`.
  - It holds the scripts the file runs by bash the same way. Such a script is one a line of the
    file runs with `bash`, by its path or through a variable the file sets to it. The rule-load
    sensor runs `"$BINDING"` so.
  - It fails on a blob the tag does not bear out.
  - It fails on a library or a script the file sources or runs that the list lacks. It fails on
    one the list names that the file neither sources nor runs.

**Not mechanically decidable:** the review holds these judgements:

- whether the table of clause 4 names every rule of a script for each release, against the
  script's own list of rules;
- whether a narrowing of clause 12 goes no further than it says.
