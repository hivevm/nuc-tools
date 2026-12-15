# The template's hooks self-test does not fit the shims that run `nuc gate`

Observed: on 2026-12-15, ticket 10 of `docs/plan/nuc-gate` switched this repository's hooks to the
shims of `nuc` v0.3.0. Then 15 of 94 cases of `scripts/test-git-hooks.sh` failed, the template's
self-test of v0.12.3, and with them one case of `scripts/test-normalize-remap.sh`. Its fixtures stub
`scripts/check-all.sh` without `run` lines, which `nuc gate` refuses. Two cases look for `--changed`
in the stub's arguments, which `nuc gate` passes to no script.

The maintainer had this repository's copy adapted. Its fixtures write a runner with `run` lines,
and the two cases assert what changed mode skips and runs. The file no longer matches its blob in
`scripts/template.blobs`, so `scripts/check-comment-width.sh` holds it like a file of the project.

The fix: a template release ships a hooks self-test for the shims of `nuc gate`. The draft of a
finding is under `.scratch/template-findings/hooks-self-test-for-gate-shims.md` (not sent; the
next design revision marks it drafted). At the take-up of that release, this repository's copy
goes back to the template's.

Where: `scripts/test-git-hooks.sh`.

Drafted: 2026-12-15
