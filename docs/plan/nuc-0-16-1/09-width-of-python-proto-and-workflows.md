# Ticket: The width of Python, proto, and the lines of a workflow

## What to build

Milestone 0.16.1, #251. As the accepted successor of
API-rule-comments-width-leaves-vendored (now API-comment-width-rules-per-kind) decides, rules hold
the `#` comments and docstrings of Python, the `//` and `/* */` comments of proto, and every line
of `.github/workflows/*.yml` to the width. A line that cannot break passes as today, and columns
are characters.

They run as `comments/width` does: from an entry of the list `nuc` carries, and a rule does not run
while `nuc.toml` leaves it off, so a patch turns no green project red. The entry is shown as skipped
only where `nuc.toml` leaves all its rules off. The ADR names the entry. This ticket does not turn
them on in this repository: the gate runs the released `nuc` 0.16.0, which refuses a rule it does
not know, so ticket 11 turns them on after the pin of 0.16.1.

## Acceptance criteria

- [ ] Given a `.py` file with a wide `#` comment and a wide docstring line, when the rule is on,
      then both fail with their keys.
- [ ] Given a `.proto` file with a wide `//` comment, when the rule is on, then it fails.
- [ ] Given a workflow with a wide line that is no comment, when the rule is on, then it fails, and
      a URL alone on its line passes.
- [ ] Given a workflow with a wide `uses: owner/action@<sha> # vX.Y.Z` line, when `workflows/width`
      is on, then it passes, and a wide line of a short value and a comment of several words fails.
- [ ] Given a `nuc.toml` that turns on `comments/width` but not these rules, when `nuc check` runs,
      then its verdicts are those of 0.16.0.
- [ ] Given a `nuc.toml` that does not name them, when `nuc check` and `nuc gate` run, then neither
      runs, the gate shows `Comment line width` as skipped where `comments/width` is off too, and
      `github/check-lists` reports nothing.
- [ ] Given the work in the pull request of the milestone, when the ticket closes, then #251 carries
      a status comment that names the pull request.

## Read first

- Touches: `src/rules/comments_width.rs`, `src/rules/mod.rs`, `src/gate/lists.rs`, `tests/check.rs`,
  `tests/contract.rule-ids`
- ADRs: the successor of
  API-rule-comments-width-leaves-vendored (now API-comment-width-rules-per-kind) from ticket 01,
  API-rules-read-the-carried-list
- The seam: the rule tests of `comments/width`

## Blocked by

- docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md

## Mode

unattended once the batch of ADRs is accepted: the rule tests decide it, it touches no release and
no remote, and the stop is a test that stays red in two attempts on one cause.
