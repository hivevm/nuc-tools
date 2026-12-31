# API-inactive-adr-fields-unread: `docs/adr-supersessions` does not read the `Extends:` and `Narrows:` fields of a superseded or rejected ADR

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/adr-supersessions` in `src/rules/docs_adr_supersessions.rs`, where it reads the `Extends:` and `Narrows:` fields, the reading of an inactive status in `src/adr.rs`, its `decides` and its explain text, and its tests in `tests/check.rs`
- **Narrows:** [NUC-base-is-fixed §1](NUC-base-is-fixed.md)

## Context

Template release v0.19.0 removes clause 5 of NUC-template-learns-from-projects, and its number stays
unused. OPS-template-findings-are-read carries the field `Extends:` naming that clause.
OPS-template-findings-get-answered supersedes it, restates it whole, and drops the field.

The text of a superseded ADR is fixed. Outside a normalization, only a take-up moves a citation of
a `NUC-` clause in it, by the map of the release (NUC-decisions-are-proposed-then-accepted §6).
The file and its header stay until a normalization (NUC-adrs-are-named-by-category §4).

In nuc 0.16.11, `docs/adr-supersessions` reads the `Extends:` and `Narrows:` fields of every ADR.
It reads them in a superseded or rejected ADR as well. So the take-up of v0.19.0 fails the rule
with the reason `clause` on OPS-template-findings-are-read. The take-up stopped on this single
finding of `nuc gate` on nuc 0.16.11. The successor does not help, since the old file keeps its
field.

OPS-template-findings-get-answered weighed a rule that accepts a removed clause in a field, and
refused it. This ADR keeps that refusal for an ADR in force. It skips only the fields of an ADR
that binds nothing.

`docs/adr-refs` already reads neither a superseded nor a rejected ADR. Such an ADR binds nothing,
by [`AGENTS.md` §2](../../AGENTS.md#2-start-here). So its field extends or narrows no clause in
force.

Clause 1 of NUC-base-is-fixed lets a project ADR extend or narrow a clause, named in such a field.
The rule holds that each named clause exists. A change of what the rule decides needs an ADR of
this repository, by clause 2 of DEV-checks-change-here-against-copies. A `Narrows:` field names a
clause of a `NUC-` ADR alone, so this header names NUC-base-is-fixed §1. No ADR of this repository
in force decides how the rule reads the fields, so no supersession is due.

The maintainer decided on 2026-12-31 that nuc 0.16.12 carries the change. That release merges and
ships first, and the take-up of v0.19.0 follows on its pin.

## Decision

We will have `docs/adr-supersessions` read the `Extends:` and `Narrows:` fields of an ADR whose
status holds neither `⚪` nor `🔴`.

1. **The reading.** In clause 1 of NUC-base-is-fixed, a field `Extends:` or `Narrows:` binds while
   its ADR is in force. The rule holds the clauses of such a field in an ADR in force.
2. **The skip.** The rule does not read the `Extends:` and `Narrows:` fields of an ADR whose status
   holds `⚪` or `🔴`.
   - The reasons `field` and `clause` do not fail on such an ADR.
   - This is the reading of a superseded or rejected ADR that `docs/adr-refs` uses.
3. **The rest.** The fields of an ADR in force decide as before, byte for byte. Every other reason
   of the rule decides as before, on every ADR.
4. **The trees.** A derived tree can only lose findings by this change, never gain one (Q-6).
   - Every case of the copied tables on these fields names a proposed ADR, so none moves.
   - `tests/tables.cases` gains no line. No contract fixture holds such a field.
5. **The rule.** The `decides` of `docs/adr-supersessions` adds API-inactive-adr-fields-unread.
   The rule's explain text names the skip. The change decides the rule from nuc 0.16.12 on.

**Out of scope:**

- the `Supersedes:` field and the status line, which the rule reads on every ADR as before;
- the reason `base` on a superseded or rejected ADR that supersedes a `NUC-` ADR;
- a citation of a missing clause in the body of an ADR, which no rule reads under `docs/adr/`;
- the text of OPS-template-findings-are-read, which the next normalization may drop.

## Latitude

None.

## Alternatives considered

- **Normalize this repository's record with the take-up.** A normalization deletes the superseded
  file and its field. It runs only on a human's instruction and rewrites every ADR of the record,
  far beyond one field.
- **Edit the fixed text of the superseded ADR.** It removes the field in one line. Outside a
  normalization, a take-up moves only a citation in such a text, by the map of the release.
- **Move the field's citation by the map of v0.19.0.** The map's home of clause 5 is
  OPS-template-findings-are-read itself, so the field would name the ADR it stands in. The rule
  fails such a field with `field`, since it names no `NUC-` clause.
- **Skip a superseded or rejected ADR for every reason.** The reasons `unflipped`, `unnamed`,
  `unclaimed`, and `unaccepted` read the status line of a superseded ADR. The reason `base` holds
  what a rejected one supersedes. A whole skip would leave both unchecked.
- **A list of exempt files or fields in `nuc.toml`.** Each take-up that removes a clause would grow
  it by hand. Derived trees would read a key that only this repository needs.
- **A list of exempt ADRs inside the rule.** The exception would hold one file of this repository
  in the code, and the next removed clause would need another entry.
- **Skip a missing clause where the tree's file marks it removed.** The removed number leaves no
  mark in the template's text. An ADR in force naming it would pass too.
- **Keep clause 5 in the record until the next normalization.** The blob list of v0.19.0 pins the
  new text, so the old one fails `docs/base-blobs`.
- **Skip the fields of a superseded ADR alone, and read a rejected one.** A rejected ADR binds
  nothing either, and `docs/adr-refs` treats both alike.
- **Make no change.** The gate stays red after the take-up until a normalization.

## Sources / Prior art

- `src/rules/docs_adr_supersessions.rs` and `src/rules/docs_adr_refs.rs` as they stand at nuc
  0.16.11.
- The finding `docs/adr-supersessions:clause` on `docs/adr/OPS-template-findings-are-read.md`,
  from `nuc gate` on nuc 0.16.11 in the take-up of v0.19.0.
- API-adrs-moved-whole-stay-named, a narrowing of a rule of the record for the same take-up.

## Consequences

- Positive: the take-up of v0.19.0 passes the rule with the old text unchanged.
- Positive: a later removal of a `NUC-` clause fails only ADRs in force that name it.
- Positive: every derived tree keeps its findings or loses one on a field of an ADR not in force.
- Negative / trade-offs: a superseded ADR may name a clause the record no longer has. A reader
  meets it as history, and the successor names the clause in force.
- Follow-ups: the release notes of nuc 0.16.12 name this ADR and `docs/adr-supersessions`, as
  clause 4 of DEV-checks-change-here-against-copies asks.
- Follow-ups: the Enforcement of NUC-base-is-fixed says the rule holds existing `Extends:` and
  `Narrows:` clauses, with no word on the status. It names the duty of fields that bind. A
  superseded or rejected ADR binds nothing, so this is no disagreement under clause 3 of
  DEV-checks-change-here-against-copies.

## Enforcement

The cases of `docs/adr-supersessions` in `tests/check.rs` must cite this ADR with
`Verifies: API-inactive-adr-fields-unread`. They check:

- that a tree passes whose superseded ADR has an `Extends:` field naming a clause the base lacks;
- that the same holds for a `Narrows:` field and for a rejected ADR;
- that the same field in an accepted ADR fails `clause` as before;
- that a field naming no clause fails `field` in an ADR in force and passes in a superseded one;
- that a superseded ADR whose status also holds `🟡` passes;
- that the `decides` of `docs/adr-supersessions` names this ADR;
- that `nuc explain docs/adr-supersessions` names the skip.

The copied tables and the contract fixtures hold that no other finding moves (Q-6).
