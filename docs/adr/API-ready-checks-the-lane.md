# API-ready-checks-the-lane: `nuc branch ready` refuses a hand-off without its `Lane:` trailer, or with a lane below the one the paths of the branch call for by `[lanes]` of `nuc.toml`, on a tree whose record holds the template's ADR of the lanes

- **Status:** 🟡 proposed
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the check of the lane in `nuc branch ready`, its source in `src/branch/ready.rs`, how it reads the table `[lanes]` of `nuc.toml` and the paths of the branch, its message, and its tests

## Context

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

The template names the table but not its form. Clause 10 of API-command-line-remap-and-lanes reads
it: the keys `routine` and `risky`, each an array of git pathspecs. As for the sections of the
hand-off, `nuc` 0.16.0 cannot tell v0.18.0 from v0.17.0 by the release, and a tree's record can
(API-ready-checks-handoff-sections).

## Decision

We will have `nuc branch ready` refuse a hand-off without its lane, or with a lane below the one its
paths call for. It does so on a tree whose record holds `NUC-changes-take-three-lanes` in force.

1. **When.** The check runs where `docs/adr/NUC-changes-take-three-lanes.md` of the branch's head
   exists and is in force by its `Status:` line. Elsewhere `nuc branch ready` reads no lane.
2. **The lane named.** The hand-off commit carries exactly one trailer `Lane:`, as git reads its
   trailers, whose value is `routine`, `normal`, or `risky`. None, two, or another value is refused.
3. **The paths.** The paths of the branch are those its commits change since its merge base with
   `origin/main`, as `git diff --name-only <merge base> HEAD` lists them, a rename with both of its
   paths. The pathspecs of `[lanes]` match them as git matches a pathspec.
4. **The lane its paths call for.**
   - `risky` where a path matches a pathspec of `risky`;
   - else `routine` where every path matches a pathspec of `routine`, or where the only path is
     `README.md` and every line its diff adds or removes starts with `Template release`;
   - else `normal`.

   An empty branch calls for `routine`.
5. **The order.** `routine` is below `normal`, and `normal` below `risky`. A lane named at or above
   the one the paths call for passes. A lane raised by the review passes, since clause 2 of the
   template's ADR lets a change go up.
6. **Where in the run.** The check comes after the check of the sections and before the rebase. A
   branch it refuses is left as it was.
7. **The refusal.** It exits 1, with an empty standard output and no key, as clause 8 of
   API-command-line-remap-and-lanes decides. Its line on the standard error opens with `ready:`.
   For a lane below its paths, it names the lane named, the lane called for, and one path that
   calls for it.

**Out of scope:**

- the raising of a lane for concurrency, the order of effects, persistence, a public interface, or
  security. The review holds it (clause 2 of the template's ADR);
- the design note and the round limit (clauses 3 and 4 of the template's ADR);
- the form of the table `[lanes]`, which clause 10 of API-command-line-remap-and-lanes decides;
- which paths a project names in the table, which the template's Latitude leaves to it.

## Latitude

None.

## Alternatives considered

- **The check from a template release on** — as for the sections, `nuc` 0.16.0 cannot open such a
  gate before a release of `nuc` that knows v0.18.0.
- **The paths since `Reviewed-base:`** — the base the review saw. A hand-off written before a
  rebase names an older base, and the branch's paths are what `main` takes.
- **Globs of `nuc`'s own for the paths** — one pattern syntax fewer to explain to git users, but a
  second syntax beside the pathspecs of `files`.
- **A lane below its paths only warned** — no refused hand-off. The template's clause 5 asks for
  the refusal, and a warning no gate reads lets the lane fall.
- **Exit 2 and a key `[branch/ready:lane]`** — a key a caller could branch on. The refusal is
  decided, as a refusal of the hand-off's form is.

## Sources / Prior art

- The template's `NUC-changes-take-three-lanes`, at its main on 2026-12-27, and the trailer `Lane:`
  of its `.agents/skills/review/after-review.md`.
- hivevm/nuc-tools#240: the template's request for v0.18.0.
- git, *gitglossary*, *pathspec*, and *git-interpret-trailers*.

## Consequences

- Positive: a change that touches a risky path cannot reach `main` named routine, and a hand-off
  names its lane before it reaches `main`.
- Negative: a project that takes up the template's ADR before it names its paths under `[lanes]`
  calls every change but a README release line normal, and a routine hand-off is refused.
- Negative: the check reads `origin/main`. A clone that has not fetched it reads an older base,
  as the rebase of `nuc branch ready` does.
- Neutral: this repository's record holds no such ADR until it takes up v0.18.0.

## Enforcement

The branch tests of `ready` run it on fixture repositories and cite this ADR:

- on a tree whose record holds the ADR in force, a branch that touches a risky path passes with
  `Lane: risky`. With `Lane: routine` or `Lane: normal` it exits 1 and names the path;
- a hand-off without a `Lane:` trailer, with two, or with `Lane: fast`, exits 1;
- a branch that touches only routine paths passes with `Lane: routine`, and so does a branch that
  changes only the `Template release` line of the README;
- a branch that changes another line of the README with `Lane: routine` exits 1;
- on a tree without the ADR's file, a hand-off without a `Lane:` trailer passes as before.
