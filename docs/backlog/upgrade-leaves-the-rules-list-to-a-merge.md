# `nuc upgrade` leaves the `rules` list of `nuc.toml` to a merge by hand

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0` listed `nuc.toml`
as `upgrade/file:both` and left its `rules` list as it was, so `nuc check` on the result ran the
list of v0.14.5 until the session merged it. The list is the template's alone; the project adds
tables, not rules.

The fix, for nuc 0.14.0: write the release's `rules` list into `nuc.toml`, keeping each rule the
project added, and list the merge only where both changed the same rule.

Where: `src/upgrade.rs`.

Drafted: 2026-12-25
