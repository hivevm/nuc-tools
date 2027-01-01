# Ticket: A test decides G-15, the twin that passes the gate after the judgments

## What to build

Ticket 04 of this revision added the `Verifies:` markers of G-14, G-15, and G-16 where a test
decides them. It found a test for G-14 alone (22993345). No test runs `nuc gate` on a tree after
`nuc upgrade`:

- the trial of hivevm/nuc#211 in `tests/contract/upgrade_tables.rs` decides what the upgrade
  writes and lists (G-4), on a minimal fixture that no gate would pass;
- the copy of v0.19.0 in `tests/contract/setup.rs` reaches a green gate after the setup, but no
  upgrade runs on it.

Write the test that decides G-15. Take the set-up copy of v0.19.0 of
`core_case_5_every_step_done_and_the_gate_green` (`tests/contract/setup.rs`), upgrade it to a
following release through `tests/support/upgrade.rs`, do the judgments `nuc upgrade` lists, and
assert that `nuc gate` exits 0. Cite G-15 on it. What the release notes name beyond the judgments
stays with the review of the notes, as G-15 allows.

G-16 stays without a test: a file or a `NUC-` clause that binds only the template's repository
passes the gate too, so whether one exists is a judgment of the review of a cut. A test would
need a list of such files and clauses, and no decision names one.

## Acceptance criteria

- [ ] Given the set-up copy of v0.19.0 taken up to a following release, when the judgments
      `nuc upgrade` lists are done, then `nuc gate` exits 0, and the test cites G-15.
- [ ] Given the change, when `nuc check` runs, then G-15 is no longer among the criteria without a
      test.

## Read first

- Touches: `tests/contract/setup.rs`, `tests/contract/upgrade_tables.rs`,
  `tests/support/upgrade.rs`
- ADRs: API-upgrade-leaves-clean-merges, NUC-decisions-cite-tests.
- Specification: G-15.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
