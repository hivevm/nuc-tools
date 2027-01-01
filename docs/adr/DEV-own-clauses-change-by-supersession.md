# DEV-own-clauses-change-by-supersession: A change of a clause of an ADR of this repository is a supersession that restates the old ADR whole

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** every ADR of this repository that changes a clause of another ADR of this repository, and the drafts of such ADRs

## Context

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing. That rule stands in no clause:

- DEV-checks-change-here-against-copies and API-remap-lists-what-it-leaves state it in their
  *Context*. The latter restates `API-remap-moves-base-citations`, which first stated it, through
  two supersessions.
- `API-floor-at-v0-16-0` stated it under its alternatives, for the ADRs it superseded. Its
  successor API-floor-at-v0-19-0 cites this ADR for it.

The rule file, the conventions, and the mechanics of the record do not name it. A session that
drafts an ADR reads the ADRs that bind its paths. It finds none of those three by the paths of a
change to a check.

On 2026-12-31, the plan take-up-v0-19-0 drafted three answers as narrowings of ADRs of this
repository. Its questions 1 and 3 changed clauses of API-citations-follow-the-clause-home, of
API-setup-close-names-side-effects, and of API-upgrade-merges-rules-and-setup. The maintainer
ruled each a supersession. Ticket 01 of that plan then drafted three successors, each restating its
old ADR whole.

Two ADRs set aside one item of another ADR of this repository without superseding it. Each named
the item in its *Context*: *Standard output* of `API-sensors-ported-settings-read-inside`, set
aside for one sensor, while the other ADR's text stayed true for every other sensor.

- API-release-notes-sum-the-budget is in force and still sets the item aside for `release-notes`.
  The item now stands in API-sensors-join-by-own-adrs.
- `API-review-binding-passes-adr-removal`, of 2026-12-31, set it aside for `review-binding`. Its
  successor API-review-binding-passes-take-ups sets aside no item of another ADR. The item of
  API-sensors-join-by-own-adrs names the report of that sensor itself.

The maintainer decided on 2026-12-31 that no later ADR sets aside an item of another. The one left,
API-release-notes-sum-the-budget, stands as it is until the next normalization folds it into the
ADR that holds its item.

NUC-documents-are-fixed §6 says that a convention that constrains future choices must become an
ADR. This rule constrains every later ADR of this repository.

## Decision

We will change a clause of this repository's ADRs only by supersession.

1. **A change is a supersession.** An ADR may change what a clause of an ADR of this repository
   in force decides. It must then supersede that ADR. It must restate the old ADR whole. Each
   clause it keeps must keep its number.
2. **The draft says so.** A draft that changes a clause of another ADR of this repository names
   that ADR and the clause in its *Context*, and carries it in `Supersedes:`.

**Out of scope:**

- the `Extends:` and `Narrows:` fields, which NUC-base-is-fixed §1 decides for a clause of a
  `NUC-` ADR;
- the move of a citation at a take-up, which NUC-decisions-are-proposed-then-accepted §6 decides;
- a normalization, which restates the record as a new series.

## Latitude

None.

## Alternatives considered

- **A case set aside** — an ADR may set aside one item of another for the rule IDs, sensors,
  or commands it names, while the other's text stays true for every case it does not name. It
  would spare restating a long ADR for a change that binds one sensor. But it is a narrowing by
  another name, and the maintainer ruled on 2026-12-27 and 2026-12-31 that such a change is a
  supersession.
- **A convention in `docs/CONVENTIONS.md`** — no ADR. But a convention holds how code and tests
  are written. A rule that constrains every later ADR must be an ADR (NUC-documents-are-fixed §6).
- **Leave the rule where those three ADRs state it** — no new text. A drafter then meets it only
  by chance, as the plan take-up-v0-19-0 did.

## Sources / Prior art

- The maintainer's rule of 2026-12-27, as DEV-checks-change-here-against-copies records it.
- The plan take-up-v0-19-0, its questions 1 to 4 and the decisions of 2026-12-31.
- API-release-notes-sum-the-budget, which sets aside an item for one sensor, and
  `API-review-binding-passes-adr-removal`, which did until API-review-binding-passes-take-ups
  superseded it.
- The hand-off of #324, the branch of the spec take-up-findings-v0-19-0, for the cost of the rule.

## Consequences

- Positive: a drafter of this repository reads the rule in the record, by the ADRs in force.
- Negative: a supersession restates a long ADR whole for a change of one clause. The spec
  take-up-findings-v0-19-0 measured it, as the hand-off of #324 records:
  - Five successors restated their predecessors whole, 2601 lines of ADR text. Among them were
    1076 lines of `API-upgrade-names-what-it-leaves`, now API-upgrade-takes-up-from-floor.
  - Ticket 01 took four review rounds on them (bb854c30, c6667818, 1063c44e, 20fec32a).
  - Tickets 03 to 06 revised them in eight more commits of ADRs only: 44a3bd0a, b9090e40,
    7b363803, 65908d8f, b6375ec7, f38c9ed6, e83c0cad, and 6cdba29d.
- Negative: the ADR that sets aside an item stands against this rule until the next
  normalization.
- Follow-ups: the next normalization may fold the ADR that sets aside an item into the ADR that
  holds it.

## Enforcement

**Not mechanically decidable:** whether an ADR changes what a clause of another decides is a
reading of both texts. No field of the header names a clause of an ADR of this repository. The
review of each proposed ADR reads its *Context* for the statement of clause 2.
