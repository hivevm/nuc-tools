# Ticket: the transport of `nuc branch` refuses what the clone's own configuration names

## What to build

The fetch and the push of `nuc branch` refuse, with exit 2 and nothing fetched or pushed, a remote
whose URL is of a scheme other than `https`, `ssh`, or `file` or is rewritten by `insteadOf`, and a
clone whose own configuration names a credential helper, `core.sshCommand`, `ssh.variant`, or an
upload or receive pack. They pass `SSH_AUTH_SOCK`, and on Windows `USERPROFILE`, `APPDATA`, and
`LOCALAPPDATA`, beside the allowlist, and nothing else.

The tracer bullet already refuses, before its fetch and with the key `[branch/drop:transport]`,
a scheme other than `https`, `ssh`, or `file`, a remote helper's `<transport>::<address>`, a
`remote.<name>.vcs`, a URL an `insteadOf` rewrites, and the keys of the clone's own configuration
the clause names, through `git::transport_url`; its contract tests cover each with a canary.
It passes `SSH_AUTH_SOCK` and the Windows variables on the fetch. `nuc branch claim` takes the same
refusals before its fetch and its push, and refuses besides, through `git::push_refusal`, a push
that would go elsewhere than the URL the check resolved (a `pushurl`, a second `url`, a
`pushInsteadOf`), and in `git::transport_url`, for every fetch and push, a protocol the clone's own
configuration allows. Every call empties `fetch.bundleURI` and sets
`core.alternateRefsCommand=true`. Left here: the contract tests of the clone's
own keys on the claim's push; the stand-in's check of the environment and the arguments of every
fetch and push; and the keys of the clone's own
configuration that send the transport through a host it names or trusts, `http.proxy`,
`http.<url>.proxy`, `remote.<name>.proxy`, `http.curloptResolve`, `http.sslCAInfo`,
`http.sslCAPath`, and `http.sslVerify=false`, which pass today and would hand a global helper's
credentials to that host. Left too: each fetch of `nuc branch` starts `git maintenance run
--auto`, which the bash's fetch starts as well; passing `--no-auto-maintenance` keeps the fetch to
the refs it was asked for.

## Acceptance criteria

- [ ] Given a clone whose configuration names `core.sshCommand`, a `credential.helper`, or a
  `remote.<name>.receivepack` that each write a canary, when `nuc branch claim` pushes, then it
  exits 2, names the key, and no canary is created.
- [ ] Given the stand-in git of the git CLI tests, when a subcommand fetches or pushes, then its
  environment holds the allowlist and `SSH_AUTH_SOCK` alone, and its arguments allow the remote's
  scheme alone.
- [ ] Given a repository whose `gc.auto` would start a maintenance, when a subcommand fetches,
  then no `git maintenance` runs.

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
