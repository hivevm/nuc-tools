# Spec: `nuc branch` ports the template's git workflow scripts

## Problem

The template ships three scripts that change the repository: the readiness script that prepares a
branch for its pull request into `main`, the drop script that takes up a merged branch and deletes
it, and the work-tickets skill's claim script. All three are bash. A maintainer on macOS without a
current bash, or on Windows, cannot run them, and every other step of the workflow already runs
through `nuc`. The parity of `nuc` with the template's bash stops short of them.

## Solution

A maintainer runs `nuc branch ready`, `nuc branch drop`, and `nuc branch claim <ticket>
[<remote>]` where the scripts ran before. Each leaves the repository, the remote, the standard
output, and the exit code as the script of the release the project carries does, runs no hook, and
refuses where it cannot decide. The parity harness proves each against its script on fixture
repositories with a local bare remote. Once it holds, the template can switch over.

## Existing behaviour

Greenfield in `nuc`: no command changes refs, and no git call of `nuc` reaches a remote. What must
stay:

- Every other git call keeps the cleared environment, the neutralized keys, and
  `protocol.allow=never`; the tests of SEC-git-cleared-branch-transport pin them (the stand-in git
  of the git CLI tests, the decoy repository, the partial clone whose ssh command must not run).
- The bash scripts and their self-tests stay as they are; the comparison runs against them.
- The usage line and the exit codes of every command, as API-command-line-with-sense decides.

## Goals served

- G-10, once the maintainer lands it in the specification: the three subcommands leave the
  repository, the remote, and the output as the script does.
- Q-2: the parity harness compares each subcommand with its script.
- Q-4: the subcommands run on Linux, macOS, and Windows without bash.
- Q-7: no hook and no command the repository's configuration names runs.
- Q-8, Q-9, Q-10: writes stay in the repository and its remote, on the repository named, and no
  token appears in any output.
- Q-1: a state the command cannot decide ends it with exit 2 before its first write.

## User stories

1. As a maintainer on macOS without a current bash, I want to prepare my branch for its pull
   request with `nuc branch ready`, so that I need no bash for the integration steps.
2. As a maintainer whose pull request merged, I want `nuc branch drop` to take up `main` by a
   fast-forward and delete the branch, so that my clone follows the remote without my typing
   five git commands.
3. As a dispatching session, I want `nuc branch claim <ticket>` to create the ticket's branch at
   `main`, so that a second session cannot claim the same ticket.
4. As a dispatcher across clones, I want `nuc branch claim <ticket> <remote>` to claim on the
   remote first, so that a clone on another machine sees the claim.
5. As a maintainer, I want each subcommand to refuse exactly where its script refuses, with the
   same exit code and output, so that switching from the script changes nothing I rely on.
6. As a maintainer whose repository has a large-file filter, I want the subcommand to refuse
   before it writes anything, so that my working tree never holds a pointer in place of a file.
7. As a maintainer, I want my hooks not to run when `nuc` rebases, switches, or merges, so that no
   committed content runs through `nuc`.
8. As a maintainer with a private remote, I want the fetch and the push to use my credential
   helper or SSH agent, so that the subcommands work without my handing them a token.
9. As a maintainer whose clone's own configuration names a credential helper or an SSH command, I
   want the subcommand to refuse before it fetches, so that no command of the clone runs.
10. As the template's maintainer, I want the parity harness to compare every subcommand with its
    script, so that I can switch the template over once it holds.

## Implementation decisions

- One command group `branch` with three subcommands, each the port of one script, named and
  argued as API-branch-commands-change-the-repository decides; `--repo` in place of `--root`.
- The decisions are pure: from the git state the shell gathered, a subcommand's core decides
  whether to refuse and which git steps to take, in order. The shell gathers the state, carries
  out the steps under the cleared environment, and stops at the first that fails. A decision that
  needs a state only a step makes, such as the refs after a fetch, asks the shell between steps,
  as the sensors' cores do.
- Which release's script a subcommand acts as is read from the README's release line, as for
  `nuc sense`; a release without the script is not decided.
- The transport clause of SEC-git-cleared-branch-transport applies to the fetch and the push alone:
  the scheme of the remote's URL allowed, the user's credential helper and SSH command kept, the
  clone's own refused, `SSH_AUTH_SOCK` passed.
- A refusal of `nuc`'s own is keyed `[branch/<name>:<reason>]`.
- The comparison with the scripts is a new table of the parity harness, beside the sensors': a
  row per subcommand and scenario, each scenario a fixture repository with a local bare remote,
  compared on the refs, `HEAD`, the index, the working tree, the remote's refs, the standard
  output, and the exit status.

## Testing decisions

- The contract tests of `nuc` at the process seam, as the tests of `nuc sense` do: a fixture
  repository, `nuc branch` run as a process under a cleared environment, its exit code, output,
  and the repository's state asserted. They cite API-branch-commands-change-the-repository and,
  for the transport, SEC-git-cleared-branch-transport.
- The canary hook and the canary filter of the existing isolation tests, copied for the hooks and
  the filters a subcommand would run.
- The parity harness's scenarios, copied from the sensor scenarios, each building its fixture and
  its local bare remote through git; the remote is a `file` URL, so no case reaches a network.
- The bash self-tests of the three scripts as the catalogue of cases: each case a scenario or a
  contract test.

## Out of scope

- The normalize skill's map script.
- When the template drops the bash scripts and switches its documents over; that is the
  template's release.
- A transport other than `https`, `ssh`, and `file`; a repository whose own configuration names a
  credential helper, an SSH command, or a URL rewrite keeps the bash.
- Writing through a filter.
- The four sensors that stay bash, and `scripts/check-all.sh`.

## ADR impact

- Binding: API-branch-commands-change-the-repository (accepted by the maintainer on 2026-12-11,
  proposed in the tree until its first test lands), SEC-git-cleared-branch-transport,
  SEC-repository-commands-neutralized-in-submodules, ARCH-rules-hooks-and-command-plans,
  API-sensor-cores-ask-the-shell, API-command-line-with-sense, TEST-parity-harness,
  TEST-fixtures-with-own-home, NUC-main-only-via-pr, NUC-checks-are-bash.
- ARCH-rules-hooks-and-command-plans names three kinds of decision in the library: rules, hooks,
  and commands that write a plan of files. A command that plans git steps on refs, a remote, and
  the working tree is a fourth kind it does not decide. The tracer bullet proposes the ADR that
  decides its shape, through `propose-adr`, before it builds on it.
- API-command-line-with-sense decides the output and exit codes of every command; `nuc branch` and
  its keys join it, which may need its superseding ADR; the tracer bullet finds out.
