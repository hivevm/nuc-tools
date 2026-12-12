# Ticket: the transport of `nuc branch` refuses what the clone's own configuration names

## What to build

The fetch and the push of `nuc branch` refuse, with exit 2 and nothing fetched or pushed, a remote
whose URL is of a scheme other than `https`, `ssh`, or `file` or is rewritten by `insteadOf`, and a
clone whose own configuration names a credential helper, `core.sshCommand`, `ssh.variant`, or an
upload or receive pack. They pass `SSH_AUTH_SOCK`, and on Windows `USERPROFILE`, `APPDATA`, and
`LOCALAPPDATA`, beside the allowlist, and nothing else.

The tracer bullet already refuses a scheme other than `https`, `ssh`, or `file`, and a remote
helper's `<transport>::<address>`, with the key `[branch/drop:transport]`; its contract test covers
`ext`. It passes `SSH_AUTH_SOCK` and the Windows variables on the fetch. Left here: the rewrite by
`insteadOf`, the keys of the clone's own configuration, and the stand-in's check of the fetch's
environment.

## Acceptance criteria

- [ ] Given a clone whose configuration names `core.sshCommand`, a `credential.helper`, or a
  `remote.<name>.uploadpack` that each write a canary, when a subcommand fetches, then it exits 2,
  names the key, and no canary is created.
- [ ] Given a remote of the scheme `ext`, or one an `insteadOf` rewrites, when a subcommand
  fetches, then it exits 2 and reaches nothing.
- [ ] Given the stand-in git of the git CLI tests, when a subcommand fetches, then its environment
  holds the allowlist and `SSH_AUTH_SOCK` alone, and its arguments allow the remote's scheme alone.

## Read first

- Touches: `src/shell/git.rs` (`transport_scheme`, `transport_step`), `src/shell/branch.rs`,
  `tests/contract.rs`, `tests/git_cli.rs`
- SEC-git-cleared-branch-transport (*Transport*), SEC-repository-commands-neutralized-in-submodules
- The golden path: the stand-in git and the partial clone of the git CLI tests

## Blocked by

- docs/plan/nuc-branch/01-tracer-drop.md

## Mode

with the human: it is the security boundary of the transport, and DEV-one-agent-one-ticket allows
no unattended work. The stop: a key git honours that the clause does not name, written here.
