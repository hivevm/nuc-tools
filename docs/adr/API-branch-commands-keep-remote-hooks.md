# API-branch-commands-keep-remote-hooks: `nuc branch ready`, `drop`, and `claim` port the template's git workflow scripts, change the repository as the bash does, and run no hook of the repository

- **Status:** 🟡 proposed
- **Date:** 2026-12-12
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc branch` command and its subcommands `ready`, `drop`, and `claim`, their source in the shell and in the core, the git calls through which they fetch, rebase, switch, merge, create, delete, or push a branch, their exit codes against the bash's, and their comparison in the parity harness
- **Supersedes:** [API-branch-commands-change-the-repository](API-branch-commands-change-the-repository.md)

## Context

The template ships three scripts that change the repository rather than read it:

- `scripts/ready-for-main.sh` refuses a branch that carries a fixup or a merge commit
  `origin/main` lacks. It fetches `origin` and rebases the branch onto `origin/main`.
- `scripts/drop-merged-branch.sh` fetches `origin`, switches to `main`, takes up `origin/main` by
  a fast-forward, and deletes the merged branch.
- `.agents/skills/work-tickets/claim.sh` creates a ticket's branch at `main`. With a remote named,
  it first pushes an empty commit that creates the branch there and nothing else.

All three are bash. A project on macOS or Windows without bash cannot run them, and the vision of
the specification is checks and workflows that need no bash. They are the steps
[NUC-main-only-via-pr](NUC-main-only-via-pr.md) decides.
[NUC-main-only-via-pr §2](NUC-main-only-via-pr.md) lets a human instruct each of them and lets the
harness ADR grant the claim as a standing instruction.
[NUC-main-only-via-pr §4](NUC-main-only-via-pr.md) and
[NUC-main-only-via-pr §5](NUC-main-only-via-pr.md) decide what `ready` and `drop` do to `main`
and to a `feat/` branch.

Every command of `nuc` so far only reads. Four forces bear on one that writes:

- **Hooks.** A rebase, a switch, and a merge run the repository's hooks. Q-7 forbids `nuc` to run
  repository content, and SEC-git-cleared-without-lazy-fetch points `core.hooksPath` at the null
  device on every call. The bash runs the hooks. The claim's push skips the pre-push hook already.
- **Filters.** A switch and a rebase write the working tree through the filters the configuration
  makes active. SEC-repository-commands-neutralized-in-submodules neutralizes them on a read. On a
  write that would put other bytes into the working tree than git would, such as a pointer of a
  large-file filter in place of the file.
- **Transport.** A fetch and a push reach the remote through a credential helper or an SSH command
  of the user's configuration. SEC-git-cleared-without-lazy-fetch says that a key which makes a git
  command of `nuc` run another command joins its list of neutralized keys. A neutralized helper
  leaves a push to a private remote without credentials.
- **Network.** Q-11 forbids network access in checks, hooks, and take-ups. These commands are none
  of them, and the bash needs the remote for each.

The claim's push to a remote on the same machine starts `git receive-pack` in the repository it
reaches. It runs without the keys of `nuc`'s call, so that repository's hooks and configuration
run, as they do for the bash's push and as a server's do. The record this one supersedes,
[API-branch-commands-change-the-repository](API-branch-commands-change-the-repository.md), says
that a hook the bash's git runs does not run. It does not tell the hooks of the repository `nuc`
runs in from those of the remote. Each attempt to neutralize the remote's repository from outside
left another hook or command of it running. Writing into it directly gave up the push that the
record names.

## Decision

We will port the template's three git workflow scripts as subcommands of `nuc branch` that change
the repository as the bash does. They run no hook of the repository `nuc` runs in.

- **Names:** `nuc branch ready` ports `scripts/ready-for-main.sh`. `nuc branch drop` ports
  `scripts/drop-merged-branch.sh`. `nuc branch claim <ticket> [<remote>]` ports the work-tickets
  skill's `claim.sh`.
- **Arguments:** each subcommand takes the arguments of its script with the same meaning. It takes
  `--repo <path>` in place of `--root <dir>`, as every `nuc` command does, and refuses `--root`.
- **Effect:** a run leaves the refs, `HEAD`, the index, and the working tree as the bash leaves
  them on the same repository. It leaves the remote's refs as the bash leaves them too. A step that
  stops, such as a rebase on a conflict, stops in the state the bash stops in.
- **Output and exit:** the standard output carries what the bash prints there, byte for byte. The
  exit codes are those of the bash: 0 done, 1 refused or stopped, 2 an argument or a state not
  decided. A refusal of `nuc`'s own ends in a key `[branch/<name>:<reason>]`.
- **Hooks:** every git call runs with `core.hooksPath` at the null device, as every call of `nuc`
  does. A hook of the repository `nuc` runs in does not run, though the bash's git runs it. The
  hooks and the configuration of the repository a push reaches are the remote's. That holds also
  where it lies on the same machine: they run as they run for the bash's push.
- **Filters:** where a filter the configuration makes active covers a path the command would
  write, `nuc` refuses before the first write, exit 2, key `[branch/<name>:filter]`.
- **Push:** only `nuc branch claim` with a remote pushes, the one push the bash makes, with
  `--no-verify` and the lease of the bash. It adds `--no-follow-tags` and
  `--no-recurse-submodules`, which the bash does not pass: no tag and no submodule goes with the
  branch, whatever the configuration asks. `ready` and `drop` push nothing and name the push, as
  the bash does.
- **Release:** a subcommand acts as the script of the release the tree carries, as `nuc sense`
  does. A release without the script is not decided, exit 2, key `[branch/<name>:release]`.

**Out of scope:** which configuration keys a fetch and a push leave in effect for the transport,
which [SEC-git-cleared-branch-transport](SEC-git-cleared-branch-transport.md)
decides. Also out of scope: `remap.sh` of the normalize skill, and when the template drops the
scripts.

## Latitude

None.

## Alternatives considered

- **Run the repository's hooks, as the bash does** — the effect would match the bash's in every
  case. But Q-7 would need an exception for every command that writes, and a hook could then run
  whatever a branch committed. The hooks the template ships guard commits and pushes, and these
  commands make neither, apart from the claim. Its commit is written by `git commit-tree`, which
  runs no hook, and its push skips its hook in the bash too.
- **Neutralize the remote's repository too** — no hook would run on either side. A push hands the
  remote's receive-pack none of the keys of the call, so each hook and command its configuration
  names would need a key of its own; and writing into it directly instead of pushing gives up the
  push and its lease that the claim ports.
- **Write through the filters** — keeps a repository with a large-file filter working. It runs a
  command the configuration names, against SEC-repository-commands-neutralized-in-submodules. The
  refusal names the cause, and the bash stays for such a repository until a later ADR decides.
- **Top-level commands `nuc ready`, `nuc drop`, `nuc claim`** — shorter. Three commands at the top
  level crowd the usage line, and a fourth workflow step would add a fifth. One group keeps them
  together.
- **Leave the claim's push to the human** — `nuc` would push nothing at all. The claim's push is
  the one a harness ADR may grant as a standing instruction, and a dispatcher without bash could not
  claim across clones.
- **Keep the scripts as POSIX sh** — no port at all, and no parity harness. The template owns the
  scripts and decides on its bash in NUC-checks-are-bash. The port lets a project drop them once the
  template switches over, as for the checks and the sensors.

## Sources / Prior art

- [git-rebase(1)](https://git-scm.com/docs/git-rebase): the stop on a conflict, and the hooks it
  runs.
- [git-push(1)](https://git-scm.com/docs/git-push): `--force-with-lease=<ref>:` with an empty
  expectation, and `--no-verify`.
- [githooks(5)](https://git-scm.com/docs/githooks): the hooks `rebase`, `switch`, and `merge` run.
- [gitattributes(5), *filter*](https://git-scm.com/docs/gitattributes#_filter): smudge and clean on
  checkout.
- [gitcredentials(7)](https://git-scm.com/docs/gitcredentials): the helpers a push runs.
- The scripts themselves and their self-tests: `scripts/test-ready-for-main.sh`,
  `scripts/test-drop-merged-branch.sh`.

## Consequences

- Positive: a project runs the integration steps and the claim without bash, and the parity
  harness proves each against the bash as it does the checks (Q-2, Q-4).
- Positive: Q-7 holds for every command, the writing ones included.
- Negative: a hook of the project's own that runs on a rebase, a switch, or a merge does not run
  under `nuc`. A repository with an active filter keeps the bash for these steps.
- Negative: `nuc` writes to the repository and, for the claim, to a remote. A defect now costs a
  state, not a report. The parity harness compares the state, so each case runs on a fixture
  repository with a local bare remote, never on the network.
- Follow-ups: a criterion of the specification for these commands, which the human lands. The
  parity harness's comparison of a repository's state.

## Enforcement

`tests/contract.rs` must cite this ADR with
`Verifies: API-branch-commands-keep-remote-hooks`. It must check the following:

- Each subcommand with `--root` exits 2.
- A hook in the repository's hooks directory writes a canary. `ready`, `drop`, and `claim` leave
  the canary uncreated.
- An active filter covers a path the switch of `drop` would write. `drop` exits 2 with the key
  `[branch/drop:filter]` and leaves `HEAD` and the working tree as they were.
- On a tree whose release has no such script, each exits 2 with the key `[branch/<name>:release]`.

The parity harness compares each subcommand with its script on fixture repositories with a local
bare remote. It compares the refs, `HEAD`, the index, the working tree, the remote's refs, the
standard output, and the exit code.
