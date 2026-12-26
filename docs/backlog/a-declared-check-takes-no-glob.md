# A `[[check]]` table takes no glob, so a lint over the own scripts needs a script

Observed: on 2026-12-25, in ticket 02 of `take-up-v0-15-0`. The release notes of v0.15.0 ask for a
`[[check]]` table that runs ShellCheck on the project's own scripts. A `run` takes a program and its
arguments, with no shell and no glob, so a table lists the files and drifts as they change. The
project wrote `scripts/check-own-shell.sh`, which lists them by `git ls-files`.

The fix, for nuc 0.14.0: decide with the human whether a table may name a pathspec that `nuc gate`
expands by git, or whether a script stays the way.

Where: `src/config.rs`, `src/gate.rs`.

Drafted: 2026-12-25
