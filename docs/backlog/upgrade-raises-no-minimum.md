# `nuc upgrade` does not raise the `minimum` of `nuc.toml`

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0` left the
`minimum` of `nuc.toml` at 0.11.0, the project's, though the list of v0.15.0 needs nuc 0.12.0 and
the key `not_gates` 0.13.0. The session raised it by hand.

The fix, for nuc 0.14.0: raise the `minimum` to the oldest `nuc` that reads what the take-up writes,
and name it in the output.

Where: `src/upgrade.rs`.

Drafted: 2026-12-25
