# Ticket: `nuc gate` runs checks side by side and holds a lock

## What to build

Job control and the lock, as the runner has them. `nuc gate` runs as many checks at once as the
machine has processors, or as `NUC_GATE_JOBS` says; 1 runs them one after another. The output keeps
the order of the list. One run holds a lock in the git directory, or where `NUC_GATE_LOCK` names; a
second waits and says so; a lock whose run has ended is taken over; a run beneath the holder, marked
by `NUC_GATE_LOCK_HOLDER`, takes none. A signal stops every check the run started and waits for
them. A run of the runner and one of `nuc gate` no longer exclude each other; the usage line and the
contributor-facing documents say so.

## Acceptance criteria

- [ ] Given a job count of 1 and of 4, when `nuc gate` runs a list of stubs, then the output is the
  same, in the order of the list.
- [ ] Given a job count of 0 or one that is no number, when `nuc gate` runs, then it exits 2.
- [ ] Given a run that holds the lock, when a second starts, then it waits, names the holder, and
  runs once the first ends; given a lock whose holder has ended, it takes it over.
- [ ] Given a run started beneath the holder, with `NUC_GATE_LOCK_HOLDER` inherited, when it
  starts, then it takes no lock.
- [ ] Given a TERM to `nuc gate`, when checks are running, then each is stopped and the lock is
  removed.
- [ ] Given the test suite, when it runs without `NUC_GATE_LOCK`, then no file outside the
  repository and its git directory is created (Q-8). A `NUC_GATE_LOCK` elsewhere is the user's
  own choice, and the usage line says so.

## Read first

- Touches: the gate's shell module, `tests/`, `docs/ARCHITECTURE.md`, `README.md` (the usage)
- API-gate-runs-check-all-list §6, SEC-gate-runs-declared-commands §6
- The runner's lock, `stop`, and `run`
- The seam: the process seam; signals on Linux and macOS, the Windows case named in the hand-off

## Blocked by

- docs/plan/nuc-gate/05-bash-and-changed.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a lock that cannot
be held portably on Windows is written here and handed off.
