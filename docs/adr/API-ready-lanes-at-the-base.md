# API-ready-lanes-at-the-base: `nuc branch ready` refuses a hand-off without its `Lane:` trailer, or with a lane below the one the paths of the branch call for by `[lanes]` of `nuc.toml`, on a tree whose record holds the template's ADR of the lanes, and reads the table and the ADR at the merge base

- **Status:** 🟡 proposed
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the check of the lane in `nuc branch ready`, its source in `src/branch/ready.rs`, how it reads the table `[lanes]` of `nuc.toml` and the template's ADR of the lanes at the merge base, and the paths of the branch, its message and its key, and its tests
- **Supersedes:** [API-ready-checks-the-lane](API-ready-checks-the-lane.md)

## Context

This ADR carries the decision of API-ready-checks-the-lane over word for word, with one change.
Clauses 1 and 4 read the table `[lanes]` and the template's ADR of the lanes at the merge base of
the branch with `origin/main`, not at the branch's head and in its working tree.

The review of tickets 09, 10, 14, and 15 of the plan of `nuc` 0.16.0 found the gap
(hivevm/nuc-tools#249, the first doubt of its hand-off). The check read the ADR's status from the
head of the branch and the table from the `nuc.toml` of the working tree. A branch that touches a
risky path could therefore lower its own lane:

- it removes the path from `risky`, or moves it into `routine`, in the same branch;
- or it flips the template's ADR to proposed, or deletes it, and the check is off.

Either way the hand-off names `routine`, and `ready` lets it through. Clause 2 of the template's
`NUC-changes-take-three-lanes` forbids such a lowering. Review still sees the change of the table,
but the check exists so that no one has to. At the merge base, the table and the ADR are those
`main` holds, which the branch cannot change. The maintainer decided on 2026-12-27 to close the gap
in `nuc` 0.16.0, before its release.

The rest of this section is the context of API-ready-checks-the-lane, as it stood.

The template's `NUC-changes-take-three-lanes`, accepted on 2026-12-27 at its main, routes each
change into one of three lanes, which the hand-off names in a trailer `Lane:` (clause 1):

- `routine`: the change touches only the routine paths under `[lanes]` in `nuc.toml`, or only the
  `Template release` line of the README;
- `risky`: the change touches a risky path under `[lanes]`;
- `normal`: every other change.

Nobody may lower a lane below its paths (clause 2). Its clause 5 asks `nuc branch ready` to refuse a
hand-off without its lane, or with a lane below its paths. Its Enforcement names the release of
`nuc` that hivevm/nuc-tools#240 plans as 0.16.0, and template release v0.18.0 is the first that asks
for it. The raising of a lane for concurrency or security, the design note, and the round limit
stay with the review and the human.

The template names the table but not its form. Clause 12 of API-command-line-and-claim-exits reads
it: the keys `routine` and `risky`, each an array of git pathspecs. As for the sections of the
hand-off, `nuc` 0.16.0 cannot tell v0.18.0 from v0.17.0 by the release, and a tree's record can
(API-ready-checks-handoff-sections).

This refusal is no script's, so `ready` stops where the script would rebase. Clause 11 of
API-command-line-and-claim-exits names it as one of the two places where `ready` leaves the bash,
and its clause 8 gives it its exit and its key. The maintainer decided on 2026-12-27 that the
refusal exits 2 and ends in a key, as every refusal of `nuc`'s own does.

## Decision

We will have `nuc branch ready` refuse a hand-off without its lane, or with a lane below the one its
paths call for. It does so on a tree whose record holds `NUC-changes-take-three-lanes` with the
status 🟢 at the merge base, and it reads the paths by the table `[lanes]` there.

1. **When.** The merge base is that of the branch's head with `origin/main`, as clause 3 names it.
   The check runs where `docs/adr/NUC-changes-take-three-lanes.md` exists at the merge base. Its
   `Status:` line there must name it accepted (🟢). A proposed, rejected, or superseded status
   leaves the check off, and so does a missing file. What the branch does to the file changes
   nothing. Elsewhere `nuc branch ready` reads no lane.
2. **The lane named.** The hand-off commit carries exactly one trailer `Lane:`, as git reads its
   trailers, whose value is `routine`, `normal`, or `risky`. None, two, or another value is refused.
3. **The paths.** The paths of the branch are those its commits change since its merge base with
   `origin/main`, as `git diff --name-only --no-renames <merge base> HEAD` lists them. So a rename
   counts with both of its paths.
4. **The lane its paths call for.** The pathspecs are those of the table `[lanes]` of the
   `nuc.toml` at the merge base, read as clause 12 of API-command-line-and-claim-exits reads the
   table. A merge base without `nuc.toml`, or whose `nuc.toml` has no such table, names no paths.
   What the branch does to the table changes nothing.
   - `risky` where a path matches the pathspecs of `risky` taken together, as
     `git diff --name-only --no-renames <merge base> HEAD -- <pathspecs>` lists it;
   - else `routine` where that command with the pathspecs of `routine` lists every path. It is
     `routine` also where the only path is `README.md` and the only lines its diff adds or removes
     start with `- **Template release:** `, the form `nuc` reads the release from;
   - else `normal`.

   An empty branch calls for `routine`. A key of `[lanes]` without paths matches no path. A
   `nuc.toml` at the merge base that `nuc` cannot read refuses as clause 7 says, and the line names
   the merge base.
5. **The order.** `routine` is below `normal`, and `normal` below `risky`. A lane named at or above
   the one the paths call for passes. A lane raised by the review passes, since clause 2 of the
   template's ADR lets a change go up.
6. **Where in the run.** The check comes after the check of the sections and before the rebase. A
   branch it refuses is left as it was.
7. **The refusal.** It exits 2, with an empty standard output, as clause 8 of
   API-command-line-and-claim-exits decides for a refusal of `nuc`'s own during the run. Its line
   on the standard error opens with `nuc:` and ends in the key `[branch/ready:lane]`. For a lane
   below its paths, it names the lane named, the lane called for, and one path that calls for it.

**Out of scope:**

- the raising of a lane for concurrency, the order of effects, persistence, a public interface, or
  security. The review holds it (clause 2 of the template's ADR);
- the design note and the round limit (clauses 3 and 4 of the template's ADR);
- the form of the table `[lanes]`, which clause 12 of API-command-line-and-claim-exits decides;
- which paths a project names in the table, which the template's Latitude leaves to it;
- where `nuc branch ready` reads the template's ADR of the sections, which
  API-ready-checks-handoff-sections decides.

## Latitude

None.

## Alternatives considered

- **The table and the ADR at the branch's head, as API-ready-checks-the-lane read them** — the
  first form of this decision. A branch can then lower its own lane by its own change of the table
  or of the ADR, against clause 2 of the template's ADR.
- **The table at the merge base, the ADR at the head** — the ADR's file changes once per take-up,
  and the table with each new path. But a branch that flips or deletes the file still turns the
  check off, which is the same lowering.
- **The stricter of the two, the base and the head** — a branch that adds a risky path to the
  table is held to it at once. But a branch that names a new path routine is then held to the old
  table, and the stricter reading takes two tables where one says it.
- **The table at `origin/main`, not at the merge base** — what `main` holds now. A branch rebased
  later would then be judged by paths it never saw, and the merge base is the base of clause 3
  already.
- **A change of the table refused unless the lane is `risky`** — the table becomes a risky path of
  its own. But the template's Latitude leaves the paths to the project, and every change of
  `nuc.toml` would then be risky.
- **The check from a template release on** — as for the sections, `nuc` 0.16.0 cannot open such a
  gate before a release of `nuc` that knows v0.18.0.
- **The check where the ADR is in force, proposed included** — what `nuc` reads as in force
  elsewhere. A project that only proposed the template's ADR has named no lanes yet.
- **The paths since `Reviewed-base:`** — the base the review saw. A hand-off written before a
  rebase names an older base, and the branch's paths are what `main` takes.
- **The paths with git's rename detection** — one path per rename. A risky file moved to a routine
  path would then pass as routine, which clause 2 of the template forbids.
- **Each pathspec matched on its own** — simpler to say. An exclusion `:!` matches no path on its
  own, so a table with one would read otherwise than git reads it.
- **Globs of `nuc`'s own for the paths** — one pattern syntax fewer to explain to git users, but a
  second syntax beside the pathspecs of `files`.
- **A lane below its paths only warned** — no refused hand-off. The template's clause 5 asks for
  the refusal, and a warning no gate reads lets the lane fall.
- **Exit 1 and no key, as the refusal of a missing `Measures:` line** — what the script's own check
  of the hand-off does. This check is no script's. Clause 8 of the contract has every refusal of
  `nuc`'s own exit 2 and end in a key, which a caller can branch on.

## Sources / Prior art

- The template's `NUC-changes-take-three-lanes`, at its main on 2026-12-27, and the trailer `Lane:`
  of its `.agents/skills/review/after-review.md`.
- hivevm/nuc-tools#240: the template's request for v0.18.0.
- hivevm/nuc-tools#249: the hand-off of tickets 09, 10, 14, and 15, and its first doubt.
- git, *gitglossary*, *pathspec*, *git-diff* `--no-renames`, *git-merge-base*, *git-show*
  `<rev>:<path>`, and *git-interpret-trailers*.
- `src/placement.rs`: the form of the README's `Template release` line `nuc` reads.

## Consequences

- Positive: a change that touches a risky path cannot reach `main` named routine, and a hand-off
  names its lane before it reaches `main`. A branch cannot lower its lane by its own change of the
  table or of the ADR.
- Negative: a branch that names its paths under `[lanes]` for the first time, or takes up the
  template's ADR, is judged by the table and the record `main` held before it. Its own lane then
  reads as without the check, or by the older table, until it reaches `main`.
- Negative: a project that takes up the template's ADR before it names its paths under `[lanes]`
  calls every change but a README release line normal, and a routine hand-off is refused.
- Negative: a normalization of the template that folds or renames the ADR turns the check off, until
  a release of `nuc` that knows that release gates it by the release. The template's backlog plans
  such a fold of its review ADRs.
- Neutral: this repository's record holds no such ADR until it takes up v0.18.0.

## Enforcement

The branch tests of `ready` run it on fixture repositories and cite this ADR:

- on a tree whose record holds the ADR accepted, a branch that touches a risky path passes with
  `Lane: risky`. With `Lane: routine` or `Lane: normal` it exits 2, names the path, and ends in
  `[branch/ready:lane]`;
- a hand-off without a `Lane:` trailer, with two, or with `Lane: fast`, exits 2 with that key;
- a branch that renames a risky file to a routine path, with `Lane: routine`, exits 2;
- a branch that deletes a risky file, with `Lane: routine`, exits 2;
- a branch that touches only routine paths passes with `Lane: routine`, and so does a branch that
  changes only the line `- **Template release:** …` of the README;
- a branch that changes another line of the README with `Lane: routine` exits 2;
- a branch that touches a risky path and removes it from `risky` in the same branch, with
  `Lane: routine`, exits 2;
- a branch that touches a risky path and flips the ADR to proposed, or deletes it, with
  `Lane: routine`, exits 2;
- a branch whose merge base has no table `[lanes]` and that adds one, with `Lane: normal`, passes
  by the empty table of the base;
- on a tree whose merge base lacks the ADR's file, or holds the ADR proposed, a hand-off without a
  `Lane:` trailer passes as before.
