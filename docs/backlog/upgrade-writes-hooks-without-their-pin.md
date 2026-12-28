# `nuc upgrade` writes the hooks but not their pin

Observed: on 2026-12-28, in ticket 13 of `nuc-0-16-0`. `nuc upgrade v0.17.0` listed
`.githooks/nuc.blobs` as `upgrade/file:both` beside the five hooks, though the pin follows from the
hooks it writes: their release, their blobs, and the `hook/` rules of that release. The session
wrote the list by hand, or `hooks/pin` fails. The spec of nuc-0-16-0 left it out of scope.

The fix: write `.githooks/nuc.blobs` with the hooks `nuc upgrade` writes, from the row of
`src/pin.rs` for their release, and list it only where the project changed a hook.

Where: `src/upgrade.rs`, `src/pin.rs`.
