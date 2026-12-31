# Ticket: The tests of the take-ups cite G-14, G-15, and G-16

## What to build

`nuc check` notes on `main` that seven criteria have no test: G-14, G-15, G-16, G-17, Q-13, Q-14,
and Q-15. The plan take-up-v0-19-0 named G-14, G-15, and G-16 as served, and its tickets wrote the
tests that serve them:

- G-14, `nuc` carries the release: the test of the known releases in `tests/releases.rs`;
- G-15, a twin passes `nuc gate` after the judgments: `tests/contract/upgrade_tables.rs`, the trial
  of hivevm/nuc#211 end to end;
- G-16, no clause binds only the template's repository: the tests on the copy of v0.19.0 in
  `tests/contract/setup.rs`, or none yet.

G-17, Q-13, Q-14, and Q-15 stay out: the plan take-up-v0-19-0 did not name them as served. G-16
is close to a review's judgment, so a test may not decide it.

None of them cites its criterion (NUC-decisions-cite-tests §2). Add the `Verifies:` markers where a
test decides the criterion. Where none does, as may hold for G-16, name the test that would, or
say in the hand-off why the criterion stays without one.

## Acceptance criteria

- [ ] Given the tests, when `nuc check` runs, then G-14 and G-15 are no longer among the criteria
      without a test.
- [ ] Given G-16, when the ticket lands, then a test cites it, or the hand-off names why none can.

## Read first

- Touches: `tests/releases.rs`, `tests/contract/upgrade_tables.rs`, `tests/contract/setup.rs`
- ADRs: NUC-decisions-cite-tests.
- `docs/SPECIFICATION.md`, G-14 to G-16.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
