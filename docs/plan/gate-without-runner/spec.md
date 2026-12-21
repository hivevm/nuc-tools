# Spec: `nuc gate`, the hooks, and CI work without the bash runner

## Problem

The template wants to drop its bash scripts, about 15,000 lines with their self-tests. `nuc` ports
nearly all of them, but it still needs them in the tree:

- **`nuc gate` needs the runner and the scripts.** It reads its list from the runner and runs a port
  only where the bash script lies in the tree unchanged.
- **CI needs the runner.** `nuc gate` takes no range of a pull request, so the CI job runs bash. The
  fixups check judges a pull request in bash alone.
- **A hook needs the runner.** Where it is missing, a hook passes without a check and without a
  word.
- **A declared check stands in two places.** It is a table in `nuc.toml` and a step in the workflow.

## Solution

`nuc` learns the four things first. The template then moves in two releases of its own:

- A CI job runs `nuc gate --ci <target> <base> <head>` in place of the runner. It passes and fails
  as the runner does, while the scripts still lie in the tree.
- That one step runs every check `nuc.toml` declares, and no second step is needed for them.
- On a template release that ships no runner, `nuc gate` runs a list `nuc` carries, without bash.
- On such a release a hook runs its check through `nuc gate`.

This plan ends with a release of `nuc` that can do this. No template release without a runner exists
yet, so the list is built and tested on a fixture list. The list of the real release follows when
the template names it.

## Existing behaviour

- `nuc gate` refuses `--ci`, passes the fixups check without judging, and leaves the self-tests of
  the ported scripts to CI. The contract tests of the gate and the gate scenarios of the parity
  harness pin it.
- `nuc gate` exits 2 without a runner. A contract test pins it.
- `nuc hook` answers 0 where the runner is missing. The hook tests and the hook scenarios pin it.
- The rule `checks/declared` takes only a step that runs the check itself. Its unit tests pin it.
- What must stay: every verdict of `nuc gate` without `--ci` on a tree with a runner, and every
  answer of `nuc hook` on a tree with a runner or without `nuc.toml`. A ticket that changes an
  existing test names the reason.

How a project gets there: it takes up the release of `nuc`, and nothing changes for it, but for a
project with `nuc.toml` and without a runner whose README names no release `nuc` knows. Its hooks
now refuse, as `nuc gate` did before. A template release that moves CI, and a later one that drops
the scripts, bring the rest.

## Goals served

- G-11: `nuc gate` runs in a CI job, and on a release without a runner.
- G-2: a hook runs its check on such a release.
- G-6: the fixups finding has a key and an explanation.
- Q-1: no gate and no hook passes undecided where the runner is missing.
- Q-2: the parity harness holds `nuc gate --ci` to the runner with `--ci`.
- Q-4: on a release without a runner, the gate needs no bash.
- Q-6: a project that passes today passes with the new release of `nuc`.
- Q-7: a gate in CI runs only what the runner ran there.

## User stories

1. As the template's maintainer, I want CI to run `nuc gate --ci`, so that the runner and the
   scripts can go.
2. As a maintainer of a derived project, I want one CI step to run my declared checks too, so that I
   keep no second list.
3. As a contributor, I want a fixup in a pull request into `main` to fail in CI as it does today, so
   that none reaches `main`.
4. As a contributor on macOS or Windows, I want the hooks to check my commit without bash and
   without the scripts, so that I install `nuc` alone.
5. As a maintainer, I want the gate to name each rule my `nuc.toml` leaves off, so that I see what
   does not run.
6. As a maintainer who lost the runner or `nuc.toml` by mistake, I want the gate to fail, so that I
   do not trust a green that checked nothing.

## Implementation decisions

- The three ADRs under *ADR impact* decide the behaviour. The tickets repeat none of it.
- The range of a pull request goes to a script as arguments and to a port as values. Neither the
  core nor the shell builds a command line from it.
- The fixups port judges the subjects the shell hands it. It is no rule of `nuc check`.
- Which release ships a runner is one function of the core. `nuc gate` and `nuc hook` both ask it.
- The lists `nuc` carries are a parameter of that core. The shipped binary has none in this plan,
  and no variable or option hands it one, since a caller could then choose what the gate runs.
- The tickets gather on one `feat/` branch, which reaches `main` with the last ticket. An ADR flips
  to accepted there, as the maintainer decides then. So neither `main` nor a release holds code that
  an accepted ADR forbids.

## Testing decisions

- Contract tests on the binary for all that a tree with a runner can show, as the gate's tests do
  today.
- Unit tests of the core on a fixture list for a release without a runner, since the binary carries
  no such list yet. The later work on the real release repeats them on the binary.
- The gate scenarios of the parity harness compare `nuc gate --ci` with the runner, on fixture
  repositories with a merge commit as CI checks it out.
- The hook tests run the shims with the built `nuc`. The hook scenarios stay as they are.

## Out of scope

- the list of a real template release without a runner, and the blobs and corpus trees of it;
- `github/check-lists` and the other rules that read the runner or the scripts, on a release that
  moves CI or drops the scripts; the template changes them first;
- the `rule-load` sensor on a release without scripts. It refuses there, since
  API-sensors-at-latest-known-release holds the tree's script to its blob. An ADR in its place comes
  before the list of a real release;
- `nuc upgrade` across the release that drops the scripts;
- this repository's CI, which stays on the bash runner until it takes up a template release that
  moves (SEC-gates-switch-per-check);
- a port of the shell lint, the map script of the normalization, and the two sensors that run on
  instruction and have no port;
- any change in the template repository.

## ADR impact

Three proposed ADRs decide this work, on the branch that carries this plan:

- API-gate-runs-without-runner, in place of API-gate-blobs-of-latest-known;
- API-hook-checks-without-runner, in place of API-hook-contract-without-nuc;
- SEC-gate-may-judge-in-ci, in place of SEC-gate-runs-declared-commands.

This plan needs no further ADR. The list of a real release needs a successor of
API-sensors-at-latest-known-release. These bind the work as well: ARCH-rules-git-gate-runs-bash,
API-releases-from-v0-14-2, API-command-line-with-branch, SEC-gates-switch-per-check,
TEST-hook-scenarios-on-bash-hooks, TEST-parity-corpus-v0-14-2, and DEV-one-agent-one-ticket.
