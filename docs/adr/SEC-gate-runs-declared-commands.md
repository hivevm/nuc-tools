# SEC-gate-runs-declared-commands: `nuc gate` alone executes repository content: the scripts of `scripts/check-all.sh` it does not port and the checks `nuc.toml` declares as argument vectors, each spawned directly and never through `sh -c`, on the user's call only

- **Status:** 🟡 proposed
- **Date:** 2026-12-13
- **Deciders:** Markus Brigl
- **Applies to:** every process `nuc` spawns other than git, the checks `nuc.toml` declares and how `nuc` reads them, the environment, the working directory, and the output of each process `nuc gate` spawns, the rule that holds the declared checks to `.github/workflows/checks.yml`, and the canary tests of Q-7
- **Extends:** [NUC-checks-are-bash §5](NUC-checks-are-bash.md)

## Context

Q-7 forbids `nuc` to execute repository content, and *Threats* names it among what the system
must never do. The constraints name the git CLI as the only runtime dependency. Every command of
`nuc` keeps both today: it spawns git alone, with command-running configuration neutralized
([SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md),
[SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md)).
[ARCH-rules-need-only-git](ARCH-rules-need-only-git.md) leaves each rule that runs a process to
the bash for that reason.

This ADR narrows [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md) and leaves its text as it
stands. Its decision holds: running a script whole as bash ports no rule. Its *Enforcement* says
that `src/` starts no process but git. That sentence reads with the exception clause 1 names.

[API-gate-runs-check-all-list](API-gate-runs-check-all-list.md) has `nuc gate` run what the hooks
ran through `scripts/check-all.sh`. Part of it `nuc` runs in-process. The rest is a process: a
script of the repository by bash, and a check the project declares. Each is repository content.
The maintainer decided on 2026-12-13 that a project declares its own checks in `nuc.toml`, each as
a command with its arguments and no shell. So `nuc gate` executes repository content by design.

Today the shim executes the same content: it runs `scripts/check-all.sh`, which runs every script
the branch carries. The contributor who commits or pushes on a branch already runs whatever that
branch's scripts say. `nuc gate` moves that execution from the shim into `nuc`. It adds no actor
and no boundary: the trust is the contributor's in the branch they work on. CI runs no `nuc gate`.
It runs each script as a step of its own, and
[SEC-gates-switch-per-check §5](SEC-gates-switch-per-check.md) keeps a gate off `nuc` there.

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
and without a rule of its own it would run in the local gate and nowhere in CI.

The specification wins over an ADR
([NUC-decisions-are-proposed-then-accepted §7](NUC-decisions-are-proposed-then-accepted.md)). This
ADR therefore asks for a change of Q-7 and of the constraint on the runtime dependency. It cannot
be accepted before the maintainer lands that change.

## Decision

We will have `nuc gate` alone execute repository content, as argument vectors spawned directly,
on the call of a user or a shim. It executes the scripts of
`scripts/check-all.sh` it does not run in-process and the checks `nuc.toml` declares.

1. **One command.** `nuc gate` is the only command of `nuc` that spawns a process other than git.
   Every other command spawns git alone and executes no repository content.
   - The shell module of `nuc gate` is the one place in `src/` that starts a process other than
     git: bash, and each declared check.
   - [ARCH-rules-need-only-git](ARCH-rules-need-only-git.md)'s decision stands, since a script
     run whole as bash ports no rule.
   - Its *Enforcement*'s "only git" reads with this exception.
2. **What it executes.** `nuc gate` executes two things:
   - each `run` line of `scripts/check-all.sh` it does not run in-process, as `bash`, the script,
     and the line's arguments;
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
   must never hand a declared check to a shell or expand anything in it.
5. **The process.** Each process runs from the root of the repository. It gets the environment
   `nuc gate` got, without the variables `git rev-parse --local-env-vars` names. `nuc gate`
   relays its output and its exit code, and decides nothing on its content.
6. **Its writes.** `nuc gate` itself writes only its lock. By default the lock lies inside the git
   directory of the repository, so `nuc gate` writes nothing outside it (Q-8).
   - `NUC_GATE_LOCK` may name another place. That place is the user's own choice, as a path a
     user hands any command is, and Q-8 does not hold it.
   - What a process `nuc gate` spawns writes is that process's.
7. **On a call only.** `nuc gate` runs only where a user or a shim calls it. No other command of
   `nuc` calls it. It trusts the repository as the shim that starts `scripts/check-all.sh` trusts
   it today.
   - No gate runs `nuc gate` in CI. No job of `checks.yml` runs it as a check of the change.
   - The parity harness and the tests run the `nuc gate` being built on fixtures, as
     [SEC-gates-switch-per-check §5](SEC-gates-switch-per-check.md) lets them run the build. Its
     proposed successor [SEC-gates-switch-per-check](SEC-gates-switch-per-check.md) keeps that
     clause.
8. **The fourth list.** Each declared check must stand as the `run` of a step of a job of
   `checks.yml`, with the same program and arguments. A rule of `nuc` fails where one does not.
   - A `run` matches where it is one line whose words, split at spaces, equal the vector.
   - A `run` with a quote, a backslash, a `$`, or another character a shell reads specially
     matches no declared check. The rule reads no shell syntax.
   - `nuc` must refuse a declared argument with a space, a tab, a line break, or a character a
     POSIX shell reads specially, when it reads `nuc.toml`. The refusal names the check and the
     character. No `run` matches such an argument.

**Out of scope:**

- the keys and the syntax that declare a check in `nuc.toml`, which the proposed
  [API-command-line-declares-checks](API-command-line-declares-checks.md) decides;
- the wording of the specification's change, which is the maintainer's;
- a sandbox for a declared check, such as a namespace without network.

## Latitude

None.

## Alternatives considered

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
- **Run the declared checks in CI by `nuc gate`.** One list for both, but CI would judge a change
  by repository content run through `nuc`, which SEC-gates-switch-per-check §5 keeps off.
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
- `pre-commit` (<https://pre-commit.com>) and `lefthook`: hook runners that declare each check as
  an entry and its arguments in a configuration file. Consulted from memory; to be verified before
  the acceptance.

## Consequences

- Positive: a project declares its checks as data a reviewer reads in full, and no shell sits
  between that data and the process (Q-7, Q-4).
- Positive: every command but `nuc gate` keeps executing nothing, and its canary tests stand as
  they are.
- Negative: `nuc` executes repository content, which the specification forbids today. The
  maintainer gives Q-7 and the constraint an exception for `nuc gate` alone first.
- Negative: a process `nuc gate` spawns may write outside the repository, reach the network, or
  print a token, and `nuc` cannot hold it to Q-8, Q-10, or Q-11. The specification's change names
  that limit.
- Negative: a declared check and its step in `checks.yml` are two places for one command, held
  together by a rule.
- Follow-ups: the acceptance of API-command-line-declares-checks and SEC-gates-switch-per-check;
  whether a later declared check gets a sandbox.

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

**Not mechanically decidable:** whether a workflow runs `nuc gate` as a gate under another name,
such as a command assembled from variables (clause 7). The review holds it.
