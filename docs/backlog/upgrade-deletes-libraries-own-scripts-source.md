# `nuc upgrade` deletes a library that an own script still sources

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. `nuc upgrade v0.15.0` deleted
`scripts/lib/check.sh` and `scripts/lib/git.sh` with the template's scripts, though the project's
own scripts source them. The release notes say to keep a copy; nothing in the output named the
scripts that source them, and the gate failed on each until the session restored both from v0.14.5.

The fix, for nuc 0.14.0: keep a library under `scripts/lib/` that a script the release does not
ship sources, or list each such `source` line as a step.

Where: `src/upgrade.rs`, `src/upgrade/across.rs`.

Drafted: 2026-12-25
