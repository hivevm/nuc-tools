# API-sensor-tests-cite-checks-adr: `traceability/sensor-tests` asks the self-test of a sensor to cite `NUC-checks-run-by-nuc` on every tree

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/sensor-tests` on a tree held to the list `nuc` carries, the ADR it asks a sensor's self-test to cite, its reasons and `nuc explain` text, and the cases of `tests/tables.cases` it moves

## Context

`traceability/sensor-tests` holds each `scripts/sensor-<name>.sh` to its self-test
`scripts/test-sensor-<name>.sh`, and that self-test to a `Verifies:` marker that cites the ADR that
decides the checks. A tree with a sensor and without that ADR fails once, with the reason `adr`.

Up to template release v0.15.0 that ADR was the template's ADR that kept the checks in bash, here
*the bash ADR*. Template release v0.16.0 superseded it by `NUC-checks-run-by-nuc`, whose clause 4
says: "The self-test of a sensor script must cite this ADR." On a tree of v0.16.0, a marker that
cites the old ADR fails `docs/adr-refs` and `traceability/citations` with `inactive`. A marker that
cited the successor alone failed this rule with `uncited`. No marker passed all three
(nuc-tools#229, point 1). A derived project's way out was to rename its sensors, so that this rule
no longer read them, and to declare them as checks. That lost what the rule holds.

`nuc` decides the template releases from the floor v0.16.0 on (API-floor-at-v0-16-0). The base of
every such release carries `NUC-checks-run-by-nuc`, and `docs/base-blobs` fails an edited base. So
the rule asks `NUC-checks-run-by-nuc` on every tree, and asks the bash ADR on none.

Template release v0.17.0 deletes the file of the bash ADR. From then on, `docs/adr-refs` fails each
mention of its identifier as `unmatched`, and `docs/links` each link to its file. This ADR names
the bash ADR as what `nuc` reads or refuses, not as a rule it relies on. So it names that ADR by
topic, and not by its identifier. A move of the mentions to `NUC-checks-run-by-nuc` by the map of
v0.17.0 would make its sentences false.

## Decision

We will have `traceability/sensor-tests` ask the self-test of a sensor to cite
`NUC-checks-run-by-nuc`.

1. **The rule and the releases.** The rule is `traceability/sensor-tests`. The change decides
   every tree `nuc` decides.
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
   `check-traceability` whose tree has the bash ADR in force, or that expects a citation of it,
   moves. Each such case is listed in `tests/tables.cases` as decided by this ADR, with its cause.
   This changes a check of a release without bash, as DEV-checks-change-here-against-copies §2 asks
   to name.

**Out of scope:**

- which files are sensors, and where their self-tests lie, which stay as they are;
- the citations a marker may hold, which `traceability/citations` and `docs/adr-refs` decide.

## Latitude

None.

## Alternatives considered

- **Ask by the tree's record** — what this rule first decided, for template release v0.15.0 on. It
  asked `NUC-checks-run-by-nuc` where the tree's bash ADR read superseded by it, or was absent
  while the successor was a file, and the bash ADR otherwise. But no tree `nuc` decides from the
  floor v0.16.0 on has the bash ADR in force. The branch decided no tree and kept code alive for
  none, so the rule came to ask `NUC-checks-run-by-nuc` on every tree.
- **Name the bash ADR by its identifier** — the next form of this decision. But template release
  v0.17.0 deletes its file, and `docs/adr-refs` and `docs/links` then fail each mention. The
  maintainer decided on 2026-12-28 to restate it with the bash ADR named by topic.
- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But this ADR names the bash ADR as what `nuc` reads, and the moved text would say what
  `nuc` does not do.
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **Read the release line, not the record.** The release says which ADRs the template shipped, but
  the record says which one is in force. Since the floor, either way gives the same ADR on every
  tree.
- **Accept either ADR on every tree.** Simpler, but a self-test that cites the old ADR then passes
  this rule and fails two others.
- **Ask both ADRs.** A marker that names both fails `traceability/citations` on the superseded one,
  so no tree could pass.
- **Leave it, and let projects rename their sensors.** No change here, but a rule that every
  project with a sensor works around holds nothing.

## Sources / Prior art

- nuc-tools#229, point 1, with the spike on hivevm/nuc `main` at 44ee8c6 and its table of findings.
- `NUC-checks-run-by-nuc §4` of template release v0.16.0, read at its tag.
- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- The maintainer's decision of 2026-12-26 on the floor at v0.16.0.
- `src/rules/traceability_sensor_tests.rs` as it stood on 2026-12-26.

## Consequences

- Positive: a project keeps its sensors under their names, held to a self-test that cites the ADR
  in force (Q-1).
- Positive: one ADR is asked on every tree, and the rule reads no record to choose it.
- Negative: a tree whose base lacks `NUC-checks-run-by-nuc`, with a sensor, fails with `adr`. Such
  a base is edited, and `docs/base-blobs` fails it too.
- Negative: a project that keeps a marker citing the bash ADR alone turns red, with `uncited`. The
  release notes of `nuc` 0.15.0 and 0.16.0 name this rule.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-sensor-tests-cite-checks-adr`:

- a tree with a self-test that cites `NUC-checks-run-by-nuc`: the rule passes;
- a tree with a self-test that cites the bash ADR alone: the rule fails with `uncited`,
  naming `NUC-checks-run-by-nuc`;
- a tree where the bash ADR is in force and `NUC-checks-run-by-nuc` is a file: the rule
  still asks `NUC-checks-run-by-nuc`;
- a tree with a sensor and without `docs/adr/NUC-checks-run-by-nuc.md`: the rule fails once with
  `adr`.
