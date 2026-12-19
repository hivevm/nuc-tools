# Ticket: The host module owns the adapters' directory

## What to build

`src/host.rs` holds the readings of the template's `scripts/lib/host.sh` that the gate and the
rules share. The directory of the hosts' adapters and the kind of a script are still read in other
places:

- the literal `scripts/host/` and its parsing stand outside `src/host.rs` in `runner::with_hosts`
  (`src/runner.rs`), `host_script_at` of `src/rules/github_check_lists.rs`, `is_read` of
  `src/rules/docs_opens_no_issue.rs`, and two walks of `Tree` in `src/shell/tree.rs`, one for the
  gate's host scripts and one for the check tables;
- the kind of a script by the name of its file, self-test or sensor, stands in `host::named` and
  `host::is_sensor`, and again in `gate::file_name`, `gate::tested`, and `gate::is_self_test`;
- `branch::ready::HOST_STEP` names v0.13.1 a second time beside `rules::HOST_ADAPTERS`.

`src/host.rs` owns the directory, as a constant and as the function that tells a path's host and
its name, and the kind of a script. Each place above asks it. The shell keeps one walk of
`scripts/host/`, whose callers take the part they need. `HOST_STEP` becomes
`rules::HOST_ADAPTERS`, or names it. No finding, report, or plan changes.

Evidence, from the reviews and hand-offs of `nuc-v0-13`:

- ticket 04, review 1, S2: two walks of `scripts/host/*/*.sh`, in `src/shell/tree.rs` and
  `src/shell/gate.rs`. Review 2, S1, found that the refactor that joined them widened what the gate
  refuses, while its commit message claimed no change;
- ticket 05, a doubt: `traceability/sensor-tests` did not reuse `Tree::host_scripts`, since the
  bash lists by `git ls-files`;
- ticket 10, a doubt: `HOST_STEP` duplicates `rules::HOST_ADAPTERS`.

## Acceptance criteria

- [ ] Given the source after the change, when a reader searches the code of `src/` outside the
  tests for the literal `scripts/host/`, then it stands only in `src/host.rs`, in the table of
  the gate's ported scripts, and in the template's line of the host loop that `src/runner.rs`
  matches byte for byte (`LOOP`).
- [ ] Given `gate::is_self_test` and `gate::tested`, when the change lands, then they ask
  `src/host.rs`, or they are gone.
- [ ] Given `src/shell/tree.rs`, when it lists the hosts' subdirectories, then one function does
  it, and the walk that lists by git stays apart where its bash lists by git, as ticket 05 found.
- [ ] Given the suite, the copies of the tables, and the parity harness, when they run, then they
  pass unchanged.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/host.rs`, `src/runner.rs`, `src/gate.rs`, `src/shell/tree.rs`, `src/shell/gate.rs`,
  `src/rules/github_check_lists.rs`, `src/rules/docs_opens_no_issue.rs`, `src/branch/ready.rs`,
  `docs/ARCHITECTURE.md` (*Rules*, *Gate*), `tests/functional_core.guarded` where a walk moves
- API-gate-reads-closed-runner-forms, ARCH-rules-hooks-plans-with-findings,
  `docs/CONVENTIONS.md`: *The shell reads, the rules decide*

## Blocked by

- docs/plan/revision-2026-12-17/03-the-gate-module-splits-by-concept.md
- docs/plan/revision-2026-12-17/04-one-walk-of-the-jobs-of-a-workflow.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a walk that would
read or refuse a file one of its callers does not read today. The session names it and asks before
it joins the walks, since ticket 04 of `nuc-v0-13` widened the gate's refusals this way.
