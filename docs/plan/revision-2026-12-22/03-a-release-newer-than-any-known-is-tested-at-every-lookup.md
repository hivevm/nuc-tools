# Ticket: A release newer than any known is tested at every lookup

## What to build

#189 found that a tree of v0.14.3, newer than any release `nuc` 0.9.0 knew, was compared at the
newest by `nuc check` but run all as bash by `nuc gate` and refused by rule-load. Its fix added
`gate_compares_a_tree_of_a_newer_release_at_the_newest_nuc_knows` and
`rule_load_compares_a_tree_of_a_newer_release_at_the_newest_nuc_knows` to `tests/contract.rs`; no
test holds `nuc check` and a hook without a runner on such a tree, nor the four lookups to one
answer. One test places one tree of a release newer than the newest known through all four and
asserts the compared release of each; the two tests of the fix fold into it or stay beside it.

Evidence: #189 (0e527f4d), a fault in a release, found only by a take-up.

## Acceptance criteria

- [ ] Given a tree whose README names a release above the newest `nuc` knows, when each of the
  four places it, then the test asserts the release it compares at, and fails where one of them
  answers otherwise.
- [ ] Given the change, when the lookup of `nuc check` or of a hook is made to take the exact
  release, then the test fails. Ticket 02 of this revision, which makes the four lookups one
  function, keeps this test as it is.

## Read first

- Touches: `tests/releases.rs` or `tests/contract.rs`, `tests/support/`
- API-releases-from-v0-14-2, API-sensors-at-latest-known-release, API-gate-runs-without-runner §4,
  API-gate-runs-without-runner §13

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a lookup the test
shows to answer otherwise, which is a fault to file, not to fix
here.
