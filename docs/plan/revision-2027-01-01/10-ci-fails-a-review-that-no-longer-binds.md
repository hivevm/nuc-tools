# Ticket: CI fails a pull request whose review no longer binds its head

## What to build

The branch of nuc 0.19.0 (#337) merged with a hand-off that no sensor reads. Its hand-off commit
381bb21c names `Reviewed-base: fe6be2c5`, the `main` of the time it was written. The branch stood
on the unmerged branch of nuc 0.16.15, and by its merge it held #334 to #336 as well, so its merge
base with `main` was d4563119. `change::find_handoff` passes over a hand-off whose base is not the
merge base. So:

- `nuc sense work-measures` reads "rounds of review unknown, tokens unknown" for #337, the branch
  with the longest time open of the day (4 h);
- `nuc sense release-notes` reads "its branch has no hand-off commit" for it, and the field *A
  derived project acts on* of the floor's raise is lost to any notes that list #337.

`nuc sense review-binding --require` exits 1 on such a branch (API-review-binding-fails-unbound).
The plan of nuc 0.16.15 chose not to declare it here, "since its hooks run the gate before each
hand-off". The hooks could not see this case: the hand-off was right when it was written, and
`main` moved under it when the branch below merged.

Declare `nuc sense review-binding --require` as a check that runs on a pull request into `main`,
and hold it to its step in `checks.yml` as `checks/declared` asks. The sensor needs the head with
the history of `main`; the job fetches the whole history already, but the checkout of a pull
request is its merge commit unless the step names the head. The session finds how the step reads
the head and the base, and whether the check runs on a push to `main`, where the merge holds no
hand-off of its own.

## Acceptance criteria

- [ ] Given a pull request whose hand-off names a `Reviewed-base` other than its merge base with
      `main`, when CI runs, then the check fails and names the hand-off commit.
- [ ] Given a pull request whose hand-off binds its head, when CI runs, then the check passes.
- [ ] Given a push to `main`, when CI runs, then the check passes or does not run, as the session
      decides and names in its hand-off.
- [ ] Given the change, when `nuc gate` runs from the repository root, then `checks/declared` and
      `.github/scripts/check-gates.sh` pass.

## Read first

- Touches: `nuc.toml`, `.github/workflows/checks.yml`, `.github/scripts/check-gates.sh`,
  `CONTRIBUTING.md`
- ADRs: API-review-binding-fails-unbound, NUC-main-only-via-pr, SEC-checks-and-gh-spawned-directly,
  SEC-gates-never-run-their-build.

## Blocked by

- None (can start immediately)

## Mode

with the human: it reverses a choice of the plan of nuc 0.16.15, and every pull request whose branch
stands on another then needs a hand-off written again after the lower one merges.
