# A test of docs/check-lists shares its directory outside the fixture across runs

Observed: on 2026-12-17, `nuc gate` failed once in the work on ticket 14 of `nuc-v0-13`. The unrun
lines sensor's instrumented test run failed
`from_v0_13_1_check_lists_does_not_decide_a_host_script_that_links_outside` of `tests/check.rs`:
`nuc check` exited 0 where the test expects 2. The test passes alone. It names its directory
outside the repository `fixture.root().with_extension("outside")`, and the fixture's name holds
the release, such as `v0.13.1`, so `with_extension` cuts the name at the release's last dot. The
directory then lacks the process id. Both releases of the test, and every test process at once,
use one directory, such as `…-v0.13.outside`. `nuc gate` runs the build check's `cargo test` and
the sensor's instrumented `cargo test` side by side. One process removes the directory while the
other's link points into it, and the dangling link resolves nowhere, so the run passes.

The fix: name the directory outside from the whole fixture path, such as by appending
`.outside` to the file name, or by a second `Fixture::new`, which holds the process id and a
counter.

Where: `tests/check.rs`,
`from_v0_13_1_check_lists_does_not_decide_a_host_script_that_links_outside`.

Drafted: 2026-12-17
