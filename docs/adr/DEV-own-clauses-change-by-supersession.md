# DEV-own-clauses-change-by-supersession: A change of a clause of an ADR of this repository is a supersession that restates the old ADR whole

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** every ADR of this repository that changes a clause of another ADR of this repository, and the drafts of such ADRs

## Context

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing. That rule stands in no clause:

- DEV-checks-change-here-against-copies and API-remap-moves-base-citations state it in their
  *Context*;
- API-floor-at-v0-16-0 states it under its alternatives, for the ADRs it supersedes.

The rule file, the conventions, and the mechanics of the record do not name it. A session that
drafts an ADR reads the ADRs that bind its paths. It finds none of those three by the paths of a
change to a check.

On 2026-12-31, the plan take-up-v0-19-0 drafted three answers as narrowings of ADRs of this
repository. Its questions 1 and 3 changed clauses of API-citations-follow-the-clause-home, of
API-setup-close-names-side-effects, and of API-upgrade-merges-rules-and-setup. The maintainer
ruled each a supersession. Ticket 01 of that plan then drafted three successors, each restating its
old ADR whole.

Two ADRs in force set aside one item of another ADR of this repository without superseding it:

- API-release-notes-sum-the-budget;
- API-review-binding-passes-adr-removal, of 2026-12-31.

Each names the item in its *Context*. The item is *Standard output* of
API-sensors-ported-settings-read-inside, set aside for one sensor. The other ADR's text stays true
for every other sensor. The maintainer decided on 2026-12-31 that no later ADR does so. The two
stand as they are until the next normalization folds each into the ADR that holds its item.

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
- API-release-notes-sum-the-budget and API-review-binding-passes-adr-removal, which set aside an
  item for one sensor.

## Consequences

- Positive: a drafter of this repository reads the rule in the record, by the ADRs in force.
- Negative: a supersession restates a long ADR whole for a change of one clause.
- Negative: the two ADRs that set aside an item stand against this rule until the next
  normalization.
- Follow-ups: the next normalization may fold each ADR that sets aside an item into the ADR that
  holds it.

## Enforcement

**Not mechanically decidable:** whether an ADR changes what a clause of another decides is a
reading of both texts. No field of the header names a clause of an ADR of this repository. The
review of each proposed ADR reads its *Context* for the statement of clause 2.
