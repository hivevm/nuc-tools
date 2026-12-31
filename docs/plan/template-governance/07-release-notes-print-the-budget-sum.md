# Ticket: The release notes print the release sum of the budget

## What to build

`nuc sense release-notes` prints, after the merges, each line of `docs/budget.txt` that rose or
entered between the last release tag and the head, with its rise. It reads the list at both commits
through git, and parses it as the budget rules do. First `propose-adr` drafts the output, since it
changes a ported sensor of API-sensors-ported-settings-read-inside. The release sum is clause 5 of
NUC-rule-text-is-budgeted on the template's main, in its `OPS-` home from ticket 02.

The ADR decides what the sensor prints where no list exists at either commit, as on a derived tree.
It also decides how `--since` interacts with the sum. The backlog entry on a release tag off `main`
names a gap of the last tag that touches the sum too.

## Acceptance criteria

- [ ] Given a fixture repository with two tags and a list whose line rose and one that entered,
      when the sensor runs, then it names both lines with their rise.
- [ ] Given a list that only fell or did not change, when the sensor runs, then it prints what the
      ADR decides for no rise.
- [ ] Given a tree without a list at either commit, when the sensor runs, then its report is byte
      for byte that of 0.16.9.
- [ ] Given a list line that `budget/list` calls malformed, when the sensor runs, then it names the
      line as the ADR decides and does not stop.

## Read first

- Touches: `src/sense/release_notes.rs`, `src/sense/release_notes/`, `src/budget.rs`,
  `tests/contract.rs`, `docs/adr/`
- API-sensors-ported-settings-read-inside, API-command-line-explains-clauses, and the budget's
  `OPS-` home from ticket 02.
- The backlog entry `docs/backlog/release-notes-miss-a-tag-off-main.md`.
- The seam: the contract tests of `nuc sense release-notes`.
- Skill: `propose-adr`.

## Blocked by

- docs/plan/template-governance/02-the-homes-of-the-moved-clauses.md

## Mode

with the human: the ADR needs the human's acceptance, and DEV-one-agent-one-ticket allows no
unattended work.
