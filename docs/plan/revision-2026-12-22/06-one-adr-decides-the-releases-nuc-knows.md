# Ticket: One ADR decides the releases nuc knows

## What to build

Through `propose-adr`, a proposed ADR that supersedes what five accepted ADRs say about the
releases `nuc` knows, in one decision: `nuc` decides v0.14.2 and later, compares a tree at the
latest release it knows at or before the tree's, and the corpus and the tables pin exactly those.
Today that is spread over clauses 5 to 10 of API-releases-from-v0-14-2,
API-sensors-at-latest-known-release, API-gate-runs-without-runner §4, TEST-parity-corpus-v0-14-2 §1,
and TEST-template-tables-v0-14-2 §5.

The proposal weighs, as one alternative, dropping the machinery no rule uses:
`Input::Release`, `on_every_release`, and `Checked::OnEveryRelease` of `src/shell/mod.rs` and
`src/placement.rs`, which API-releases-from-v0-14-2 §6, §7, and §9 keep for a next release whose
check changes.

Evidence:

- #189 and f0ab63b5: one rule, the compared release, stated in 11 files after it changed;
- the hand-off of 3c6b2ed1, *Unsure*: only a unit test of its own holds `on_every_release`, and the
  mutant that makes it return nothing survives.

## Acceptance criteria

- [ ] Given the proposed ADR, when the human reads it, then it names each clause it supersedes, its
  alternatives, and the test that will cite it.
- [ ] Given the human's answer, when it is accepted, then ticket 02 of this revision follows it.

## Read first

- Touches: `docs/adr/`
- The `propose-adr` skill; the five ADRs above

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is the human's to accept (NUC-decisions-are-proposed-then-accepted).
