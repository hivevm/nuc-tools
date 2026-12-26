# The notes of v0.15.0 name the libraries to copy by a list a project cannot check

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. The release notes name `check.sh`,
`git.sh`, and `adr.sh` as the libraries a project keeps a copy of, and `host.sh` and `helpers.sh`
beside them. nuc-tools needed `check.sh` and `git.sh` alone. Nothing told the session which of
them its own scripts source; it found them by the gate's failures.

The fix, for nuc 0.14.0: `nuc upgrade` names each library an own script sources, as the entry on
the libraries it deletes asks; the notes then point to that output.

Where: `src/upgrade.rs`.

Drafted: 2026-12-25
