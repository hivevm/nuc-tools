# Ticket: An ADR is due on the rules ARCH-rules-git-gate-runs-bash leaves to a bash no release ships

## What to build

ARCH-rules-git-gate-runs-bash decides that `nuc` ports no rule whose decision needs a process
other than git, and leaves each such rule to the bash. The system no longer bears two of its
clauses out:

- Clause 2 says the template keeps such rules in its bash. From v0.16.0, the floor of `nuc`
  0.16.0, no template release ships bash (API-floor-at-v0-16-0); `shell/bash-floor`,
  `shell/root`, and the rest of the shell lint have no home but a project's own copy (#218).
- Clause 6 lets `src/shell/gate.rs` start bash for each line of `scripts/check-all.sh` it does not
  run in-process. No tree from the floor on carries that runner (`src/gate/lists.rs:2`), and
  `src/shell/gate.rs` starts no bash; it starts only the declared checks' programs.

Draft a successor through `propose-adr` that states the decision for trees from the floor on: what
becomes of the rules left to the bash (#218 asks for a port of the shell lint beyond ShellCheck),
and the one exception of the gate without the runner. The human decides whether #218 is planned
with it.

## Acceptance criteria

- [ ] Given the successor, when it is proposed, then no clause names a process or a file that no
      tree from the floor on has, and it says what a project does for `shell/bash-floor` and
      `shell/root`.
- [ ] Given the successor's *Enforcement*, when the tests run, then a test holds that
      `src/shell/gate.rs` starts only resolved programs of declared checks.

## Read first

- Touches: `docs/adr/ARCH-rules-git-gate-runs-bash.md` (to read), `src/shell/gate.rs`,
  `tests/tables.cases`
- Issue: #218.

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is due, and the human accepts it first.
