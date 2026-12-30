# API-tests-kept-skips-the-plan: `nuc sense tests-kept` reads no path of the plan or the backlog as a test

- **Status:** 🟡 proposed
- **Date:** 2026-12-30
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `tests-kept` of `nuc sense`, the paths it reads as a test's, and its tests

## Context

`nuc sense tests-kept` reports the test files a change deletes or moves out of the tests. It takes a
path for a test's where a segment or the basename holds `test` or `spec`, in any case. That rule was
ported from the template's sensor script and kept on every tree `nuc` decides (nuc-tools#289).

The plan and the backlog delete files by design. A branch that lands a ticket deletes its file. A
design revision that closes a spec deletes its `spec.md` (NUC-large-work-is-planned §5). A triage
deletes the backlog entries it takes up. Every `spec.md` is then a deleted test file. So is every
ticket or entry whose name holds `test`, `latest`, `unspecified`, or `spec`. The report lands in
`nuc gate --findings`, which the review skill hands the reviewer, and each finding needs its reason
in the pull request. On hivevm/nuc#157, two of ten merged branches spent a review finding on such a
report. The template fixed its own script after v0.14.3. The port kept the rule of the release it
copied, so the fix did not reach `nuc`.

No template release from the floor v0.16.0 on ships bash (API-floor-at-v0-16-0). A change of what a
sensor reports is this repository's to make (DEV-checks-change-here-against-copies §2).

## Decision

We will have `nuc sense tests-kept` read no path under `docs/plan/` or `docs/backlog/` as a test's.

1. **The paths.** A path whose first segments are `docs/plan/` or `docs/backlog/`, read from the
   root of the repository, is no test's. A path elsewhere is read as before: `docs/adr/` stays in,
   and so does a `plan` or `backlog` directory below another one.
2. **Deletions and renames.** A deleted file under those paths is no deleted test file. A rename
   from those paths is no move out of the tests. A rename of a test file into those paths is a move
   out of the tests, reported as any other such move is.
3. **The markers.** The skip and focus markers on added lines are read as before.
4. **The releases.** The change decides every tree `nuc` decides, each held to the list `nuc`
   carries.

**Out of scope:**

- a plan or a backlog kept elsewhere, such as in the host's issues, where the change does nothing;
- a key of `nuc.toml` that names other paths;
- the rule of `test` and `spec` in a path elsewhere.

## Latitude

None.

## Alternatives considered

- **Leave out the names of a plan alone, `spec.md` and the tickets' files.** The backlog entries
  would still be reported, and a triage deletes them by design too.
- **A key of `nuc.toml` that names the paths.** A project could move its plan. But the paths are
  those the template's mechanics fix (NUC-large-work-is-planned), and a key is one more interface no
  project asked for.
- **Read a path as a test's only by its basename.** It would also stop the reports of a test
  directory, such as `tests/`, whose files hold neither word.
- **Keep the rule of the port.** Every ticket and spec a branch lands would cost the review a
  finding, as it did on hivevm/nuc#157.

## Sources / Prior art

- nuc-tools#289.
- hivevm/nuc#157, closed 2026-12-24: the template's fix of its sensor script.
- hivevm/scout, its copy of the bash sensor, cut at the root alone with `docs/adr/` kept in.

## Consequences

- Positive: a branch that lands a ticket or closes a spec, and a triage of the backlog, give the
  review no false finding.
- Negative: a test file a project keeps under `docs/plan/` or `docs/backlog/` goes unreported when a
  change deletes it. Neither path holds code by the template's mechanics. The report of the release
  that carries the change lists fewer lines than the one before. A sensor fails nothing, so no tree
  turns red.
- Follow-ups: none.

## Enforcement

The tests of the sensor cite this ADR with `Verifies: API-tests-kept-skips-the-plan`:

- a change that deletes `docs/plan/s/spec.md`, a ticket with `test` in its slug, and a backlog entry
  with `spec` in its name is reported with no finding;
- a change that deletes `tests/a.rs` or `docs/adr/test-x.md` still gives a finding;
- a rename of `tests/a.rs` to `docs/plan/a.rs` is reported as a move out of the tests.
