# Ticket: the reference shims run `nuc gate`

## What to build

The reference shims under `shims/` run `nuc gate --changed` on answer 3, and the documentation
check through `nuc gate` on answer 4 and in `pre-merge-commit`, as the successor of the shim
contract decides. Their answers, refusals, and keys stay. The scenario harness of the hooks runs
each hook with the new shims and `nuc`, against the bash hooks.

## Acceptance criteria

- [ ] Given each scenario of the hooks, when the harness runs it with the new shims, then it agrees
  with the bash hooks, and each refusal ends in its key.
- [ ] Given a hook on a machine without bash on the `PATH` and a list of ported checks only, when
  `pre-commit` and `pre-push` run, then they pass on green and refuse on red.
- [ ] Given a `nuc` older than the one that brings `nuc gate`, when a new shim runs, then it
  refuses, as `nuc.toml`'s minimum makes it.

## Read first

- Touches: `shims/`, `tests/hooks.rs`, `tests/parity/hook-scenarios.sh`, `tests/parity/hooks.tsv`,
  `CONTRIBUTING.md` (the table of the git hooks), `README.md`
- The successor of API-hook-contract-keyed-shims, NUC-hooks-run-nuc,
  TEST-hook-scenarios-on-bash-hooks
- The seam: the scenario harness of the hooks; the shims' tests in `tests/hooks.rs`

## Blocked by

- docs/plan/nuc-gate/04-superseding-adrs.md (the successor of the shim contract reviewed)
- docs/plan/nuc-gate/08-gate-parity.md

## Mode

with the human: the fail-closed path of the hooks is a protected part, and
DEV-one-agent-one-ticket allows no unattended work. The stop: where a shim needs more than a POSIX
sh, git, and `nuc`, the session writes it here and hands off.
