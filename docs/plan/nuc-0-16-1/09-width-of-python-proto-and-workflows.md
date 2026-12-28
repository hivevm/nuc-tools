# Ticket: The width of Python, proto, and the lines of a workflow

## What to build

Milestone 0.16.1, #251. As the accepted successor of API-rule-comments-width-leaves-vendored
decides, rules hold the `#` comments and docstrings of Python, the `//` and `/* */` comments of
proto, and every line of `.github/workflows/*.yml` to the width. A line that cannot break passes as
today, and columns are characters.

They run as `comments/width` does: from an entry of the list `nuc` carries, shown as skipped while
`nuc.toml` leaves their rules off, so a patch turns no green project red. Which entry, new or
existing, the ADR decides. This ticket does not turn them on in this repository: the gate runs the
released `nuc` 0.16.0, which refuses a rule it does not know, so ticket 11 turns them on after the
pin of 0.16.1.

## Acceptance criteria

- [ ] Given a `.py` file with a wide `#` comment and a wide docstring line, when the rule is on,
      then both fail with their keys.
- [ ] Given a `.proto` file with a wide `//` comment, when the rule is on, then it fails.
- [ ] Given a workflow with a wide line that is no comment, when the rule is on, then it fails, and
      a URL alone on its line passes.
- [ ] Given a `nuc.toml` that turns on `comments/width` but not these rules, when `nuc check` runs,
      then its verdicts are those of 0.16.0.
- [ ] Given a `nuc.toml` that does not name them, when `nuc check` and `nuc gate` run, then neither
      runs, the gate shows their entry as skipped, and `github/check-lists` reports nothing.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #251 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/rules/comments_width.rs`, `src/rules/mod.rs`, `src/gate/lists.rs`, `tests/check.rs`,
  `tests/contract.rule-ids`
- ADRs: the successor of API-rule-comments-width-leaves-vendored from ticket 01,
  API-rules-read-the-carried-list
- The seam: the rule tests of `comments/width`

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the rule tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
