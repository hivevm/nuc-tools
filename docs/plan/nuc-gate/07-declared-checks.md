# Ticket: `nuc gate` runs the checks `nuc.toml` declares, held to `checks.yml`

## What to build

A project declares its own checks in `nuc.toml`, each a label and an argument vector, in the keys
the successor of the command-line contract decides. `nuc gate` runs each after the runner's list,
spawned without a shell, from the root. A new rule of `nuc` fails where a declared check stands as
no `run` of a step of `checks.yml` with the same program and arguments. The program resolves over
the absolute entries of the `PATH` only, and on Windows only to an executable. One example
declaration, chosen with the maintainer, is added with its step in CI. This repository's own scripts
stay in the runner's list and run as bash.

## Acceptance criteria

- [ ] Given a declared check whose argument carries a space, `$HOME`, `;`, or `*`, when `nuc`
  reads `nuc.toml`, then it refuses naming the check and the character, before anything runs.
- [ ] Given a declared check with plain arguments, when `nuc gate` runs, then the program receives
  them as declared, and no shell is spawned.
- [ ] Given `cargo` declared on Windows, when `nuc gate` runs, then it spawns `cargo.exe` from an
  absolute `PATH` entry; given `tool.cmd`, `nuc` refuses it.
- [ ] Given a declared check whose program names a path, such as `scripts/x.sh` or `./tool`, when
  `nuc` reads `nuc.toml`, then it refuses before anything runs.
- [ ] Given a declared check that fails, when `nuc gate` runs, then it exits 1 and names its label.
- [ ] Given a declared check with an empty vector, or a key the successor does not know, when `nuc`
  reads `nuc.toml`, then it refuses with the key `config/toml:<reason>`.
- [ ] Given a step whose `run:` is one line of words split at spaces equal to the vector, when the
  rule runs, then it matches; given a `run:` with a quote, a backslash, or a `$`, it matches no
  declared check.
- [ ] Given a declared check with no step in `checks.yml`, when the new rule runs, then it fails
  with a finding naming the label; given the step, it passes.
- [ ] Given `nuc check`, `nuc hook`, `nuc sense`, and `nuc upgrade` on a fixture with a declared
  check that writes a canary, when each runs, then the canary is not created (Q-7).

## Read first

- Touches: `src/config.rs`, the gate's modules, a new rule module under `src/rules/`,
  `tests/contract.rs`, `tests/contract.rule-ids`, `tests/contract.rule-keys`, `nuc.toml`,
  `.github/workflows/checks.yml`, `docs/ARCHITECTURE.md`
- SEC-gate-runs-declared-commands, the successor of API-command-line-with-sense,
  API-config-refusals-keyed, NUC-checks-are-bash §5
- The seam: the process seam; the rule's cases in the contract tests

## Blocked by

- docs/plan/nuc-gate/04-superseding-adrs.md (the successor of the command-line contract reviewed)
- docs/plan/nuc-gate/05-bash-and-changed.md

## Mode

with the human: it widens a parser of repository content and touches CI, both protected parts, and
DEV-one-agent-one-ticket allows no unattended work. The stop: where the TOML subset cannot carry
the successor's keys without a crate, or where the example's step cannot be written as a `run:`
of plain words, the session writes it here and hands off.
