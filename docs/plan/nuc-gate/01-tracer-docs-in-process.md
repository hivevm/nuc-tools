# Ticket: `nuc gate` runs the documentation check in-process from the runner's list

## What to build

The tracer bullet through new ground: the first command of `nuc` that runs a list of checks.
`nuc gate` reads the `run` lines of the runner, maps the documentation check to the `docs/` rules
of `nuc check`, runs them in-process where `nuc.toml` turns on every one, and reports the
documentation self-test as skipped with CI named. It prints each check's line, the slowest, and
the summary on the standard error, and the findings on the standard output, and exits 0, 1, or 2.
It executes nothing: a line it would run as bash ends the run with exit 2, which ticket 05
replaces. One check at a time, no lock, no `--changed`.

## Acceptance criteria

- [ ] Given a fixture whose runner lists the documentation check and its self-test, and whose
  `nuc.toml` turns on every `docs/` rule, when `nuc gate` runs on a green tree, then it exits 0,
  shows the check as passed and the self-test as skipped with CI named, and prints no finding.
- [ ] Given the same fixture with a broken link, when `nuc gate` runs, then it exits 1, prints the
  finding of `docs/links` on the standard output, and names the documentation check under the
  failed ones on the standard error.
- [ ] Given a `nuc.toml` that leaves one `docs/` rule off, when `nuc gate` runs, then it does not
  run the check in-process, and with no bash path yet exits 2 naming the line.
- [ ] Given `--verbose`, when `nuc gate` runs, then each check shows all it printed; given an
  unknown argument, it exits 2 with its usage.
- [ ] Given a fixture without a runner, or with a `run` line it cannot read, when `nuc gate` runs,
  then it exits 2 and names the cause.
- [ ] Given a fixture whose runner lists a script that would create a canary, when `nuc gate`
  runs, then the canary is not created.
- [ ] The first contract test cites API-gate-runs-check-all-list; the overview names the new
  module.

## Read first

- Touches: `src/shell/mod.rs`, a new core module of the gate and its shell module, `src/lib.rs`,
  `src/rules/docs_check_lists.rs` (how the list is read), `src/config.rs`, `tests/contract.rs`,
  `tests/functional_core.*`, `docs/ARCHITECTURE.md`, `README.md` (the commands)
- API-gate-runs-check-all-list, ARCH-rules-hooks-and-command-plans, API-command-line-with-sense,
  API-version-coupling-hook-defaults, NUC-checks-are-bash §6
- The runner itself, `scripts/check-all.sh`, read whole: its output and exit codes are the target
- The golden path: `nuc sense` from its shell to its core; `nuc check` for running rules
- The seam: the process seam of the contract tests on fixture repositories
  (TEST-fixtures-with-own-home)

## Blocked by

- None (can start immediately)

## Mode

with the human: it adds a public command and a parser of repository content, both protected parts,
and DEV-one-agent-one-ticket allows no unattended work. The stop: where the list cannot be read the
way the rule `docs/check-lists` reads it, the session writes what it found here and hands off.
