# Ticket: The parity harness turns off git's background work once, for every git

## What to build

The parity harness turns off git's maintenance per command: `cgit` of `scripts/check-parity.sh`
passes `-c maintenance.auto=false`, and `scripts/lib/gate-parity.sh` sets it in each fixture. A
git it starts another way still may start one. The harness sets `maintenance.auto=false` and
`gc.auto=0` once through `GIT_CONFIG_COUNT` for every git it runs, as `scripts/lib/selftest.sh`
sets `core.autocrlf`, and its self-test reads the git trace of every scenario for a maintenance or
gc that started, not of two.

Evidence: the same race was fixed twice, 0bdab7fc (#178) for the fetches and b0d5c724 (#180) for
the commits of the branch and gate scenarios, 40 of 8613 copies. The convention *A harness turns
off git's background work for every git it starts* of `docs/CONVENTIONS.md` states the rule.

## Acceptance criteria

- [ ] Given the harness, when it runs any git, then the environment carries
  `maintenance.auto=false` and `gc.auto=0`, and no command passes them on its own.
- [ ] Given the self-test, when a scenario of any kind starts a maintenance or a gc, then it fails
  and names the scenario.

## Read first

- Touches: `scripts/check-parity.sh`, `scripts/lib/*-parity.sh`, `scripts/test-check-parity.sh`
- TEST-parity-corpus-v0-14-2, OPS-parity-and-platforms-run-apart

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a scenario whose
results change with the setting.
