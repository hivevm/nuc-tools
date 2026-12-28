# API-sensor-tests-cite-checks-adr: From template release v0.16.0, `traceability/sensor-tests` asks the self-test of a sensor to cite `NUC-checks-run-by-nuc` on every tree

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/sensor-tests` on a tree held to the list `nuc` carries, the ADR it asks a sensor's self-test to cite, its reasons and `nuc explain` text, and the cases of `tests/tables.cases` it moves
- **Supersedes:** [API-sensor-tests-cite-one-adr](API-sensor-tests-cite-one-adr.md)

## Context

This ADR carries the decision of API-sensor-tests-cite-one-adr over word for word, with one change.
It names the template's ADR that kept the checks in bash by topic, as *the bash ADR*, and not by its
identifier. Template release v0.16.0 superseded that ADR by `NUC-checks-run-by-nuc`, and v0.17.0
deletes its file. From then on, `docs/adr-refs` fails each mention of its identifier as `unmatched`,
and `docs/links` each link to its file. Neither reads a superseded ADR.

API-sensor-tests-cite-one-adr names the bash ADR as what `nuc` reads or writes, not as a rule it
relies on. A move of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would make its
sentences false. The clauses keep their numbers, so a citation of a clause of
API-sensor-tests-cite-one-adr moves to the same clause here. Where API-sensor-tests-cite-one-adr
named an ADR this change supersedes, this ADR names its successor.

The maintainer decided on 2026-12-28 that the ADRs of this repository that name the bash ADR so are
superseded, not reworded in place (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-sensor-tests-cite-one-adr, as it stood, but for the
bash ADR named by topic.

This ADR carries the decision of API-sensor-tests-cite-successor, with one change.
API-sensor-tests-cite-successor has the rule ask the ADR that decides the checks in the tree's own
record: `NUC-checks-run-by-nuc` where the tree's bash ADR reads superseded by it, or is
absent while the successor is a file, and the bash ADR otherwise. A tree of v0.15.0 has
only the bash ADR in its record.

From `nuc` 0.16.0, `nuc` decides the template releases from v0.16.0 on
(API-floor-at-v0-16-0). The base of every such release carries `NUC-checks-run-by-nuc`, and
`docs/base-blobs` fails an edited base. So the rule asks `NUC-checks-run-by-nuc` on every tree, and
asks the bash ADR on none. Clauses 1 to 5 change, and the clause on the parity harness goes
with the harness (TEST-copied-tables-record-the-bash).

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-sensor-tests-cite-successor, as it stood.

`traceability/sensor-tests` holds each `scripts/sensor-<name>.sh` to its self-test
`scripts/test-sensor-<name>.sh`, and that self-test to a `Verifies:` marker that cites
the bash ADR, the ADR that decides the checks. A tree with a sensor and without that ADR
fails once, with the reason `adr`.

Template release v0.16.0 supersedes the bash ADR by `NUC-checks-run-by-nuc`. Its clause 4
says: "The self-test of a sensor script must cite this ADR." On a tree of v0.16.0, the marker that
cites the old ADR fails `docs/adr-refs` and `traceability/citations` with `inactive`. A marker that
cites the successor alone fails this rule with `uncited`. No marker passes all three (nuc-tools#229,
point 1).

## Decision

We will have `traceability/sensor-tests` ask the self-test of a sensor to cite
`NUC-checks-run-by-nuc`.

1. **The rule and the first release.** The rule is `traceability/sensor-tests`. The change decides
   from template release v0.16.0 on, on every tree `nuc` decides.
2. **The ADR asked.** The ADR asked is `NUC-checks-run-by-nuc`, whatever the tree's record holds of
   the bash ADR, the template's ADR that kept the checks in bash, which `NUC-checks-run-by-nuc`
   supersedes.
3. **What passes.** A self-test passes where a marker of it cites `NUC-checks-run-by-nuc`,
   whichever else it cites. A self-test that cites another ADR alone fails with `uncited`, and its
   message names `NUC-checks-run-by-nuc`.
4. **The tree without it.** A tree with a sensor and without `docs/adr/NUC-checks-run-by-nuc.md`
   fails once with `adr`. The message names that ADR.
5. **The text.** The rule's `nuc explain` text names `NUC-checks-run-by-nuc` as the ADR asked.
6. **The copied tables.** Each case of `traceability/sensor-tests` in the copy
   `check-traceability` whose tree has the bash ADR in force, or that expects a citation of
   it, moves. Each such case is listed in `tests/tables.cases` as decided by this ADR, with its
   cause. This changes a check of a release without bash, as
   DEV-checks-change-here-against-copies §2 asks to name.

**Out of scope:**

- which files are sensors, and where their self-tests lie, which stay as they are;
- the citations a marker may hold, which `traceability/citations` and `docs/adr-refs` decide.

## Latitude

None.

## Alternatives considered

- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But API-sensor-tests-cite-one-adr names the bash ADR as what `nuc` reads, and the moved
  text would say what `nuc` does not do.
- **Reword API-sensor-tests-cite-one-adr in place** — no new identifier, and no marker moves. But a
  decision in force of this repository changes only by a supersession
  (NUC-decisions-are-proposed-then-accepted §6).
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **Keep asking by the tree's record** — what API-sensor-tests-cite-successor decided. But no tree
  `nuc` decides has the bash ADR in force, so the branch decides no tree and keeps code
  alive for none.
- **Accept either ADR on every tree.** Simpler, but a self-test that cites the old ADR then passes
  this rule and fails two others.
- **Ask both ADRs.** A marker that names both fails `traceability/citations` on the superseded one,
  so no tree could pass.
- **Leave it, and let projects rename their sensors.** No change here, but a rule that every
  project with a sensor works around holds nothing.

## Sources / Prior art

- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- API-sensor-tests-cite-successor and nuc-tools#229, point 1.
- `NUC-checks-run-by-nuc §4` of template release v0.16.0, read at its tag.
- The maintainer's decision of 2026-12-26 on the floor at v0.16.0.

## Consequences

- Positive: one ADR is asked on every tree, and the rule reads no record to choose it.
- Negative: a tree whose base lacks `NUC-checks-run-by-nuc`, with a sensor, fails with `adr`. Such
  a base is edited, and `docs/base-blobs` fails it too.
- Negative: a project that keeps a marker citing the bash ADR alone turns red, with
  `uncited`, as it did under 0.15.0. The release notes of 0.16.0 name this ADR and the rule.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-sensor-tests-cite-checks-adr`:

- a tree with a self-test that cites `NUC-checks-run-by-nuc`: the rule passes;
- a tree with a self-test that cites the bash ADR alone: the rule fails with `uncited`,
  naming `NUC-checks-run-by-nuc`;
- a tree where the bash ADR is in force and `NUC-checks-run-by-nuc` is a file: the rule
  still asks `NUC-checks-run-by-nuc`;
- a tree with a sensor and without `docs/adr/NUC-checks-run-by-nuc.md`: the rule fails once with
  `adr`.
