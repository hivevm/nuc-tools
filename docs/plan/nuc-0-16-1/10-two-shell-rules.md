# Ticket: The rules `shell/sed-in-place` and `shell/grep-q-pipefail`

## What to build

Milestone 0.16.1, #218. As the accepted successor of
ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared) decides, two rules refuse GNU
sed's in-place flag `sed -i`, and a pipe into `grep -q` in a script that sets `pipefail`, in every
tracked shell script, `.github/scripts/` included. They read the cases of the template's
`check-shell.sh` of v0.14.5, and the copied cases of the two rules move as
ARCH-rules-git-gate-runs-bash §4 (now ARCH-rules-ported-or-declared) and its successor say, listed
in `tests/tables.cases`.

They run as `comments/width` does: from an entry of the list `nuc` carries, and a rule does not run
while `nuc.toml` leaves it off, so a patch turns no green project red. The entry is shown as skipped
only where `nuc.toml` leaves all its rules off. The ADR names the entry. This ticket does not turn
them on in this repository: the gate runs the released `nuc` 0.16.0, which refuses a rule it does
not know, so ticket 11 turns them on after the pin of 0.16.1.

The test the successor's *Enforcement* names, that `src/shell/gate.rs` starts only resolved programs
of declared checks, lands here, and the doc of the ported table in `src/gate.rs` no longer says the
shell rules are left to the bash. The backlog entry `port-the-shell-lint-beyond-shellcheck.md` goes,
and the entry `a-release-without-the-runner-needs-more-than-the-gate.md` no longer points at it.

## Acceptance criteria

- [ ] Given a tracked script with `sed -i`, when `shell/sed-in-place` is on, then it fails with its
      key, and `sed -i ''` and `sed -i.bak` fail or pass as the ADR decides.
- [ ] Given a script with `set -o pipefail` and a pipe into `grep -q`, when `shell/grep-q-pipefail`
      is on, then it fails; without `pipefail` it passes.
- [ ] Given a `nuc.toml` that does not name them, when `nuc check` and `nuc gate` run, then neither
      runs, `Script modes` still runs `shell/mode` where `nuc.toml` turns it on, and
      `github/check-lists` reports nothing.
- [ ] Given the tests, when they run, then a test holds that `src/shell/gate.rs` starts only
      resolved programs of declared checks.
- [ ] Given `tests/tables.cases`, when it is read, then it lists each copied case of the two rules
      that moved.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #218 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/rules/`, `src/rules/mod.rs`, `src/bash.rs`, `src/gate.rs`, `src/gate/lists.rs`,
  `src/shell/gate.rs`, `tests/check.rs`, `tests/tables.cases`, `tests/contract.rule-ids`,
  `docs/backlog/`
- ADRs: the successor of ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared) from
  ticket 01, API-shell-mode-holds-adapter-scripts, API-rules-read-the-carried-list
- The golden path: `shell/mode` and its tests

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the rule tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
