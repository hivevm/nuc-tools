# Ticket: `github/check-lists` decides the gate step as the template's `main` does

## What to build

From v0.15.0, `github/check-lists` refuses a gate step as the template's check-github.sh at the
pinned commit does (#202, hivevm/nuc#148): the reasons `optional`, `shell`, and `operator`, the
runner read from the start of the line, and the step read as an item of the job's `steps:` list.
A tree of an earlier release is checked as before. On a tree without the runner, the rule
compares with the list `nuc` carries, as the ADR of ticket 01 decides.

## Acceptance criteria

- [ ] Given each case of `scripts/host/github/fixtures/check-github.txt` at the pinned commit, when
  the rule runs at v0.15.0, then it reports what the bash reports, key and wording.
- [ ] Given a gate step with `if:`, `continue-on-error:`, or a job with `needs:`, when the rule
  runs at v0.15.0, then it reports one `optional` finding per key; at v0.14.5, none.
- [ ] Given `defaults: run: shell:` of the job or the workflow, when the rule runs, then it reports
  nothing, as clause 8 of SEC-gate-judges-in-ci names only the step's own keys.
- [ ] Given the pinned tree without the runner, when the rule runs, then it compares the
  workflows with the list of v0.15.0 and reports no `absent`.
- [ ] Given the parity corpus, when the harness runs, then the rule agrees with the bash on every
  tree and variant.

## Read first

- Touches: `src/rules/github_check_lists.rs`, `src/check_lists.rs`, `tests/tables/`,
  `tests/parity/`
- SEC-gate-judges-in-ci clause 8; the ADR of ticket 01 on the rules that read the runner
- Issue #202
- The golden path: how the rule took up the gate step of v0.14.5
- The seam: the rule's unit tests and the table copy of check-github.txt

## Blocked by

- docs/plan/release-without-scripts/01-the-adrs-of-the-cut.md
- docs/plan/release-without-scripts/02-tracer-the-list-of-v0-15-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
