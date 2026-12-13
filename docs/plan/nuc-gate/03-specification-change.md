# Ticket: draft the specification's change for a command that executes

## What to build

A draft of the change to the specification, for the maintainer to land: `nuc gate` executes
repository content, which Q-7 and *Threats* forbid today. The session writes the draft with the
maintainer, in the conversation or under `.scratch/`, and never edits the specification itself.
The draft covers:

- a new goal: when a hook runs the checks, `nuc gate` runs the runner's list and passes or fails as
  the runner of the carried release does;
- Q-7 and its line under *Threats*: an exception for `nuc gate` alone, which runs only on the call
  of a user or a shim and trusts the repository as the shim that starts the runner does today. It
  executes only the runner's scripts it does not port and the declared checks, spawned directly,
  each program resolved over the absolute entries of the `PATH`. Every other command executes
  nothing;
- the constraint on the runtime dependency: git, and for `nuc gate` the programs a project names;
- Q-8, Q-10, and Q-11: what a process `nuc gate` spawns writes, prints, or fetches is its own.
  `nuc gate` itself writes only its lock, inside the git directory unless the user names another
  place;
- Q-4, both halves: the bash a hook may use extends to the scripts `nuc gate` runs as bash; and the
  test suite runs without bash on the `PATH` of the process under test, except the tests of the
  bash path of `nuc gate`, which need bash on its own `PATH`;
- the Assumption that the template switches its hooks and checks over to `nuc` once parity is
  reached: a partial switch, check by check as each reaches parity, replaces it.

## Acceptance criteria

- [ ] Given the draft, when the maintainer reads it, then each clause of the specification that
  SEC-gate-runs-declared-commands contradicts has a proposed wording.
- [ ] Given the maintainer's landing of the change, when the traceability check runs, then the new
  goal is listed as pending until a test cites it.

## Read first

- Touches: nothing tracked; the draft lies under `.scratch/`
- `docs/SPECIFICATION.md`: *Goals*, *Quality Goals* Q-4, Q-7, Q-8, Q-10, Q-11, *Constraints*,
  *Threats*
- SEC-gate-runs-declared-commands, NUC-documents-are-fixed §2

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the maintainer's to change (DEV-one-agent-one-ticket), and
no test decides a wording. The stop: the session drafts and hands off; it lands nothing.
