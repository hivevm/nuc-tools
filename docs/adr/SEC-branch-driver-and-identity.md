# SEC-branch-driver-and-identity: A merge of `nuc branch` runs `nuc` itself as the ADR-index driver and refuses every other merge driver, and its commits take the identity of the caller's configuration

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** every step of `nuc branch` that merges the content of a path, such as the rebase of `nuc branch ready`, the merge drivers the repository's attributes and configuration name for it, the driver `nuc` passes in their place, the refusal `:driver`, and their tests; every step of `nuc branch` that writes the working tree, for where it reads its attributes; the commit and the push of `nuc branch claim`, for the push's signer and the commit's committer; the commit of `nuc branch handoff`, for its author and committer; the refusal `:identity`
- **Supersedes:** [SEC-branch-merges-through-either-driver](SEC-branch-merges-through-either-driver.md)

## Context

This ADR carries the decision of SEC-branch-merges-through-either-driver over word for word, but
for its bullet on the committer. Issue #275 found that `nuc branch handoff` refuses with
`[branch/handoff:identity]` in a Dev Container where `git commit` works. There the identity comes
from a system file that `GIT_CONFIG_SYSTEM` names. `nuc` runs every git call under a cleared
environment, which drops that variable (SEC-repository-commands-neutralized-in-submodules). So
the configuration `nuc`'s git reads holds no `user.name` and no `user.email`. The same holds for
`nuc branch claim` and the rebase of `nuc branch ready`. The refusal told the user to set what was
already set.

The old bullet said that `nuc` passes no identity of the environment. An identity is no command:
git runs nothing for a name and an address. The variables that move where git reads its
configuration are what `nuc` keeps from its own calls, since a filter or a driver they name would
run. `nuc` already reads the configuration under them once, to compare its drivers
(SEC-repository-commands-neutralized-in-submodules). The maintainer chose on 2026-12-28 that the
steps read the identity the same way, and that `GIT_AUTHOR_*` and `GIT_COMMITTER_*` of the
caller's environment still count for nothing. The rebase takes only the committer, so that each
commit it writes keeps its author.

The rest of this section is the context of SEC-branch-merges-through-either-driver, as it stood.

This ADR carries the decision of SEC-branch-merges-through-own-driver over word for word, with one
addition. The template's `NUC-hooks-and-index-run-nuc`, whose text its maintainer confirmed on
2026-12-27, has `merge.adr-index.driver` name the command of `nuc` that merges the index, with no
shim between, and template release v0.18.0 deletes the shim `.githooks/merge-adr-index`
(clause 8). That command is `nuc hook merge-adr-index %O %A %B %S %X %Y`, as
API-index-driver-is-nuc decides. The old decision passed `nuc`'s own driver only where the
configuration named the shim. A clone that names `nuc` directly would have every rebase of
`nuc branch ready` that merges the index refused as another driver, exit 2 and
`[branch/ready:driver]`. So the first bullet of the decision now names both commands. Where the old
text cited an ADR since superseded as deciding, this one cites its successor in force,
API-shims-cite-one-adr, and decides the same.

The rest of this section is the context of SEC-branch-merges-through-own-driver, as it stood.

[API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md) ports the
readiness script as `nuc branch ready`. From v0.11.0 on it rebases the branch onto `origin/main`. A
rebase merges each path that both sides changed. Where the attributes name a merge driver that the
configuration gives a command, git runs that command.

The template names one: `docs/adr/README.md merge=adr-index` in `.gitattributes`, and its
contributing guide has each clone set `merge.adr-index.driver` to `.githooks/merge-adr-index %O %A
%B %S %X %Y`. Nearly every branch that adds an ADR changes the index, and so does `main` meanwhile.
The main case of the readiness script's self-test merges the index through that driver.

Three forces bear on it:

- **Q-7.** `nuc` runs no command of the repository's content or configuration. The hooks are off,
  and a filter is refused (API-branch-commands-check-the-handoff). No ADR decides merge drivers.
- **Parity.** A rebase that merges the index as text conflicts where the script's rebase merges it
  cleanly. Refusing every driver refuses the main case.
- **The driver is `nuc`'s.** The template's driver is a shim that calls `nuc hook
  merge-adr-index` from v0.12.0 on. In v0.11 it was a bash driver, which that hook ports. The hook
  scenarios of [TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md) compare
  them.

The maintainer chose on 2026-12-12 that `nuc` runs itself in the driver's place.

## Decision

We will run every merge of `nuc branch` with `nuc` itself as the template's ADR-index driver, and
refuse every other merge driver a path it merges would run.

- **The ADR-index driver:** the configuration may set `merge.adr-index.driver` to the command the
  template's guide gives, `.githooks/merge-adr-index %O %A %B %S %X %Y`, or to the command of
  `nuc` itself, `nuc hook merge-adr-index %O %A %B %S %X %Y`. Then the step sets it with `-c` to the
  running `nuc`'s own path, `hook merge-adr-index`, and the same placeholders. The path is quoted
  for the shell git runs it in. Neither the file under `.githooks/` nor the `nuc` on the `PATH`
  runs.
- **One source of attributes:** git reads the attributes of a path from the index and from the
  working tree. A file there may be untracked or ignored. A merge reads them from the trees it
  builds on its way too. `nuc` reads none of these. So every step of `nuc branch` that writes the
  working tree reads them from one commit, through git's `--attr-source`. That commit replaces the
  index and the working tree. It is the tree a merge merges onto, or the last commit a switch and a
  fast-forward move to. The attributes of the git directory, of `core.attributesFile`, and of the
  system stay in effect, and the checks below read them too.
- **An older git:** git 2.43.0 fixed merge-ort under `--attr-source`, which 2.41.0 brought. Before
  2.43.0, the step is not decided before any check that reads the attributes of that commit:
  exit 2, key `[branch/<name>:driver]` for a merge, `[branch/<name>:filter]` otherwise.
- **No filter runs:** the step empties the command of every filter driver the configuration names
  with `-c`. A merge may write a path no check asks, such as the path merge-ort moves a side of a
  conflict to. A path the checks ask is refused before the step where a filter covers it
  (API-branch-commands-check-the-handoff).
- **Every other driver:** before the step, `nuc` asks which driver the attributes of that commit
  name for every path the step may merge. Those are the paths of `HEAD` and of the tree it merges
  onto, and each path a commit of the branch changes since the merge base. A rename counts with
  both its paths, since git may pair them. A path whose attributes name no driver gets
  the one `merge.default` names. A driver the configuration gives a command, other than the one
  above, is not decided: exit 2, key `[branch/<name>:driver]`.
- **Directory renames:** a merge follows none. A file the branch adds in a directory the other side
  renamed stays at its own path, rather than move to one no check asks.
- **Built-in drivers:** `text`, `binary`, `union`, and a driver no configuration gives a command
  run no command, and pass.
- **The signer:** a step that writes commits, or pushes them under a certificate, would run the
  program that signs them. Where the repository's own configuration names it, `gpg.program`,
  `gpg.<format>.program`, or `gpg.ssh.defaultKeyCommand`, the step is not decided: exit 2, key
  `[branch/<name>:sign]`. The claim, whose commit git signs by no configuration, is not decided
  only where `push.gpgSign` asks git to sign its push, `if-asked` included. The system's and the
  user's global configuration stay in effect.
- **The committer:** before a step writes a commit, `nuc` asks git for the committer, `git var
  GIT_COMMITTER_IDENT`. It asks under its cleared environment and the variables the caller set
  that move where git reads its configuration: `GIT_CONFIG_PARAMETERS`, `GIT_CONFIG_COUNT` and its
  entries, `XDG_CONFIG_HOME`, `GIT_CONFIG_GLOBAL`, `GIT_CONFIG_SYSTEM`, and `GIT_CONFIG_NOSYSTEM`.
  The claim and the hand-off, which write new commits, ask for the author too, `git var
  GIT_AUTHOR_IDENT`. The step sets the name and the address git tells with `-c`, as
  `committer.name` and `committer.email`, and for the claim and the hand-off as `author.name` and
  `author.email`. It sets them on the calls that write commits alone, `commit-tree` and `rebase`.
  The rebase gets no author, so that each commit keeps its own. The environment of every call
  stays the allowlist of SEC-git-transport-on-users-route. The caller's variables that move the
  configuration stay out of every other call, and its identity variables count for nothing.
- **No identity:** where git tells none, the step is not decided before it writes: exit 2, key
  `[branch/<name>:identity]`. The message names each of those variables the caller set, under
  which git told none. It also says that `nuc` takes no `GIT_AUTHOR_*` or `GIT_COMMITTER_*` of the
  environment.

**Out of scope:** the hook `nuc hook merge-adr-index` itself, which
[API-shims-cite-one-adr](API-shims-cite-one-adr.md) decides; a merge of `nuc`
outside `nuc branch`, which makes none.

## Latitude

None.

## Alternatives considered

- **Pass no identity, as the old decision did** — a setup whose identity comes through one of
  those variables is refused where `git commit` works, and is told to set what is set (#275).
- **Pass `GIT_AUTHOR_*` and `GIT_COMMITTER_*` of the environment** — the second way of #275. It
  helps only a user who sets them, and the Dev Container of the issue sets none. The maintainer
  kept the identity to the configuration.
- **Set the identity read as `GIT_COMMITTER_NAME` and its kin** — the first way of #275 as it
  reads. It widens the environment of git's calls past the allowlist of
  SEC-git-transport-on-users-route, which `-c` on the writing calls does not.
- **Pass the variables that move the configuration to the commit itself** — git would read
  the configuration's filters and drivers under them in the very step that writes, against Q-7.
- **Name the cause in the refusal alone** — the third way of #275, kept as the message of a
  refusal. Alone it leaves the Dev Container of the issue refused.
- **Pass the author to the rebase too** — every commit the rebase writes would take the caller as
  its author, which git's own rebase never does.

- **Pass `nuc`'s driver only for the shim's command** — what the old decision did. A clone on
  v0.18.0 or later names `nuc` directly, and every rebase that merges the index would be refused.
- **Run the `nuc` the configuration names** — a command of the configuration again, against Q-7,
  and maybe another `nuc` than the one that runs.

- **Refuse every driver** — the simplest, and no command runs. A template project gets refused
  whenever both sides add an ADR, the most common case, and keeps the bash.
- **Neutralize every driver** — the rebase merges the index as text. Where the script's rebase
  merges cleanly, `nuc` stops on a conflict: no parity, and a stop the user cannot explain.
- **Run the configured driver** — the bash's behaviour. It runs whatever the clone's configuration
  and the committed `.githooks/` name, against Q-7.
- **Run `nuc`'s driver for every `merge=adr-index`, whatever the configuration says** — a clone
  that names no driver gets a text merge from git, so the result would differ from the script's.
- **Check every place git reads attributes from** — keeps the attributes git applies by default.
  Those places are open-ended: a tree a merge builds from both sides, an ignored file, one in a
  nested repository, a flag of the index, a spelling a file system folds, a file git hashes again.
  A check that names them all cannot be shown complete.

## Sources / Prior art

- gitattributes(5), *Defining a custom merge driver*: the command, the placeholders, and the
  built-in drivers.
  <https://git-scm.com/docs/gitattributes#_defining_a_custom_merge_driver>
- git(1), `--attr-source`, and the release notes of git 2.41.0, which brought it, and of 2.43.0,
  whose merge e95bafc52f (`jc/merge-ort-attr-index-fix`) fixed merge-ort under it.
  <https://git-scm.com/docs/git>
- The template's `.gitattributes` and its contributing guide, which set the driver.
- `scripts/test-ready-for-main.sh`, whose main case merges the index through the driver.
- The template's `NUC-hooks-and-index-run-nuc`, at its main on 2026-12-27, clause 8.
- Issue #275 of nuc-tools, and git-var(1) and git-commit-tree(1), *Commit information*: the
  variables and the configuration keys an identity comes from.
  <https://git-scm.com/docs/git-var>

## Consequences

- Positive: `nuc branch ready` merges the ADR index as the script does, and runs no command of the
  repository (Q-7). The merge it runs is the one the hook scenarios hold to the bash's.
- Negative: a project that sets its own driver, or the ADR-index driver to another command, keeps
  the bash for `ready`. `nuc` trusts its own hook to merge as the committed driver would; a project
  that changed `.githooks/merge-adr-index` gets the template's merge. A git before 2.43.0, such as
  Apple's, keeps the bash for `ready` and `drop`.
- Negative: the steps apply other attributes than the script's do, so a file they write may differ
  in its line endings, or in a filter no driver ran:
  - the rebase ignores the attributes a branch changes itself;
  - the switch of `drop` writes the paths of the local `main` by those of `origin/main`;
  - neither applies a `.gitattributes` the index lacks, such as an ignored one.

  Where the script's rebase stops on a directory rename, `nuc` rebases the file at its own path.
- Negative: after a rebase that stopped, the `git rebase --continue` the user runs is git's own.
  It reads the attributes of the index and the working tree and runs the drivers the configuration
  names.
- Positive: a setup whose identity comes through `GIT_CONFIG_SYSTEM`, a global file, or `-c`
  hands off, claims, and rebases as `git commit` commits there (#275).
- Negative: `nuc` reads the configuration under the caller's variables once more each run. The
  read runs no command, as the comparison of drivers does not.
- Follow-ups: the step of `nuc branch claim`, which merges nothing.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: SEC-branch-driver-and-identity`.
It must check the following:

- A branch and `origin/main` both add a row to the ADR index, and the configuration sets the
  template's driver, whose file under `.githooks/` writes a canary. `nuc branch ready` rebases the
  branch with every row kept, and the canary is not created. The same holds where the
  configuration names `nuc hook merge-adr-index %O %A %B %S %X %Y` and a `nuc` on the `PATH`
  writes a canary.
- A path both sides change carries another driver, whose command writes a canary. `nuc branch
  ready` exits 2 with `[branch/ready:driver]`, leaves `HEAD` and the working tree as they were,
  and the canary is not created. The same holds for a driver `merge.default` names, and for one
  on a path the tree it merges onto renamed.
- `origin/main` names another driver for a path whose deeper `.gitattributes` overrides it, and
  the branch deletes that file. `nuc branch ready` rebases the branch, and the canary is not
  created.
- `origin/main` defines a macro that names another driver, and a `.gitattributes` the index does
  not carry as it stands applies it to a path both sides change. The file is ignored, marked
  unchanged, outside the sparse checkout, or tracked under another spelling. `nuc branch ready`
  rebases the branch, and the canary is not created. With a filter in place of the driver, `nuc
  branch drop` takes up `origin/main` and the filter does not run. The file is ignored there, or
  lies in an ignored nested repository or behind an ignored symbolic link.
- A git that says it is 2.42.0, and one that says it is 2.39.5 and lacks `check-attr --source`.
  `nuc branch ready` exits 2 with `[branch/ready:driver]`, `nuc branch drop` with
  `[branch/drop:filter]`, and both leave `HEAD` as it was.
- A file and a directory of the same name conflict, and the attributes of `origin/main` name a
  filter for the path merge-ort moves a side to. `nuc branch ready` stops on the conflict, and the
  filter does not run.
- `origin/main` renames a directory the branch adds a file to, and its attributes name a filter
  for the path the rename would move it to. `nuc branch ready` rebases the file at its own path,
  and the filter does not run.
- The repository's own configuration names a `gpg.program` that writes a canary. `nuc branch
  ready` exits 2 with `[branch/ready:sign]`, and the canary is not created.
- The configuration sets `user.useConfigOnly` and names no committer. `nuc branch ready` exits 2
  with `[branch/ready:identity]` and leaves `HEAD` as it was.
- The same holds for the claim of `nuc branch claim` on a remote. Without a committer it exits 2
  with `[branch/claim:identity]`. Where `push.gpgSign` is on, the remote offers a certificate, and
  a `gpg.program` of the repository's own configuration writes a canary, it exits 2 with
  `[branch/claim:sign]`. Nothing is pushed, and the canary is not created. With that program and
  nothing asking to sign, the claim goes through.
- The repository's own configuration names no identity and sets `user.useConfigOnly`, and a file
  `GIT_CONFIG_SYSTEM` names gives `user.name` and `user.email`. `nuc branch handoff` writes its
  commit with that author and committer. `nuc branch claim` writes its claim with them, and `nuc
  branch ready` rebases with that committer and keeps each commit's author.
- Without that file, but with `GIT_CONFIG_SYSTEM` set and `GIT_COMMITTER_NAME` and
  `GIT_COMMITTER_EMAIL` in the environment, `nuc branch handoff` exits 2 with
  `[branch/handoff:identity]`. The message names `GIT_CONFIG_SYSTEM` and says that `nuc` takes no
  `GIT_COMMITTER_*` of the environment.
