# API-sensor-tests-cite-successor: From template release v0.15.0, `traceability/sensor-tests` asks the self-test of a sensor to cite `NUC-checks-run-by-nuc` where the tree's NUC-checks-are-bash reads superseded by it

- **Status:** ⚪ superseded by API-sensor-tests-cite-one-adr
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rule `traceability/sensor-tests` on a tree held to the list `nuc` carries, the ADR it asks a sensor's self-test to cite, its reasons and `nuc explain` text, and the cases of `tests/tables.cases` it moves

## Context

`traceability/sensor-tests` holds each `scripts/sensor-<name>.sh` to its self-test
`scripts/test-sensor-<name>.sh`, and that self-test to a `Verifies:` marker that cites
NUC-checks-are-bash, the ADR that decides the checks. A tree with a sensor and without that ADR
fails once, with the reason `adr`.

Template release v0.16.0 supersedes NUC-checks-are-bash by `NUC-checks-run-by-nuc`. Its clause 4
says: "The self-test of a sensor script must cite this ADR." On a tree of v0.16.0, the marker that
cites the old ADR fails `docs/adr-refs` and `traceability/citations` with `inactive`. A marker that
cites the successor alone fails this rule with `uncited`. No marker passes all three (nuc-tools#229,
point 1). A derived project's way out was to rename its sensors, so that this rule no longer reads
them, and to declare them as checks. That loses what the rule holds.

From v0.15.0, the template ships no bash, and a change of what a check decides there is this
repository's to make (DEV-checks-change-here-after-bash §2).

## Decision

We will have `traceability/sensor-tests` ask the self-test of a sensor to cite the ADR that decides
the checks in the tree's own record.

1. **The rule and the first release.** The rule is `traceability/sensor-tests`. The change decides
   from template release v0.15.0 on, on every tree `nuc` decides.
2. **The ADR asked.** The ADR that decides the checks is `NUC-checks-run-by-nuc` where the tree's
   `docs/adr/NUC-checks-are-bash.md` reads superseded by it, or is absent while
   `docs/adr/NUC-checks-run-by-nuc.md` is a file. It is NUC-checks-are-bash otherwise.
3. **What passes.** A self-test passes where a marker of it cites the ADR asked, whichever else it
   cites. A self-test that cites only the other one fails with `uncited`, and its message names the
   ADR asked.
4. **The tree without it.** A tree with a sensor and without the file of the ADR asked fails once
   with `adr`, as today. The message names the ADR asked.
5. **The text.** The rule's `nuc explain` text names both ADRs and when each is asked.
6. **Parity.** The change moves no row of the parity harness. On the tree of the last runner of
   v0.15.0, NUC-checks-are-bash is in force, so the rule decides as before. Each case of
   `tests/tables.cases` that the change moves is listed as decided by this ADR, with its cause.

**Out of scope:**

- which files are sensors, and where their self-tests lie, which stay as they are;
- the citations a marker may hold, which `traceability/citations` and `docs/adr-refs` decide.

## Latitude

None.

## Alternatives considered

- **Accept either ADR on every tree.** Simpler, but a tree of v0.16.0 whose self-test cites the old
  ADR then passes this rule and fails two others, and a tree of v0.15.0 could cite an ADR it does
  not have.
- **Ask both ADRs on a tree of v0.16.0.** A marker that names both fails `traceability/citations`
  on the superseded one, so no tree could pass.
- **Read the release line, not the record.** The release says which ADRs the template shipped, but
  the record says which one is in force. A project that took up v0.16.0 by hand, or a later
  release that `nuc` places at v0.16.0, carries the record; the record is what the citation rules
  read too.
- **Leave it, and let projects rename their sensors.** No change here, but a rule that every
  project with a sensor works around holds nothing.

## Sources / Prior art

- nuc-tools#229, point 1, with the spike on hivevm/nuc `main` at 44ee8c6 and its table of findings.
- `NUC-checks-run-by-nuc §4` of template release v0.16.0, read at its tag.
- `src/rules/traceability_sensor_tests.rs` as it stands on 2026-12-26.

## Consequences

- Positive: a project on v0.16.0 keeps its sensors under their names, held to a self-test that
  cites the ADR in force (Q-1).
- Negative: a project that took up v0.16.0 and keeps a marker citing the old ADR alone turns red
  under 0.15.0, with `uncited`. The release notes of 0.15.0 name this ADR and the rule
  (DEV-checks-change-here-after-bash §4).

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-sensor-tests-cite-successor`:

- a tree whose NUC-checks-are-bash reads superseded by `NUC-checks-run-by-nuc`, with a self-test
  that cites the successor: the rule passes;
- the same tree with a self-test that cites the old ADR alone: the rule fails with `uncited`, naming
  the successor;
- a tree where NUC-checks-are-bash is in force: the rule decides as before;
- a tree with a sensor and neither ADR file: the rule fails once with `adr`.
