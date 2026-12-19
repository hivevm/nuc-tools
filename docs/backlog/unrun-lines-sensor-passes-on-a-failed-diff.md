# The unrun lines sensor reports no unrun line where the diff of the change fails

Observed: on 2026-12-19, review 1 of ticket 14 of the revision of 2026-12-17 found the fault in
`scripts/sensor-surviving-mutants.sh`, where the ticket fixed it, and the same one in
`scripts/sensor-unrun-lines.sh`. That sensor collects the lines a change adds from `git diff` and
`git ls-files` in one pipeline into `sort`, and reads the exit status of neither. In a repository
whose `diff.renames` holds a value git does not know, `git diff` ends with a fatal error. The
sensor then prints git's error, says "the change adds no line under src/, so no suite runs", and
exits 0, though the change adds a line. With `--lcov` it says that no added line is unrun. A missing
object would read the same way. A write of the list that fails, as on a full volume, is not
checked either.

`scripts/check-all.sh` and the `sensors` job run this sensor, so the run passes on a change nothing
decided, which Q-1 of `docs/SPECIFICATION.md` forbids.

The fix: end with exit 2 and the cause where the diff, the list of the files git does not track yet,
or the write of either fails, as `print_change` of `scripts/sensor-surviving-mutants.sh` does, with
a case of the self-test for each.

Where: `scripts/sensor-unrun-lines.sh`, the lines that write `$tmp/added`, and
`scripts/test-sensor-unrun-lines.sh`.

Drafted: 2026-12-19
