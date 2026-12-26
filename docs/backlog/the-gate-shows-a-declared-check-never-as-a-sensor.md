# `nuc gate` shows a declared check never as a sensor

Observed: on 2026-12-25, in ticket 01 of `take-up-v0-15-0`. The runner showed a sensor's line as a
report that fails nothing. A `[[check]]` table has no kind, so `nuc gate` shows the declared
`Unrun lines sensor`, which exits 0 on what it names, as a check that passed.

The fix, for nuc 0.14.0: a key of the table, such as `sensor = true`, by which `nuc gate` shows it
as a sensor, or an ADR that a declared check is always a check.

Where: `src/config.rs`, `src/gate.rs`.

Drafted: 2026-12-25
