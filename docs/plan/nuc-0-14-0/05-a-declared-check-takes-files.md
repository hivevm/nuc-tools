# Ticket: A declared check takes `files`, a pathspec git expands

## What to build

A `[[check]]` table of `nuc.toml` may hold `files`, an array of git pathspecs, `:!` magic
included. `nuc gate` lists the files with git, tracked and untracked, ignored files left out. It
appends them to the `run` vector in git's order, with no shell, and runs the check. An empty
expansion runs the check without them. A `files` that is no array of strings refuses `nuc.toml`
as unreadable, naming the label. This is the first ticket of the new keys, and it proves the change
of the table's reading that the next one builds on. The branch deletes the backlog entry
a-declared-check-takes-no-glob.

## Acceptance criteria

- [ ] Given a table `run = ["printf", "%s\n"]` and `files = ["*.sh", ":!tests/"]` in a tree
      with `a.sh`, `tests/b.sh`, and an ignored `c.sh`, when `nuc gate --only <label>` runs,
      then the check prints `a.sh` alone.
- [ ] Given a pathspec that matches nothing, when the gate runs, then the check runs with `run`
      alone.
- [ ] Given `files = "*.sh"`, a string, or `files = []`, when any command reads `nuc.toml`, then
      it refuses with exit 2 and `[config/toml:unreadable]`, naming the label and the cause.
- [ ] Given a file name with a space or a leading `-`, when the gate runs, then the program gets
      it as one argument, and no shell reads it (Q-7).
- [ ] Given a table of only `label` and `run`, when the gate runs, then it runs as today (a pin).
- [ ] Given `checks/declared`, when a check has `files`, then the rule holds it to the CI step as
      it holds any other.

## Read first

- Touches: `src/config.rs`, `src/gate.rs`, `src/rules/checks_declared.rs`, `tests/check.rs`,
  `tests/contract.rs`, `docs/backlog/a-declared-check-takes-no-glob.md`
- API-command-line-and-check-keys clause 9, SEC-gate-executes-declared-checks (clauses 8 and 9),
  API-toml-refusals-keyed
- The golden path: the reading of `run` in the config module; how the gate lists files by git
- The seam: `tests/check.rs` (gate_job), the refusals in `tests/contract.rs`

## Blocked by

- docs/plan/nuc-0-14-0/01-the-adrs-of-0-14-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause.
