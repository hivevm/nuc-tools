# `nuc upgrade` writes a comment past 100 columns into `nuc.toml`

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0` wrote
`# Moved by nuc upgrade` above each table it moved, and a trailing comment, "# The lines of
scripts/check-all.sh that nuc upgrade ... did not move; ...", of more than 100 columns. The
project's conventions hold comments to 100 columns; the session removed both by hand.

The fix, for nuc 0.14.0: write no comment above a moved table, and wrap the comment of the lines
left at 100 columns.

Where: `src/upgrade/across.rs`.

Drafted: 2026-12-25
