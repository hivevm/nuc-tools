# Ticket: The README names every command the usage line names

## What to build

The usage line of `src/shell/mod.rs` names `nuc check`, `nuc hook`, `nuc measure`, `nuc sense`,
`nuc branch drop|ready`, `nuc branch claim`, `nuc upgrade`, `nuc explain`, and `nuc --version`.
The README's *Usage* › *Commands* names all but `nuc sense` and `nuc branch`. The README never
named `nuc sense`, and `nuc branch` landed in #134, #135, #137, and #138 without a line there. A
maintainer who reads the README to replace the template's readiness, drop, and claim scripts finds
no command for them.

The README gains a line for `nuc sense <name>` and one for `nuc branch`, each in the form of the
other lines: what it does, its arguments, its exit codes, the key of its refusals, and the ADR
that decides it. The line of `nuc branch` names what keeps a repository on the bash scripts, which
the closed spec `docs/plan/nuc-branch/spec.md` listed as out of scope:

- a remote whose URL is of a scheme other than `https`, `ssh`, and `file`;
- a remote reached through a remote helper or a `remote.<name>.vcs`, and a URL a rewrite of any
  scope turns into another;
- a clone whose own configuration names a credential helper, an SSH command or `ssh.variant`, an
  upload or receive pack, a protocol it allows, a proxy, or a key under `http.`, as a clone that
  `actions/checkout` made does with `http.<url>.extraheader`;
- for the claim's push: a `pushurl`, a second `url`, a `pushInsteadOf`, or a remote under
  `.git/remotes/`, which would send the push elsewhere than the fetch;
- a committer git does not know, and a signing program the clone's own configuration names;
- a merge driver other than the template's ADR-index driver on a path the rebase may merge;
- a path the command would write under an active filter, and a checked-out submodule.

A test holds the README to the usage line, as `tests/overview.rs` holds the overview to the
modules: a command the usage line names and the README's *Commands* does not fails it, by name.

Evidence: the tree. `git log -S'nuc sense' -- README.md` finds no commit, and the usage line names
both commands.

## Acceptance criteria

- [ ] Given the README, when a reader reads *Usage* › *Commands*, then it finds `nuc sense` and
  `nuc branch` with their arguments, exit codes, and refusal keys, and the cases that keep the bash
  scripts for `nuc branch`.
- [ ] Given a command of the usage line that the README's *Commands* lacks, when the test runs,
  then it fails and names the command.
- [ ] Given the change, when `scripts/check-docs.sh` and `scripts/check-traceability.sh` run, then
  both pass.

## Read first

- Touches: `README.md`, `src/shell/mod.rs` (the usage line, read only), `tests/overview.rs`
- API-command-line-declares-checks, API-branch-commands-keep-remote-hooks,
  SEC-git-transport-on-users-route (*Decision*, *Transport*), NUC-documents-are-fixed
- `README.md`: *Usage* › *Commands*, the line of `nuc upgrade` as the form to copy

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the README's
wording of exit codes would differ from API-command-line-declares-checks for `nuc branch`, the
session takes the wording of API-branch-commands-keep-remote-hooks, names the difference under
ticket 03 of `docs/plan/revision-2026-12-12/`, and decides nothing more of it here.
