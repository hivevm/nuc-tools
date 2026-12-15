# The template's hooks self-test does not fit the shims that run `nuc gate`

Observed: on 2026-12-15, ticket 10 of `docs/plan/nuc-gate` switched this repository's hooks to the
shims of `nuc` v0.3.0. Then 15 of 94 cases of `scripts/test-git-hooks.sh` failed, the template's
self-test of v0.12.3, and with them one case of `scripts/test-normalize-remap.sh`. Its fixtures stub
`scripts/check-all.sh` without `run` lines, which `nuc gate` refuses. Two cases look for `--changed`
in the stub's arguments, which `nuc gate` passes to no script.

The maintainer had this repository's copy adapted. Its fixtures write a runner with `run` lines,
and the two cases assert what changed mode skips and runs. The file no longer matches its blob in
`scripts/template.blobs`, so `scripts/check-comment-width.sh` holds it like a file of the project.

The fix lies with this repository, which ships those shims, not with the template, whose shims run
the runner itself. A self-test of the shims that run `nuc gate` comes from here, for this
repository and for each project that takes up the shims. The design revision of 2026-12-15 drafted
a finding for the template, and the maintainer dropped it as this repository's concern.

Where: `scripts/test-git-hooks.sh`.
