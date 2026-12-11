# A stand-in script a test writes and runs at once may be busy

Observed: on 2026-12-11, in the instrumented run of `scripts/sensor-unrun-lines.sh` within
`scripts/check-all.sh`, the test
`stand_in::a_git_without_no_lazy_fetch_runs_only_where_no_object_is_fetched_lazily` of
`tests/git_cli.rs` failed once. `nuc` could not run the stand-in `git` the test had just written:
`Text file busy (os error 26)`. Run again alone, the sensor passed.

The cause, as far as known: the test writes the stand-in with `fs::write` and runs it at once.
Another test of the same binary may fork a child in that moment. The child holds the file open for
writing until it runs its own program, and Linux refuses to run a file open for writing
(`ETXTBSY`). The flag that closes the file on exec does not help between the fork and the exec.

The fix: write each stand-in so that no thread of the test binary holds it open for writing while
another forks. For example, have a child process write it, or write it under another name and
rename it into place once every handle is closed. Then check the other stand-ins of
`tests/git_cli.rs` (`recording_stand_in`, `stand_in`) and of the other test files for the same
pattern.

Where: `tests/git_cli.rs` (the stand-ins of `mod stand_in`), and any test that writes a script
and runs it.
