# Ticket: the ADRs of the cut are proposed

## What to build

Three proposed ADRs, in commits of ADRs only, handed to the maintainer before any ticket works
against them:

- **The owner of a check after the last release with bash.** An ADR of this repository decides
  how a check changes once no bash remains. The template's `NUC-` clause states the duty and names
  the rule's key. It cites the specification's non-goal and Q-2 as this plan moved them.
- **The rules that read the runner or the scripts, on a release with a list.** For each of
  `docs/check-lists`, `github/check-lists`, `budget/list`, and `traceability/coverage`: what it
  reads in place of the runner or the scripts, or that it reports nothing there. The coverage of
  the accepted `NUC-` ADRs once their self-tests are gone is decided here, with the options named:
  the template keeps tests of its own that cite them, or the rule counts a citation by a test of
  `nuc`, or the clause is exempt with its reason.
- **The sensors on a release without scripts.** What the `rule-load` sensor holds the tree to in
  place of the script's blob, and the port of `red-commits`: the list in-process per commit, no
  declared check, no file of the repository (Q-7). It supersedes the clauses of
  API-sensors-ported-by-git that hold the blob and name `red-commits` as not ported.

## Acceptance criteria

- [ ] Given the three drafts, when `scripts/sensor-plain-rules.sh --require` runs on them, then it
  reports nothing.
- [ ] Given each draft, when the maintainer reads its *Alternatives considered*, then the simplest
  option stands there with the reason it was or was not chosen.
- [ ] Given the branch, when the ADRs are committed, then each commit changes nothing outside
  `docs/adr/`, and the hand-off names the commit the maintainer reviews.

## Read first

- Touches: `docs/adr/`
- The skill `propose-adr`, and its catalogue
- API-gate-runs-runner-lists clause 13 and its *Consequences*; API-sensors-ported-by-git;
  NUC-checks-are-bash; the specification's non-goals and Q-2
- The rules `src/rules/docs_check_lists.rs`, `src/rules/github_check_lists.rs`,
  `src/rules/budget_list.rs`, `src/rules/traceability_coverage.rs`, by their reading of a missing
  file
- The template's tree at the pinned commit: where its `Verifies:` markers stand

## Blocked by

- None (can start immediately)

## Mode

with the human: each ADR is the maintainer's decision, and DEV-one-agent-one-ticket allows no
unattended work.
