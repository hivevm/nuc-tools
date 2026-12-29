# API-tests-kept-reads-every-ignore: `nuc sense tests-kept` reports a Rust test skipped with a reason or under `cfg_attr`

- **Status:** 🟢 accepted
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the sensor `tests-kept` of `nuc sense` on a tree held to the list `nuc` carries, its marker for `rs`, and its tests

## Context

`nuc sense tests-kept` lists the skip markers a change adds, so that a review sees a test the suite
lost. Its marker for `rs` was ported from the table of the template's sensor script of release
v0.14.5, and matched the bare `#[ignore]` alone. Two forms skip a test as well and passed
unreported (nuc-tools#219):

- `#[ignore = "<reason>"]`, the form the Rust reference documents, which Clippy's
  `ignore_without_reason` asks for;
- `#[cfg_attr(<predicate>, ignore)]`, which skips a test on some targets, with or without a reason.

A project that follows Clippy writes the first form for every skip. The sensor then reported none
of them. No template release from the floor v0.16.0 on ships bash (API-floor-at-v0-16-0). A change
of what a sensor reports is this repository's to make (DEV-checks-change-here-against-copies §2).

## Decision

We will have `nuc sense tests-kept` report, on a tree held to the list `nuc` carries, every
attribute that skips a Rust test.

1. **The sensor and the releases.** The sensor is `tests-kept`. The change decides every tree
   `nuc` decides, each held to the list `nuc` carries.
2. **The forms.** The marker for `rs` matches an added line that holds any of these:
   - `#[ignore]`;
   - `#[ignore = "<reason>"]`, whatever the reason;
   - `#[cfg_attr(<predicate>, ignore)]` and `#[cfg_attr(<predicate>, ignore = "<reason>")]`.
3. **The report.** A line found by a new form is reported as a line of the bare form is, in the
   same report.
4. **Releases with bash.** A tree of a release up to v0.14.5 was reported byte for byte as its bash
   reports it. That release lies below the floor, which `nuc` refuses (API-floor-at-v0-16-0), so
   this clause decides no tree.
5. **Parity.** The change moved no row of the parity harness, which compared only the releases
   with bash. The harness is retired (TEST-copied-tables-record-the-bash), so this clause decides
   nothing more.

**Out of scope:**

- a skip of another kind, such as a test removed or a `return` at its start;
- the markers of other languages;
- the releases with bash, which their bash decides, all below the floor.

## Latitude

None.

## Alternatives considered

- **Keep the bare form alone, for parity with the last runner.** No change, but a project that
  follows Clippy has every skip unreported, and the sensor shows the review nothing.
- **Match any line that names `ignore`.** Simpler, but a comment or a string that names it would
  count as a skip.
- **Report the new forms under a heading of their own.** The review would see which form it met,
  but the report would differ in its form from the last runner's for no reader's gain.

## Sources / Prior art

- nuc-tools#219.
- The Rust Reference, *Testing attributes*, `ignore` —
  <https://doc.rust-lang.org/reference/attributes/testing.html#the-ignore-attribute>: the form
  `#[ignore = "reason"]`.
- Clippy, `ignore_without_reason` —
  <https://rust-lang.github.io/rust-clippy/master/index.html#ignore_without_reason>.
- The template's `scripts/sensor-tests-kept.sh` at v0.14.5, its MARKERS table.

## Consequences

- Positive: a review sees every skip a change adds, whatever its form.
- Negative: the report of `nuc` 0.14.0 listed lines the report of 0.13.0 did not. A sensor reports
  and fails nothing, so no tree turned red. A `--require` that reads the report could see more.
- Follow-ups: none.

## Enforcement

The tests of the sensor and of `nuc sense tests-kept` cite this ADR with
`Verifies: API-tests-kept-reads-every-ignore`:

- a change that adds `#[ignore = "timed"]` on a tree of v0.16.0 or of `unreleased` is listed;
- a change that adds `#[cfg_attr(windows, ignore)]` is listed, and so is one that adds it with a
  reason;
- a line that names `ignore` in a comment, or an attribute such as `#[ignored_helper]`, is not
  listed.
