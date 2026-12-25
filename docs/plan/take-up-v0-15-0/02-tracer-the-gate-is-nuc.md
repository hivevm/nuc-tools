# Ticket: tracer — the project's gate is `nuc gate`

## What to build

The tree stands on template release v0.15.0, and `nuc gate` is the gate, locally and in CI.
`nuc upgrade v0.15.0` writes what it can: the `NUC-` ADRs, AGENTS.md, the blob list, `.agents/`,
`.github/scripts/`, the rules and the declared checks of the release, the budget list's move, the
removal of the template's scripts, and the `Template release` line. The session then does by hand
what the release notes leave to the project:

- each own line of the runner becomes a declared check with the same label;
- the host checks of the GitHub adapter move beside the template's host scripts, as declared
  checks, with their self-tests and fixtures;
- an own script that sources a library v0.15.0 drops keeps a copy of it at v0.14.5;
- a declared check runs ShellCheck on the project's own scripts;
- the four workflows that are no gate are declared in the configuration;
- the checks workflow runs `nuc gate --ci`, and the runner's variables take their new names;
- each `Verifies:` citation of an own ADR that leaves with a template self-test moves to an own
  test.

Each thing `nuc upgrade` lists, gets wrong, or leaves out is written into the hand-off as a
finding for nuc 0.14.0.

## Acceptance criteria

- [ ] Given the branch, when `nuc gate` runs locally, then it passes. It runs a declared check for
      each own line the runner had, under the same label.
- [ ] Given the pull request, when the checks workflow runs, then its step runs
      `nuc gate --verbose --ci`, and the job passes.
- [ ] Given the configuration, when github/check-lists runs, then it is on, and it reports none
      of the four workflows that are no gate.
- [ ] Given the tree, when it is listed, then no file of the template remains under the scripts
      directory, and the project's own scripts are there.
- [ ] Given a self-test of a moved or kept script, when it runs as a declared check, then it
      passes.
- [ ] Given the parity workflow, when it runs on the pull request, then every shard passes.
- [ ] Given the hand-off, when it is read, then it lists each step `nuc upgrade` did, did wrong,
      or left out.

## Read first

- Touches: `nuc.toml`, `scripts/`, `scripts/host/github/`, `.github/scripts/`,
  `.github/workflows/checks.yml`, `.agents/`, `AGENTS.md`, `docs/adr/NUC-*`,
  `docs/adr/NUC.blobs`, `docs/budget.txt`, `README.md`, `.githooks/`, `scripts/template.blobs`
- The release notes of template v0.15.0, steps 1 to 7.
- The normalize skill, section 7.
- API-toml-names-no-gate-workflows and SEC-bash-defaults-keep-the-step, for the declaration and
  the step.
- The gate's contract tests, for the labels and the verdicts.

## Blocked by

- docs/plan/take-up-v0-15-0/01-the-successor-adrs.md

## Mode

with the human: the outcome of `nuc upgrade` on this tree is not known before it runs, a push
needs the human's OK, and DEV-one-agent-one-ticket allows no unattended work. The stop: where
`nuc upgrade` fails or writes a tree the session cannot bring to a passing gate in two attempts,
the session writes what it found into this file and hands off.
