# API-ready-judges-base-and-main: `nuc branch ready` refuses a hand-off without the five sections in their order, or without its `Lane:` trailer, or with a lane below the one the paths of the branch call for by `[lanes]` of `nuc.toml`, where the record holds the template's ADR of each, and reads the ADRs and the table at the merge base and at `origin/main` both

- **Status:** 🟡 proposed
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the checks of the hand-off at the head of a branch in `nuc branch ready`, the check of its sections and the check of its lane, their source in `src/branch/ready.rs`, how they read the template's ADRs of the sections and of the lanes and the table `[lanes]` of `nuc.toml` at the merge base and at `origin/main` before the rebase, and the paths of the branch, their messages and their keys, and their tests
- **Supersedes:** [API-ready-judges-at-the-base](API-ready-judges-at-the-base.md)

## Context

This ADR carries the decisions of API-ready-judges-at-the-base over word for word, with one change.
Each check reads the record and the table at `origin/main` as well as at the merge base, before
the rebase. A check runs where either holds its template ADR accepted, and the lane called for is
the higher of the two. Clause 2 decides it, and clauses A1, B1, B4, and B7 name the second commit.

The review of the change that read the checks at the merge base found the gap. A branch picks its
own merge base by the commit it forks from. A branch forked from a commit of `main` before `main`
took up the template's ADR of the lanes, or before its table named a path risky, is judged by that
older record. Its first `nuc branch ready` passes and rebases it, and only a second run refuses
it. The Context of API-ready-judges-at-the-base said that a branch cannot change what it is judged
by, and its Consequences that it cannot turn either check off. Both held for the branch's own
changes, not for the commit it forks from. The maintainer decided on 2026-12-27 that `ready`
reads `origin/main` too, before the rebase, so a branch it refuses is left as it was.

The rest of this section is the context of API-ready-judges-at-the-base, as it stood.

**The merge base.** What `ready` judges a hand-off by is read at the merge base of the branch with
`origin/main`, not at the branch's head and in its working tree. At the merge base, the ADRs and
the table are those `main` held, which the branch's own change cannot touch.

**The two ADRs before it,** as each stood.

**The sections.** The template's `NUC-handoff-has-five-sections`, accepted on 2026-12-27 at its
main, gives a hand-off commit five sections: `Summary`, `Related`, `Tests`, `Doubts`, and `Review`,
in this order, each under a `## ` heading (clause 1). Its clause 3 asks `nuc branch ready` to
refuse a hand-off at the head of a branch that lacks one of the five headings or breaks their
order. Its Enforcement names the release of `nuc` that hivevm/nuc-tools#240 plans as 0.16.0, and
template release v0.18.0 is the first that asks for it.

`nuc branch ready` checks the hand-off today as the script did: a commit at the head with a
`Reviewed-tree:` trailer and an empty diff, and one `Measures:` line in form. A hand-off that fails
that check is refused with exit 1 and a line that opens with `ready:`. The template's hand-offs
before v0.18.0 carry other headings, six sections and the fields of the old form, so a check on
every tree would refuse every hand-off of a project on v0.16.0 or v0.17.0.

`nuc` 0.16.0 knows template releases up to v0.17.0 and places a later one at the newest it knows. It
cannot read v0.18.0 as a release of its own. The record of the tree can: a tree whose `docs/adr/`
holds `NUC-handoff-has-five-sections` with the status 🟢 asks for the five sections, whatever its
release.

**The lane.** The template's `NUC-changes-take-three-lanes`, accepted on 2026-12-27 at its main,
routes each change into one of three lanes, which the hand-off names in a trailer `Lane:` (clause
1):

- `routine`: the change touches only the routine paths under `[lanes]` in `nuc.toml`, or only the
  `Template release` line of the README;
- `risky`: the change touches a risky path under `[lanes]`;
- `normal`: every other change.

Nobody may lower a lane below its paths (clause 2). Its clause 5 asks `nuc branch ready` to refuse a
hand-off without its lane, or with a lane below its paths. Its Enforcement names the same release
of `nuc`, and template release v0.18.0 is the first that asks for it. The raising of a lane for
concurrency or security, the design note, and the round limit stay with the review and the human.

The template names the table but not its form. Clause 12 of API-command-line-and-claim-exits reads
it: the keys `routine` and `risky`, each an array of git pathspecs. As for the sections, `nuc`
0.16.0 cannot tell v0.18.0 from v0.17.0 by the release, and a tree's record can.

**Both.** Neither refusal is a script's, so `ready` stops where the script would rebase. Clause 11
of API-command-line-and-claim-exits names them as the two places where `ready` leaves the bash, and
its clause 8 gives them their exit and their keys. The maintainer decided on 2026-12-27 that each
refusal exits 2 and ends in a key, as every refusal of `nuc`'s own does.

## Decision

We will have `nuc branch ready` refuse a hand-off without the five sections in their order. It
also refuses one without its lane, or with a lane below the one its paths call for. Each check
runs where the record holds its template ADR with the status 🟢. It reads that record and the table
`[lanes]` at the merge base and at `origin/main`, both before the rebase.

1. **The merge base.** The merge base is that of the branch's head with `origin/main`, as
   `git merge-base HEAD origin/main` names it. Each check reads the file of its template ADR at the
   merge base, and the check of the lane reads the `nuc.toml` there. What the branch does to those
   files changes nothing.
2. **`origin/main` too.** Each check reads the same files at `origin/main` as well, before the
   rebase. A branch forked from an older `main` is so judged by the record and the table `main`
   holds now. A check runs where the merge base or `origin/main` holds its template ADR accepted,
   and it refuses where it refuses by either. The paths of the branch stay those since the merge
   base (B3). Where `origin/main` is the merge base, each file is read once.

**A. The sections.**

- **A1. When.** The check runs where `docs/adr/NUC-handoff-has-five-sections.md` exists at the
  merge base or at `origin/main`. Its `Status:` line there must name it accepted (🟢). A proposed,
  rejected, or superseded status leaves the check off, and so does a missing file. Elsewhere
  `nuc branch ready` checks the hand-off as before.
- **A2. What.** The headings are the lines of the hand-off's message that start with `## `. Each is
  read up to the end of its line, with a trailing carriage return and blanks dropped. The five
  headings `Summary`, `Related`, `Tests`, `Doubts`, and `Review` must each stand among them, and
  in this order, each counted at its first line. Another heading may stand after `Review`, as the
  template's Latitude allows. It may also stand between two of the five, which breaks no order
  that clause 3 of the template names. A heading of the five that stands a second time is refused
  as repeated.
- **A3. Where in the run.** The check comes after the check of the `Measures:` line and before the
  rebase. A branch it refuses there is left as it was.
- **A4. The refusal.** It exits 2, with an empty standard output, as clause 8 of
  API-command-line-and-claim-exits decides for a refusal of `nuc`'s own during the run. Its line
  on the standard error opens with `nuc:`, names each heading that is missing, out of order, or
  repeated, and names `.agents/skills/review/handoff.md` as the form. It ends in the key
  `[branch/ready:sections]`.

**B. The lane.**

- **B1. When.** The check runs where `docs/adr/NUC-changes-take-three-lanes.md` exists at the merge
  base or at `origin/main`. Its `Status:` line there must name it accepted (🟢). A proposed,
  rejected, or superseded status leaves the check off, and so does a missing file. Elsewhere
  `nuc branch ready` reads no lane.
- **B2. The lane named.** The hand-off commit carries exactly one trailer `Lane:`, as git reads its
  trailers, whose value is `routine`, `normal`, or `risky`. None, two, or another value is refused.
- **B3. The paths.** The paths of the branch are those its commits change since the merge base, as
  `git diff --name-only --no-renames <merge base> HEAD` lists them. So a rename counts with both of
  its paths.
- **B4. The lane its paths call for.** The pathspecs are those of the table `[lanes]` of the
  `nuc.toml` at the merge base, read as clause 12 of API-command-line-and-claim-exits reads the
  table. A merge base without `nuc.toml`, or whose `nuc.toml` has no such table, names no paths.
  - `risky` where a path matches the pathspecs of `risky` taken together, as
    `git diff --name-only --no-renames <merge base> HEAD -- <pathspecs>` lists it;
  - else `routine` where that command with the pathspecs of `routine` lists every path. It is
    `routine` also where the only path is `README.md` and the only lines its diff adds or removes
    start with `- **Template release:** `, the form `nuc` reads the release from;
  - else `normal`.

  The table of `origin/main` is read in the same way, and the lane called for is the higher of the
  two. An empty branch calls for `routine`. A key of `[lanes]` without paths matches no path. A
  `nuc.toml` at the merge base or at `origin/main` that `nuc` cannot read refuses as B7 says, and
  the line names that commit.
- **B5. The order.** `routine` is below `normal`, and `normal` below `risky`. A lane named at or
  above the one the paths call for passes. A lane raised by the review passes, since clause 2 of the
  template's ADR lets a change go up.
- **B6. Where in the run.** The check comes after the check of the sections and before the rebase.
  A branch it refuses there is left as it was.
- **B7. The refusal.** It exits 2, with an empty standard output, as clause 8 of
  API-command-line-and-claim-exits decides for a refusal of `nuc`'s own during the run. Its line
  on the standard error opens with `nuc:` and ends in the key `[branch/ready:lane]`. For a lane
  below its paths, it names the lane named, the lane called for, and one path that calls for it.

**Out of scope:**

- the fields within a section, which the review holds (clause 2 of the template's ADR of the
  sections);
- the description of a pull request;
- the raising of a lane for concurrency, the order of effects, persistence, a public interface, or
  security. The review holds it (clause 2 of the template's ADR of the lanes);
- the design note and the round limit (clauses 3 and 4 of the template's ADR of the lanes);
- the form of the table `[lanes]`, which clause 12 of API-command-line-and-claim-exits decides;
- which paths a project names in the table, which the template's Latitude leaves to it.

## Latitude

None.

## Alternatives considered

- **The checks once, at the merge base, as API-ready-judges-at-the-base decides** — one judgment
  per run. A branch forked before `main` took up a template ADR or named a path risky passes its
  first run, and only a second run refuses it.
- **A second judgment after the rebase** — `ready` runs both checks again once it has rebased the
  branch onto `origin/main`, and refuses there. It closes the gap too, but a branch it refuses is
  left rebased, against A3 and B6, and its hand-off is then written anew.
- **The checks at `origin/main` alone** — what the rebase leaves. Rejected in
  API-ready-judges-at-the-base for a branch rebased later. Read beside the merge base, it holds a
  branch to the stricter of the two, and the merge base keeps what the branch saw.
- **The gap named as a consequence, the re-review to catch it** — no code. The checks exist so that
  no one has to count, and `ready`'s last line asks for the review only once it passes.
- **The ADRs and the table at the branch's head, as the two superseded ADRs read them** — the first
  form of these decisions. A branch can then turn a check off or lower its own lane by its own
  change, against the template's ADRs.
- **The lane at the merge base, the sections at the head** — one check changed only. But a branch
  that flips or deletes the ADR of the sections turns that check off just as well.
- **The table at the merge base, the ADRs at the head** — the ADRs' files change once per take-up,
  and the table with each new path. But a branch that flips or deletes a file still turns its check
  off, which is the same lowering.
- **The stricter of the two, the base and the head** — a branch that adds a risky path to the
  table is held to it at once. But a branch that names a new path routine is then held to the old
  table, and the stricter reading takes two tables where one says it.
- **The table at `origin/main`, not at the merge base** — what `main` holds now. A table that
  `main` loosened since the branch left it would then lower the branch's lane, and the merge base
  is the base of B3 already.
- **A change of the table refused unless the lane is `risky`** — the table becomes a risky path of
  its own. But the template's Latitude leaves the paths to the project, and every change of
  `nuc.toml` would then be risky.
- **A key of its own, `[branch/ready:base]`, for a `nuc.toml` at the base that cannot be read** — a
  caller could tell it from a lane below its paths. One more key for a case that a `main` gated by
  `nuc` does not reach, and the line names the merge base.
- **Two ADRs, one per check, as before** — each read alone. Both now take the same base for the
  same reason, and one decision says it once.
- **The check from a template release on** — the usual gate of a rule. `nuc` 0.16.0 does not know
  v0.18.0, and a tree of a later release is placed at the newest release it knows, so the gate would
  not open before a release of `nuc` that knows v0.18.0.
- **The check where the ADR is in force, proposed included** — what `nuc` reads as in force
  elsewhere. A project that only proposed the template's ADR has not taken up its form, nor named
  its lanes, and its hand-offs would be refused before it writes them anew.
- **The check of the sections on every tree** — the simplest. It refuses every hand-off of a project
  on v0.16.0 or v0.17.0, whose form has six other sections.
- **The headings in their order with nothing between them** — stricter. A heading between two of
  the five harms no reader, and clause 3 of the template refuses only a missing heading or a broken
  order.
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
  of the hand-off does. These checks are no script's. Clause 8 of the contract has every refusal of
  `nuc`'s own exit 2 and end in a key, which a caller can branch on.

## Sources / Prior art

- The template's `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes`, at its main on
  2026-12-27, its `.agents/skills/review/handoff.md`, and the trailer `Lane:` of its
  `.agents/skills/review/after-review.md`.
- hivevm/nuc-tools#240: the template's request for v0.18.0.
- hivevm/nuc-tools#249: the hand-off of tickets 09, 10, 14, and 15, and its first doubt.
- git, *gitglossary*, *pathspec*, *git-diff* `--no-renames`, *git-merge-base*, *git-show*
  `<rev>:<path>`, and *git-interpret-trailers*.
- `src/branch/ready.rs`: the check of the hand-off and of its `Measures:` line.
- `src/placement.rs`: the form of the README's `Template release` line `nuc` reads.

## Consequences

- Positive: a hand-off of a project on v0.18.0 or later carries the five sections before it can
  reach `main`, without a reviewer to count them.
- Positive: a change that touches a risky path cannot reach `main` named routine, and a hand-off
  names its lane before it reaches `main`.
- Positive: a branch cannot turn either check off, nor lower its lane, by its own change of the
  template's ADRs or of the table, nor by the commit of `main` it forks from.
- Negative: each check reads two commits where the branch is behind `origin/main`, and a branch
  is held to a risky path `main` named after the branch left it, though its own change predates it.
- Negative: a branch that takes up a template ADR, or names its paths under `[lanes]` for the first
  time, is judged by the record and the tables `main` held before it. Its own hand-off then reads
  as without the check, or by the older table, until it reaches `main`.
- Negative: a project that takes up the template's ADR of the sections before its new `handoff.md`
  refuses its own hand-offs until it writes them in the new form.
- Negative: a project that takes up the template's ADR of the lanes before it names its paths under
  `[lanes]` calls every change but a README release line normal, and a routine hand-off is refused.
- Negative: a normalization of the template that folds or renames either ADR turns its check off,
  until a release of `nuc` that knows that release gates it by the release. The template's backlog
  plans such a fold of its review ADRs.
- Neutral: this repository's record holds neither ADR until it takes up v0.18.0, so its own
  hand-offs are checked as before.

## Enforcement

The branch tests of `ready` run it on fixture repositories and cite this ADR.

The sections:

- on a tree whose merge base holds the ADR accepted, a hand-off with the five headings in order,
  with a sixth heading after `Review`, passes;
- a hand-off without `## Doubts`, one with `## Tests` after `## Doubts`, and one with `## Review`
  twice exit 2 with an empty standard output. Each names the heading and ends in
  `[branch/ready:sections]`, and the branch is left as it was;
- a branch that flips the ADR to proposed, or deletes it, with a hand-off in the old form, exits 2
  with that key;
- on a tree whose merge base lacks the ADR's file, or holds the ADR proposed, a hand-off in the old
  form passes as before. It passes also where the branch adds the ADR accepted.

The lane:

- on a tree whose merge base holds the ADR accepted, a branch that touches a risky path passes with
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

`origin/main` too:

- a branch forked before `main` took up the ADR of the lanes touches a risky path with no `Lane:`
  trailer. It exits 2 in one run with `[branch/ready:lane]`, and the branch is left as it was;
- a branch forked before `main` took up the ADR of the sections has a hand-off in the old form. It
  exits 2 in one run with `[branch/ready:sections]`, and the branch is left as it was;
- a branch whose merge base names a path normal while `origin/main` names it risky, with
  `Lane: normal`, exits 2 with `[branch/ready:lane]`;
- a `nuc.toml` at `origin/main` that `nuc` cannot read exits 2 with `[branch/ready:lane]`, and the
  line names `origin/main`.
