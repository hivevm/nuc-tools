# API-branch-commands-check-the-handoff: `nuc branch ready`, `drop`, and `claim` port the template's git workflow scripts, change the repository as the bash does, and run no hook of the repository, but `ready` stops on a hand-off without its sections or its lane

- **Status:** ⚪ superseded by API-command-line-and-claim-exits
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc branch` command and its subcommands `ready`, `drop`, and `claim`, their source in the shell and in the core, the git calls through which they fetch, rebase, switch, merge, create, delete, or push a branch, their exit codes against the bash's, and the two refusals of the hand-off in `nuc branch ready`
- **Supersedes:** [API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md)

## Context

This ADR carries the decision of API-branch-commands-keep-remote-hooks over word for word, with
three changes:

- **The refusals of the hand-off.** API-ready-checks-handoff-sections and
  API-ready-checks-the-lane have `nuc branch ready` refuse a hand-off without its five sections, or
  without its lane. They do so on a tree whose record holds the template's ADR with the status 🟢.
  No script refused so: `ready-for-main.sh` read only the `Measures:` line. Where the bash would
  rebase, `ready` now stops with exit 2 and a key of its own. API-branch-commands-keep-remote-hooks
  says in its *Effect* and its *Output and exit* that a run leaves the repository as the bash does,
  with its exit codes. A change of a clause of an ADR in force of this repository is a supersession
  (NUC-decisions-are-proposed-then-accepted §6). The maintainer decided on 2026-12-27 that this
  ADR supersedes it now, in `nuc` 0.16.0, with the two refusals as the exception. The items
  *Effect* and *Output and exit* change.
- **The release.** The item *Release* had a subcommand act as the script of the release the tree
  carries, and refuse a release without the script. From v0.16.0 on no release ships the scripts,
  and API-releases-from-v0-16-0 §2 checks a tree of v0.16.0 as the last runner of v0.15.0 checked
  it. Read word for word, the item would refuse every tree `nuc` decides. It now names the last
  runner of v0.15.0, as that clause does for the rules. The item *Release* changes, and so does
  its Enforcement: the bullet that had each subcommand exit 2 with `[branch/<name>:release]` on a
  tree whose release has no such script goes, since no run reaches that key.
- **The parity harness.** TEST-copied-tables-record-the-bash §6 voids the comparison of `nuc
  branch` with its scripts, in the *Applies to*, the Consequences, and the Enforcement of
  API-branch-commands-keep-remote-hooks. No successor of it keeps a void duty. The contract tests
  assert the standard output and the exit code the scripts had, so this ADR names them alone.

Outside the Decision, the text changes only where these three changes reach. The Alternatives name
NUC-checks-run-by-nuc where they named the old ADR on the checks. The Consequences drop Q-2, and
their Negative names each contract test in place of the parity harness. The Follow-ups and the
Sources follow the same changes. None of these changes a duty.

The context of API-branch-commands-keep-remote-hooks, as it stood:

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

Before these commands, every command of `nuc` only read the working tree and the refs, but for `nuc
upgrade`. Four forces bear on one that writes:

- **Hooks.** A rebase, a switch, and a merge run the repository's hooks. Q-7 forbids `nuc` to run
  repository content, and SEC-git-transport-on-users-route points `core.hooksPath` at the null
  device on every call. The bash runs the hooks. The claim's push skips the pre-push hook already.
- **Filters.** A switch and a rebase write the working tree through the filters the configuration
  makes active. SEC-repository-commands-neutralized-in-submodules neutralizes them on a read. On a
  write that would put other bytes into the working tree than git would, such as a pointer of a
  large-file filter in place of the file.
- **Transport.** A fetch and a push reach the remote through a credential helper or an SSH command
  of the user's configuration. A key which makes a git command of `nuc` run another command joins
  the list of neutralized keys. A neutralized helper leaves a push to a private remote without
  credentials. So SEC-git-transport-on-users-route has a clause of its own for the transport.
- **Network.** Q-11 forbids network access in checks, hooks, and take-ups. These commands are none
  of them, and the bash needs the remote for each.

The claim's push to a remote on the same machine starts `git receive-pack` in the repository it
reaches. It runs without the keys of `nuc`'s call, so that repository's hooks and configuration run,
as they do for the bash's push and as a server's do. The first form of this decision said that a
hook the bash's git runs does not run. It did not tell the hooks of the repository `nuc` runs in
from those of the remote. Each attempt to neutralize the remote's repository from outside left
another hook or command of it running. Writing into it directly gave up the push that the decision
names.

## Decision

We will port the template's three git workflow scripts as subcommands of `nuc branch` that change
the repository as the bash does. They run no hook of the repository `nuc` runs in. `nuc branch
ready` stops on a hand-off without its sections or its lane, where the bash would go on.

- **Names:** `nuc branch ready` ports `scripts/ready-for-main.sh`. `nuc branch drop` ports
  `scripts/drop-merged-branch.sh`. `nuc branch claim <ticket> [<remote>]` ports the work-tickets
  skill's `claim.sh`.
- **Arguments:** each subcommand takes the arguments of its script with the same meaning. It takes
  `--repo <path>` in place of `--root <dir>`, as every `nuc` command does, and refuses `--root`.
- **Effect:** a run leaves the refs, `HEAD`, the index, and the working tree as the bash leaves
  them on the same repository. It leaves the remote's refs as the bash leaves them too. A step that
  stops, such as a rebase on a conflict, stops in the state the bash stops in. The exception is
  `ready` on a hand-off it refuses for its sections or its lane. It stops before the rebase and
  leaves the branch as it was, where the bash would rebase it.
- **Output and exit:** the standard output carries what the bash prints there, byte for byte. The
  exit codes are those of the bash: 0 done, 1 refused or stopped, 2 an argument or a state not
  decided. A refusal of `nuc`'s own ends in a key `[branch/<name>:<reason>]`. The exception is the
  two refusals of the hand-off in `ready`. Each exits 2 with an empty standard output, where the
  bash would go on to the rebase. Its key is `[branch/ready:sections]` or
  `[branch/ready:lane]`, as API-ready-checks-handoff-sections and API-ready-checks-the-lane decide.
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
- **Release:** on every tree `nuc` decides, a subcommand acts as the script of the last runner of
  v0.15.0. The key `[branch/<name>:release]` stays listed, and no run reaches it.

**Out of scope:** which configuration keys a fetch and a push leave in effect for the transport,
which [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md) decides. Also out of
scope: `remap.sh` of the normalize skill, and when the template drops the scripts. Also out of
scope: what the two refusals of the hand-off read, which API-ready-checks-handoff-sections and
API-ready-checks-the-lane decide.

## Latitude

None.

## Alternatives considered

- **Narrow API-branch-commands-keep-remote-hooks for the two refusals** — no restatement of it.
  But NUC-decisions-are-proposed-then-accepted §6 has a project change an ADR in force only by
  superseding it.
- **Leave the supersession to API-command-line-and-claim-exits** — one successor fewer. That ADR
  waits for `nuc` 0.17.0, and the two refusals come with 0.16.0. The old ADR would say one thing
  of `ready` and the code another for a release. The maintainer chose a successor now on
  2026-12-27.
- **Exit 1 and no key for the two refusals** — the code the bash gives its own refusal of a
  missing `Measures:` line. But the refusals are no script's, and a refusal of `nuc`'s own exits 2
  with a key, as clause 8 of API-command-line-remap-and-lanes decides. The maintainer chose exit 2
  and the keys on 2026-12-27.

The alternatives of API-branch-commands-keep-remote-hooks, as it weighed them:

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
  scripts and decided on its bash in NUC-checks-are-bash, now NUC-checks-run-by-nuc. The port lets
  a project drop them once the template switches over, as for the checks and the sensors.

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
  `scripts/test-drop-merged-branch.sh`, as the last runner of v0.15.0 shipped them.
- The template's `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes`, the hand-off
  the two refusals hold.

## Consequences

- Positive: a project runs the integration steps and the claim without bash (Q-4). The contract
  tests hold each to the standard output and the exit code of its script.
- Positive: Q-7 holds for every command, the writing ones included, but for the hooks of the remote
  that the claim pushes to, which Q-7 excepts.
- Positive: a hand-off without its sections or its lane stops at `ready`, before the branch leaves
  the session, on a tree that holds the template's ADRs accepted.
- Negative: a hook of the project's own that runs on a rebase, a switch, or a merge does not run
  under `nuc`. A repository with an active filter keeps the bash for these steps.
- Negative: `nuc` writes to the repository and, for the claim, to a remote. A defect now costs a
  state, not a report. Each contract test runs on a fixture repository with a local bare remote,
  never on the network.
- Negative: `ready` now differs from its script on a tree that holds the template's ADRs accepted.
  A caller that read the bash's exit 0 there reads exit 2 and a key.
- Follow-ups: API-command-line-and-claim-exits supersedes this ADR in `nuc` 0.17.0, with the exit
  of a lost claim.

## Enforcement

`tests/contract.rs` must cite this ADR with
`Verifies: API-branch-commands-check-the-handoff`. It must check the following:

- Each subcommand with `--root` exits 2.
- A hook in the repository's hooks directory writes a canary. `ready`, `drop`, and `claim` leave
  the canary uncreated.
- An active filter covers a path the switch of `drop` would write. `drop` exits 2 with the key
  `[branch/drop:filter]` and leaves `HEAD` and the working tree as they were.
- Each subcommand gives the standard output and the exit code of its script on fixture
  repositories with a local bare remote.
- On a tree that holds `NUC-handoff-has-five-sections` with the status 🟢, `ready` on a hand-off
  without a section exits 2 with an empty standard output and the key `[branch/ready:sections]`.
  It leaves `HEAD` as it was.
- On a tree that holds `NUC-changes-take-three-lanes` with the status 🟢, `ready` on a hand-off
  without a `Lane:` trailer exits 2 with an empty standard output and the key
  `[branch/ready:lane]`. It leaves `HEAD` as it was.
