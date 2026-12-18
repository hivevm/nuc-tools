# Ticket: Propose how a review finds surviving mutants

## What to build

A `proposed` ADR, written through the `propose-adr` skill with the human, that decides whether and
how the mutants of a change are found before or in its review. This ticket lands the ADR alone;
its implementation is a ticket of its own once the human accepts it.

The reviews of `nuc-v0-13` found their weightiest findings by mutants, which each reviewer built
by hand:

- in thirteen of its 21 tickets a review found a refusal or a reading that no test decided, most
  by a mutant that survived the suite: tickets 01, 04, 07, 08, 09, 12, 14 (twice), 15, 16, 17
  (twice), 18, 19, and 20;
- the reviewers cloned the repository under `/tmp` for their mutants, and during review 1 of
  ticket 17 the volume was full, so every mutant ended in a failed build and the review could not
  verify its findings;
- in ticket 21 a mutant round ran against a stale build, restored files with an older modification
  time, and every mutant ran again.

[OPS-coverage-names-unrun-lines](../../adr/OPS-coverage-names-unrun-lines.md) answered the same
evidence of 2026-11-22 with a sensor of the lines no test runs. A mutant that survives runs on a
line the tests run and changes no assertion, which that sensor cannot see. Its *Context* names
mutants found by hand as the cause it was written for; they stayed the main cause.

The interrogation of `propose-adr` covers at least:

- the tool, such as cargo-mutants, and how the Dev Container and CI pin it, as
  `.devcontainer/install-cargo-llvm-cov.sh` pins cargo-llvm-cov; the supply chain it adds;
- what it mutates: the lines a change adds under `src/`, as the unrun-lines sensor reads them, or
  more;
- where it runs: a sensor of `scripts/check-all.sh`, a step the `review` skill names, or a job of
  CI, against its cost in seconds on a run that takes 1110 s today;
- where its build and its copies live, inside the repository's ignored directories, and how many at
  once;
- what it reports and whether it ever fails, as a sensor fails on nothing
  ([NUC-checks-are-bash §4](../../adr/NUC-checks-are-bash.md)).

## Acceptance criteria

- [ ] Given the interrogation of `propose-adr`, when the human's answers stop changing the
  decision, then a `proposed` ADR under `docs/adr/` records it with its alternatives, among them
  no tool at all, and its row stands in the index.
- [ ] Given the ADR, when a reader reads its *Context*, then it names the evidence above and the
  cost of a mutant run on this crate, measured on the session's machine and named as such.
- [ ] Given the ADR, when `scripts/check-docs.sh` and `scripts/sensor-plain-rules.sh` run, then
  they pass, and no long sentence stands in its *Decision*.

## Read first

- Touches: `docs/adr/` (a new ADR), `docs/adr/README.md` (its row)
- The skill `propose-adr`; OPS-coverage-names-unrun-lines, OPS-crates-pass-deny-and-audit,
  OPS-rust-behind-scripts-or-declared, NUC-checks-are-bash, DEV-one-agent-one-ticket

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is the human's to accept, and `propose-adr` interrogates the human before
the record is written.
