# API-hook-refuses-fixups-for-main: `nuc hook pre-push` refuses the push of a branch bound for `main` that carries a commit whose subject starts with `fixup! `, `squash! `, or `amend! `, telling such a branch by its name: every branch but those under `ticket/` and `feat/`

- **Status:** 🟢 accepted
- **Date:** 2026-12-17
- **Deciders:** Markus Brigl
- **Applies to:** the `hook/push-fixups` rule of `nuc hook pre-push`, its source in the core and the git state the shell reads for it, the branch prefixes it relies on, its key and its location, and its default state without `nuc.toml`
- **Extends:** [NUC-main-only-via-pr §6](NUC-main-only-via-pr.md), [NUC-hooks-run-nuc §1](NUC-hooks-run-nuc.md)

## Context

`main` keeps what it merges, and nobody rewrites it
([NUC-main-only-via-pr §4](NUC-main-only-via-pr.md)). A review leaves its fixes as fixup commits,
and a rework folds them before the merge. Five fixups reached the template's `main` before any
check saw them. From template release v0.13.0 on, `scripts/check-fixups.sh` fails a pull request
into `main` that adds a commit whose subject starts with `fixup! `, `squash! `, or `amend! `,
`[history/fixups:fixup]`. It judges only in CI, where the runner hands it the pull request's
target, base, and head. Without them, as in the git hooks, it passes.

Issue #144 asks for the same refusal at the push, one round of CI earlier. A hook does not know
the target of a pull request that is not open yet. The names of the branches tell it:

- A ticket's branch is `ticket/<spec>/<NN>-<slug>`
  ([NUC-large-work-is-planned §4](NUC-large-work-is-planned.md)). It may integrate on a `feat/`
  branch ([NUC-main-only-via-pr §5](NUC-main-only-via-pr.md)). The `feat/` branch carries the
  fixups of its reviews until its rebuild by topic, as section 5 of the `review` skill and steps 4
  to 7 of *Integration branches* in `CONTRIBUTING.md` say. `scripts/ready-for-main.sh` and
  `nuc branch ready` refuse a fixup before a `feat/` branch is made ready.
- Every other branch, such as `fix/`, `docs/`, or `chore/`, goes into `main`.

The maintainer decided on 2026-12-16 that the prefixes are fixed, not configured, and that the
commits judged are those the branch adds to the remote's `main`, `origin/main..<branch>`. A rule
that rests on branch names, and a refusal the template's table of the git hooks does not list,
would look like a mistake to a reader without this record.

[NUC-main-only-via-pr §6](NUC-main-only-via-pr.md) has the hooks enforce each rule of that ADR a
file decides. [NUC-hooks-run-nuc §1](NUC-hooks-run-nuc.md) has `nuc hook` refuse and pass as the
table of the git hooks in `CONTRIBUTING.md` says. This rule adds a refusal to both.

[API-hook-contract-runs-gate](API-hook-contract-runs-gate.md) decides the hand-over, the answers,
and the form of a finding. It leaves the names of the `hook/` rules to the port of each hook.
[API-releases-decided-from-v0-11](API-releases-decided-from-v0-11.md) decides how `nuc hook` reads
`nuc.toml` and the release. Without `nuc.toml` it turns every `hook/` rule on, which would turn
this rule on with an update of `nuc` alone, against Q-6. The maintainer decided on 2026-12-16 that
the rule ships off and refuses only where `nuc.toml` lists it.
[API-releases-decided-new-hooks-off](API-releases-decided-new-hooks-off.md) restates that ADR with
this change.

G-2 holds each hook to the bash hook of the release a tree carries. The template ships no bash
hook from v0.12.0 on, and no bash hook of any release refuses a fixup. So this rule departs from
G-2 as it is written. The maintainer changes G-2 on their own.

## Decision

We will have `nuc hook pre-push` refuse the push of a branch bound for `main` that carries a
fixup commit, under the rule `hook/push-fixups`.

1. **The branches judged.** `nuc hook pre-push` judges each ref the push sends whose remote ref is
   `refs/heads/<name>`.
   - It judges a push to any remote alike. The commits of clause 3 are bounded by `origin/main`
     whatever the remote.
   - It must not judge a deletion.
   - It must not judge `main`. The rule `hook/push-to-main` refuses that push.
   - It must not judge a name that starts with `ticket/` or with `feat/`. Such a branch may carry
     fixups.
   - It judges every other branch as bound for `main`.
2. **The fixed prefixes.** The two prefixes are part of the rule. `nuc` must not read them from
   `nuc.toml` or from any other file.
3. **The commits judged.** For a judged ref, the commits are those reachable from the object it
   sends and not from `refs/remotes/origin/main`.
   - Where that ref does not exist, `nuc` reads `refs/heads/main` in its place, as the runner's
     changed mode does.
   - Where neither exists, every commit reachable from the object counts.
4. **A fixup.** A commit is a fixup where its subject starts with `fixup! `, `squash! `, or
   `amend! `, each with its blank, as `scripts/check-fixups.sh` reads the subject.
   - The subject is what git's `%s` gives: the first paragraph of the message, its lines joined
     by a blank. So a message `fixup!` with `rework` on the next line has the subject
     `fixup! rework`, and it is a fixup.
   - A body that names such a word is no fixup.
   - A subject that names it after its start is no fixup.
5. **The refusal.** `nuc hook pre-push` answers 1 where a judged ref carries a fixup.
   - It writes one finding per fixup, at the remote ref, with the key `[hook/push-fixups:fixup]`.
   - The message names the commit by its short hash and its subject.
   - It refuses whatever the record of green trees holds, and before any check runs.
6. **The release.** The rule refuses only where the hook decides the tree as template release
   v0.13.0 or later, as API-releases-decided-new-hooks-off decides the release of a hook. v0.13.0 is
   the first release whose checks fail a fixup bound for `main`.
7. **`nuc.toml`.** The rule ships off.
   - It refuses only where `nuc.toml` lists it.
   - Without `nuc.toml`, it is off, as API-releases-decided-new-hooks-off decides for a `hook/`
     rule added after the port of the bash hooks.
   - A template release turns it on by listing it, with a `minimum` that knows it.
8. **Not decided.** Where git cannot list the commits of a judged ref or read their subjects, as
   for an object the repository lacks, `nuc hook pre-push` exits 2. The hook contract of
   [API-hook-contract-runs-gate](API-hook-contract-runs-gate.md) gives 2 for "cannot decide", and
   the shim refuses on it (Q-1).

**Out of scope:**

- the check of a pull request in CI, which `scripts/check-fixups.sh` keeps;
- a branch name a project chooses outside the two prefixes;
- a `main` of a remote other than `origin` as the bound of the commits;
- when the template lists the rule in its `nuc.toml`;
- this repository's table of the git hooks in `CONTRIBUTING.md`, which names the rule once this
  repository takes up v0.13.0 or later and lists it.

## Latitude

None.

## Alternatives considered

- **The prefixes from `nuc.toml`** — a project with other branch names could keep its fixups, but
  `nuc.toml` would grow a key for one rule, and the template names the two prefixes in its ADRs.
  The maintainer chose fixed prefixes.
- **Judge every branch** — no names to rely on, but a ticket's branch and a `feat/` branch carry
  fixups on purpose, and every push of a review's fix would be refused.
- **Judge only branches under named prefixes, such as `fix/` and `docs/`** — fewer refusals, but a
  branch under a new prefix bound for `main` would carry its fixups to CI unseen.
- **Judge since the merge base with the remote ref the push replaces** — no `origin/main` needed,
  but the first push of a branch has no such ref, and every fixup would wait for the second.
- **On without `nuc.toml`, as the other `hook/` rules** — one default for every `hook/` rule, but
  a repository that runs the shims without `nuc.toml` would refuse a push after an update of `nuc`
  alone, against Q-6.
- **Every release** — one rule for every tree, but a hook of a tree before v0.13.0 would refuse
  where its own checks never fail a fixup, and the scenarios hold such trees to their bash hooks
  (G-2).
- **Refuse where `origin/main` and `main` are both missing, as not decided** — strict, but the
  first push of a new repository would be refused, and every commit of the branch is the honest
  reading there.
- **Leave it to CI** — no rule in `nuc`, but the contributor learns of the fixup one round of CI
  later, the cost #144 names.

## Sources / Prior art

- Issue #144 of this repository, and the maintainer's decisions of 2026-12-16.
- `scripts/check-fixups.sh` of template release v0.13.0 and its table
  `scripts/fixtures/check-fixups.txt`, whose cases serve with the branch's name in place of the
  base.
- git, *git-commit* `--fixup` and `--squash`, and *git-rebase* `--autosquash`: the subjects
  `fixup! `, `squash! `, and `amend! ` that autosquash folds.
- githooks(5), *pre-push*: the lines on its standard input.

## Consequences

- Positive: a fixup bound for `main` is refused at the push, before CI runs (Q-1).
- Positive: `nuc hook` reads only git for it, and runs no script.
- Negative: the rule rests on branch names. A branch under `ticket/` or `feat/` that goes into
  `main` passes the hook, and CI still fails its fixup. A branch under another name whose pull
  request goes elsewhere is refused, and only a human may bypass the hook for it.
- Positive: an update of `nuc` alone turns the rule on nowhere, with or without `nuc.toml` (Q-6).
- Negative: a project gets the refusal only once its `nuc.toml` lists the rule, so a project
  without `nuc.toml` never gets it.
- Negative: the rule departs from G-2 as it stands, until the maintainer changes it.
- Negative: this repository carries a release before v0.13.0, so its own hooks refuse nothing
  until it takes up v0.13.0 or later.
- Follow-ups: the template's listing of the rule in its `nuc.toml`, with the minimum of the
  release of `nuc` that brings it.

## Enforcement

Tests in `tests/hooks.rs`, cited with `Verifies: API-hook-refuses-fixups-for-main`, check:

- that a push of a branch outside `ticket/` and `feat/` that carries a commit `fixup! `,
  `squash! `, or `amend! ` is refused with `[hook/push-fixups:fixup]`, each fixup named;
- that a push of `fix/x` to a remote named `fork` names a fixup that `refs/remotes/fork/main`
  already holds and `origin/main` and the local `main` do not, since `origin/main` bounds the
  commits;
- that a branch under `ticket/` or `feat/` with the same commits passes;
- that a deletion, a fixup already on `origin/main`, a body that names `fixup!`, and a subject
  without the blank pass;
- that without `origin/main` the local `main` bounds the commits, and without either every
  commit counts;
- that a tree of v0.12.3 whose `nuc.toml` lists the rule passes;
- that a tree without a release line whose `nuc.toml` lists the rule refuses, decided as the
  newest release;
- that a message whose first paragraph spans two lines, `fixup!` and `rework`, is a fixup;
- that a `nuc.toml` that does not list the rule passes, and so does a tree without `nuc.toml`;
- that a ref whose commits git cannot list exits 2.

The cases of `scripts/fixtures/check-fixups.txt` of v0.13.0 that judge a pull request into `main`
stand in those tests, with the branch's name in place of the base.
