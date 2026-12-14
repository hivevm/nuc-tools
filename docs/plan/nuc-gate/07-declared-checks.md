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

## Stop (2026-12-14)

The session stopped before any code. Neither stop the *Mode* names was reached: the TOML subset
can carry the `[[check]]` tables, and `cargo fmt --all --check` is a `run:` of plain words. Two
facts block the example declaration and the version the tables need, and both are the
maintainer's to decide.

1. **The hooks cannot read the example.** The hooks run the released `nuc` 0.2.2, as
   `release/gate/VERSION` and the Dev Container name it. It refuses a `nuc.toml` with a
   `[[check]]` table. Checked on a fixture with `nuc hook pre-commit`:
   - under `minimum = "0.2.2"`: exit 2, `nuc.toml:4: unreadable — a line is neither a comment nor
     'key = value'` `[config/toml:unreadable]`;
   - under `minimum = "0.3.0"`: exit 2, `requires nuc 0.3.0 or later, this is 0.2.2`
     `[config/toml:old]`.

   So the example in this repository's `nuc.toml` refuses every commit, merge, and push of the
   branch, and no agent bypasses the hooks. API-command-line-declares-checks names this
   consequence: a file with a table is unreadable to every older `nuc`. The example can land only
   where the hooks run a release that reads tables, which ticket 10 brings.
2. **No build of this tree can read a table yet.** API-command-line-declares-checks has a file with
   a table name in `minimum` at least the first release that reads tables. That release is the
   next one, a minor by OPS-nuc-version-by-change §2, so `0.3.0`. The build carries `Cargo.toml`'s
   `0.2.2`, a release without tables. Under `0.3.0` the build refuses every such file as `old`.
   Then no test at the process seam reads a table, and no criterion of this ticket passes. Moving
   `Cargo.toml` and `Cargo.lock` to the release's version is the pull request that prepares the
   release (OPS-nuc-version-by-change §5).

Options for the maintainer:

- **A (proposed).** This branch moves `Cargo.toml` and `Cargo.lock` to `0.3.0` ahead of the
  release, and the code names `0.3.0` as the first release that reads tables. Ticket 07 lands
  the reading, the gate, the rule of the fourth list, and the step `cargo fmt --all --check` in
  `checks.yml`, with the example declaration on a fixture. The declaration in this repository's
  `nuc.toml` moves to ticket 10, which raises `minimum` to the release anyway.
- **B.** As A, but the version stays `0.2.2` until the release. Every test that reads a table then
  waits for the release pull request, so ticket 07 cannot be done before it.
- **C.** The declaration lands in `nuc.toml` now. That needs the hooks on a build of this tree,
  which `CONTRIBUTING.md` forbids, or a release first.
