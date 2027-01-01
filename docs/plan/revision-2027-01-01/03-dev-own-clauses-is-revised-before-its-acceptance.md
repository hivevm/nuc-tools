# Ticket: DEV-own-clauses-change-by-supersession is revised before its acceptance

## What to build

The proposed DEV-own-clauses-change-by-supersession, of 2026-12-31, cites as ADRs in force two
that were superseded on 2027-01-01 (e4d382d8):

- API-review-binding-passes-adr-removal, now API-review-binding-passes-take-ups, in its *Context*
  (line 30) and its *Sources* (line 77);
- `API-sensors-ported-settings-read-inside`, now `API-sensors-ported-pass-take-ups` (now
  API-sensors-join-by-own-adrs), in its *Context* (line 33).

Its *Context* also names `API-remap-moves-base-citations` (line 13), superseded twice since,
now API-remap-lists-what-it-leaves. `nuc remap` reads no proposed ADR, so the acceptance left these
lines as they stood. The hand-off of #324 left them for the human.

Revise the draft in a commit of ADRs only, before the human accepts it:

- Name each ADR by its successor where the text means the ADR in force, and as history where it
  means the old text.
- Say whether API-review-binding-passes-take-ups still sets aside an item of another ADR. Its
  ticket said it sets aside none.
- Add to its *Consequences* what the rule cost in take-up-findings-v0-19-0. Five successors
  restated their predecessors whole, 2601 lines of ADR text, among them 1076 lines of
  API-upgrade-names-what-it-leaves (now API-upgrade-takes-up-from-floor). Ticket 01 took four
  review rounds on them. Tickets 03 to 06 revised them in eight more commits of ADRs only. The
  hand-off of #324 names each.

The human then decides whether to accept the draft, or to weigh its alternative *A case set aside*
again against that cost.

## Acceptance criteria

- [ ] Given the revised draft, when `nuc check` runs, then it passes, and no line of the draft
      names a superseded ADR as in force.
- [ ] Given the revised draft, when the human reads its *Consequences*, then the cost measured in
      take-up-findings-v0-19-0 stands there with the commits it comes from.

## Read first

- Touches: `docs/adr/DEV-own-clauses-change-by-supersession.md`, `docs/adr/README.md`
- ADRs: DEV-own-clauses-change-by-supersession, API-review-binding-passes-take-ups,
  API-sensors-join-by-own-adrs, API-release-notes-sum-the-budget,
  NUC-decisions-are-proposed-then-accepted.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the ADR is the human's to accept, and the cost may move the decision.
