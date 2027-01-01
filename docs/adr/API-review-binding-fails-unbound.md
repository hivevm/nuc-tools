# API-review-binding-fails-unbound: `nuc sense review-binding --require` exits 1 where no hand-off commit binds the review at the head, and its report keeps its bytes

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the option `--require` of `nuc sense review-binding`, in `src/sense/review_binding.rs` and in its part of `src/shell/sense.rs`, its exit, the sensor's explain text, and its tests

## Context

The hand-off of a change is a commit at the head of its branch. Its trailers `Reviewed-tree:` and
`Reviewed-base:` name what the review saw, and the review binds while the branch keeps both
(NUC-main-only-via-pr §8). `nuc sense review-binding` reports whether the review binds the head. It
lists the commits that change the tree after the reviewed one, the merges between the base and the
head, and each commit that mixes ADR text with other paths. It fails nothing, as the template's
sensor did, and it takes no `--require`.

Issue #332 found one project that wrapped the sensor in a check: hivevm/ocelli's
`.github/scripts/check-hand-off.sh`. On a pull request into `main` it fails a head that is no
hand-off commit, or one whose trailers do not bind, or one after which a commit changes the tree.
It reads the pull request from variables that its workflow sets from the event. It passes a pull
request into another branch, and one whose author is Dependabot.

API-sensors-join-by-own-adrs lets an option of `nuc`'s own on a ported sensor join by an ADR of
its own that names it. `--require` is how a sensor enforces (API-command-line-explains-clauses).

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`:

- `--require` exits 1 where the report finds no hand-off commit, and where a commit changes the
  tree after the reviewed one;
- the report keeps its bytes;
- the events of the host stay with the project's workflow;
- this repository does not declare it, since its hooks run the gate before each hand-off.

## Decision

We will have `nuc sense review-binding --require` exit 1 where the report does not find the review
bound at the head of a range that holds a commit.

1. **The option.** `--require` is an option of `nuc`'s own on a ported sensor, as
   API-sensors-join-by-own-adrs lets one join.
   - It takes no value.
   - It stands before the base and the head, as for `plain-rules`:
     `nuc sense review-binding [--require] [base [head]]`.
2. **When it fails.** With `--require`, the sensor exits 1 where two things hold. The range from the
   base to the head holds a commit, a merge among them. And the report's first line does not say
   that a hand-off commit binds the review at the head. That covers each case where the review
   does not bind:
   - the range holds no hand-off commit, or only one reviewed against another base;
   - a trailer of the hand-off commit names no hash;
   - the hand-off commit changes files;
   - no commit since the base has the reviewed tree;
   - a commit changes the tree after the newest commit with the reviewed tree.

   With `--require`, the sensor exits 1 too where no base is given and the head has no merge base
   with `origin/main` or `main`, as where neither exists. The report then says that there is
   nothing to compare. The sensor cannot tell that the review binds the head, and a check that
   cannot decide never passes (Q-1).
3. **When it passes.** With `--require`, the sensor exits 0 where the review binds the head, and
   where the range holds no commit.
   - A merge between the base and the head fails nothing by itself.
   - A commit that mixes ADR text with other paths fails nothing by itself.
   - Both stay findings of the report for the review to read.
4. **The report.** The report keeps its bytes, with `--require` or without it.
   - A failed `--require` writes the report on the standard output and nothing on the standard
     error, as `plain-rules` does.
   - Without `--require`, the sensor exits 0 where it reported, as today.
5. **The host's events.** The sensor reads no pull request, no author, and no variable of the host.
   - A pull request into a branch other than `main`, and one of Dependabot, are events of the host.
     The project's workflow decides when the step runs.
   - The release notes say so, for hivevm/ocelli.

**Out of scope:**

- a declared check of this repository, whose hooks run the gate before each hand-off;
- the fix that NUC-main-only-via-pr §8 exempts from a fresh review, which the review decides;
- a commit named in the hand-off's message, which hivevm/ocelli's script counts as seen.

## Latitude

None.

## Alternatives considered

- **Fail on every finding of the report, merges and mixed commits included** — one rule: a
  finding fails. But a merge and a mixed commit are what the review reads and may accept. Only an
  unbound review leaves the head unseen.
- **The host's events read by the sensor, as hivevm/ocelli's script reads them** — one command for
  the whole check. But `nuc sense` reads no variable for a choice of its own, and the events are
  the host's (NUC-host-is-an-adapter §2).
- **A commit named in the hand-off's message counts as seen, as hivevm/ocelli's script decides** —
  a fix after the review passes. But the report lists such a commit as unreviewed, and
  `--require` would then contradict the report it prints.
- **A line on the standard error that says why the run failed** — a CI log shows the reason apart.
  But the report's first line says it already, and `plain-rules` writes nothing more.
- **This repository declares it too** — CI holds every pull request. But its hooks run the gate
  before each hand-off, and a commit after the hand-off must be a fix that the review exempts.

## Sources / Prior art

- Issue #332, check 6, and the survey of 2027-01-01.
- hivevm/ocelli: `.github/scripts/check-hand-off.sh`, read on 2027-01-01 through `gh api`.
- `src/sense/review_binding.rs`, the report and its cases.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a project's CI refuses a head that the review did not see, and the project deletes its
  wrapper script.
- Positive: without `--require`, the sensor reports and exits as before (Q-6, G-9).
- Negative: a run on a pull request into a `feat/` branch fails where that branch holds no hand-off
  yet. The project's workflow must skip the step there.
- Negative: hivevm/ocelli's exemption of a commit named in the hand-off's message is lost. Such a
  commit fails until the review is bound again.
- Negative: a `nuc.toml` that declares the option needs `minimum` 0.16.15.

## Enforcement

The unit tests in `src/sense/review_binding/tests.rs` and the contract tests in
`tests/contract.rs` must cite this ADR with
`Verifies: API-review-binding-fails-unbound`. They must check the following:

- With `--require`, a range whose hand-off commit binds the head exits 0, and its report equals
  the report without `--require`.
- With `--require`, a range without a hand-off commit exits 1, and so does one with a commit that
  changes the tree after the reviewed one. Each writes the report of the run without `--require`,
  byte for byte, and nothing on the standard error.
- With `--require`, a range whose hand-off trailer names no hash, and one whose hand-off commit
  changes files, each exit 1.
- With `--require`, a range without a commit exits 0.
- With `--require`, a run without a base, in a repository without `main` or `origin/main`, exits 1.
- With `--require`, a binding review with a merge or a mixed commit in the range exits 0.
- `--require` after the base exits 2 as a usage error.

`nuc explain review-binding` prints what `--require` fails on.
