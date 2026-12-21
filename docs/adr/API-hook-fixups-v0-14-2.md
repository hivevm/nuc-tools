# API-hook-fixups-v0-14-2: `nuc hook pre-push` refuses the push of a branch bound for `main` that carries a commit whose subject starts with `fixup! `, `squash! `, or `amend! `, telling such a branch by its name: every branch but those under `ticket/` and `feat/`, on every tree a hook decides

- **Status:** 🟢 accepted
- **Date:** 2026-12-21
- **Deciders:** Markus Brigl
- **Applies to:** the `hook/push-fixups` rule of `nuc hook pre-push`, its source in the core and the git state the shell reads for it, the branch prefixes it relies on, its key and its location, and its default state without `nuc.toml`
- **Supersedes:** [API-hook-refuses-fixups-for-main](API-hook-refuses-fixups-for-main.md)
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
  branch ([NUC-main-only-via-pr §5](NUC-main-only-via-pr.md)). The `feat/` branch carries the fixups
  of its reviews until its rebuild by topic, as `after-review.md` of the `review` skill and steps 4
  to 7 of *Integration branches* in `CONTRIBUTING.md` say. `scripts/ready-for-main.sh` and `nuc
  branch ready` refuse a fixup before a `feat/` branch is made ready.
- Every other branch, such as `fix/`, `docs/`, or `chore/`, goes into `main`.

The maintainer decided on 2026-12-16 that the prefixes are fixed, not configured, and that the
commits judged are those the branch adds to the remote's `main`, `origin/main..<branch>`. A rule
that rests on branch names, and a refusal the template's table of the git hooks does not list,
would look like a mistake to a reader without this record.

[NUC-main-only-via-pr §6](NUC-main-only-via-pr.md) has the hooks enforce each rule of that ADR a
file decides. [NUC-hooks-run-nuc §1](NUC-hooks-run-nuc.md) has `nuc hook` refuse and pass as the
table of the git hooks in `CONTRIBUTING.md` says. This rule adds a refusal to both.

[API-hook-contract-without-nuc](API-hook-contract-without-nuc.md) decides the hand-over, the
answers, and the form of a finding. It leaves the names of the `hook/` rules to the port of each
hook. [API-releases-from-v0-14-2](API-releases-from-v0-14-2.md) decides how `nuc hook` reads
`nuc.toml` and the release. It first turned every `hook/` rule on where `nuc.toml` is
missing. This rule would then turn on with an update of `nuc` alone, against Q-6. The maintainer
decided on 2026-12-16 that the rule ships off and refuses only where `nuc.toml` lists it, and that
ADR says so.

G-2 holds each hook to the bash hook of the release a tree carries. The template ships no bash hook
from v0.12.0 on, and no bash hook of any release refuses a fixup. This rule ports none. G-2 lets
such a rule refuse only where `nuc.toml` lists it, as its ADR decides.

All of this was decided as API-hook-refuses-fixups-for-main, and this ADR keeps it but for clause
6. That record judged a fixup only where the hook decides the tree as v0.13.0 or later. From
2026-12-20 on, a hook decides every tree before v0.14.2 as v0.14.2
([API-releases-from-v0-14-2 §11](API-releases-from-v0-14-2.md)), so no tree a hook decides lies
before v0.13.0 any more, the first release whose checks fail a fixup bound for `main`. The bound
would name a case that cannot occur, and its test would hold a tree of v0.12.3 to a pass the hook
no longer gives. Without the bound the rule needs no release, so the hook reads no README for it,
and no `hook/` rule needs the release any more.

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
6. **The release.** The rule judges every tree alike. It needs no release, so `nuc hook pre-push`
   reads no README for it.
7. **`nuc.toml`.** The rule ships off.
   - It refuses only where `nuc.toml` lists it.
   - Without `nuc.toml`, it is off, as API-releases-from-v0-14-2 decides for a `hook/`
     rule added after the port of the bash hooks.
   - A template release turns it on by listing it, with a `minimum` that knows it.
8. **Not decided.** Where git cannot list the commits of a judged ref or read their subjects, as for
   an object the repository lacks, `nuc hook pre-push` exits 2. The hook contract of
   [API-hook-contract-without-nuc](API-hook-contract-without-nuc.md) gives 2 for "cannot decide",
   and the shim refuses on it (Q-1).

**Out of scope:**

- the check of a pull request in CI, which `scripts/check-fixups.sh` keeps;
- a branch name a project chooses outside the two prefixes;
- a `main` of a remote other than `origin` as the bound of the commits;
- when the template lists the rule in its `nuc.toml`;
- this repository's table of the git hooks in `CONTRIBUTING.md`, which names the rule.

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
- **Only from v0.13.0 on** — what API-hook-refuses-fixups-for-main decided, so that a tree before
  v0.13.0 passed where its own checks never fail a fixup. But a hook decides no tree before v0.14.2
  any more, so the bound would hold for no tree.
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
- Negative / trade-offs: where `nuc.toml` lists the rule, a tree of v0.12.x is refused as well,
  since its hook decides it as v0.14.2. No project carries such a release.
- Neutral: the hook scenarios write a `nuc.toml` that lists the `hook/` rules of
  `tests/parity/hooks.tsv`, which do not include `hook/push-fixups`, so the rule stays off on the
  tree of v0.11.1 and stands in no comparison.
- Neutral: no `hook/` rule reads the README any more. The clauses of API-releases-from-v0-14-2 §11
  on a README a hook cannot read cover no rule until one needs the release again.
- Follow-ups: none.

## Enforcement

Tests in `tests/hooks.rs`, cited with `Verifies: API-hook-fixups-v0-14-2`, check:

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
- that a tree of v0.12.3 and one of v0.14.2 refuse alike where `nuc.toml` lists the rule;
- that a tree without a release line refuses there too, and so does one with an unreadable README;
- that a message whose first paragraph spans two lines, `fixup!` and `rework`, is a fixup;
- that a `nuc.toml` that does not list the rule passes, and so does a tree without `nuc.toml`;
- that a ref whose commits git cannot list exits 2.

The cases of `scripts/fixtures/check-fixups.txt` of v0.13.0 that judge a pull request into `main`
stand in those tests, with the branch's name in place of the base.
