# `nuc sense tests-kept` misses an `#[ignore]` with a reason and one inside `cfg_attr`

Observed: on 2026-12-25, filed by a derived project as
[nuc-tools#219](https://github.com/hivevm/nuc-tools/issues/219). The marker for `rs`, ported from
the template's `scripts/sensor-tests-kept.sh` of v0.14.5, matches the bare `#[ignore]` alone. Two
forms that skip a test pass unreported: `#[ignore = "reason"]`, which Clippy's
`ignore_without_reason` asks for, and `#[cfg_attr(<predicate>, ignore)]`.

The fix, for nuc 0.14.0: match both forms in the `rs` marker, with a fixture for each, or record in
an ADR that only the bare form is reported, for parity with the last runner.

Where: `src/sense/tests_kept.rs`.

Drafted: 2026-12-25
