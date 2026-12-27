# TEST-parity-runs-as-declared-check: A parity harness compares `nuc` with the bash scripts on the pinned trees of a corpus of releases v0.14.2 and later, with the template at v0.11.1 kept for the hook scenarios alone, and with the last runner of a release without scripts pinned by its commit, whose tag merges its release branch with its hand-off, and on variants derived from those trees, each on the trees it is for, as a required check that fails on any difference and a check `nuc.toml` declares

- **Status:** ⚪ superseded by TEST-copied-tables-record-the-bash
- **Date:** 2026-12-25
- **Deciders:** Markus Brigl
- **Applies to:** `tests/parity/`, its manifest `tests/parity/corpus.toml`, the variants kept beside it, `scripts/check-parity.sh`, its table `[[check]]` in `nuc.toml`, its job in `.github/workflows/parity-and-platforms.yml`, the map from bash messages to rule IDs, and the entry of the last runner of a release without scripts
- **Supersedes:** [TEST-parity-tag-merges-hand-off](TEST-parity-tag-merges-hand-off.md)

## Context

This ADR carries every clause of TEST-parity-tag-merges-hand-off and changes only where the
harness runs outside CI, and what holds the job of the shards to it. That record ran the harness
from `scripts/check-all.sh` and had the rule `github/check-lists` of
`scripts/host/github/check-github.sh` hold the second workflow to the runner's list. Template
release v0.15.0 drops that runner and that script. The harness becomes a check `nuc.toml`
declares, which `nuc gate` runs. The key `not_gates` names the second workflow
([OPS-toolchain-checks-declared-for-gate](OPS-toolchain-checks-declared-for-gate.md)), and no rule
holds which script it runs.

The trees the harness compares keep their `scripts/`. A tree of the corpus is a release before
v0.15.0, or its variant, and the harness runs its bash there, not a copy in this repository.

The rest of this section is the context of TEST-parity-tag-merges-hand-off, with the names of the
runner moved.

That record carried every clause of TEST-parity-tag-merges-last-runner and changed two: the form of
the release branch the tag merges, and what the tree of the tag holds beyond the five changes.

That record had the second parent of the tag's merge be the release commit, whose one parent is
the pin. The template's maintainer found two gaps in it while preparing v0.15.0, on issue #203 on
2026-12-24:

- [NUC-main-only-via-pr §8](NUC-main-only-via-pr.md) makes the hand-off of a branch a commit with
  an empty diff at its head, and `nuc branch ready` refuses a branch whose head is none. So the
  release branch holds two commits, the release commit and its hand-off, and the second parent of
  the merge is the hand-off.
- The template's Dev Container lock pins the Feature of `nuc` at 0.11.0. With the `minimum` of
  `nuc.toml` at 0.12.0, each hook in a Dev Container built from the release would refuse. Release
  v0.14.5 moved the lock in the release itself, with its `minimum`.

The maintainer decided on 2026-12-25 that the check reads the second parent as a hand-off on the
release commit, and that the lock's entry of that Feature moves in the release, as a sixth change.

The rest of this section is the context of TEST-parity-tag-merges-last-runner, as it stood.

That record carried every clause of TEST-parity-corpus-pins-last-runner and changed one: the form
of the commit that tags a release without scripts.

That record had the check of the tag demand a commit with the pin as its one parent. The
template's own rules cannot give it one, as its maintainer wrote on issue #203 on 2026-12-24:

- [NUC-releases-are-semver-tags §2](NUC-releases-are-semver-tags.md) has a pull request move the
  release line, and the human tags the merge commit.
- [NUC-main-only-via-pr](NUC-main-only-via-pr.md) moves `main` by pull request only, merged as a
  merge commit, and the hooks refuse a commit on `main`.

So the tag of v0.15.0 lands on a merge commit. Its first parent is the pin, since nothing else is
merged into `main` between the pin and the release. Its second parent is the one commit of the
release branch, on top of the pin, whose tree is the variant without scripts. The merge commit
has that tree too. The maintainer decided on 2026-12-24 that the check reads that form, and only
that form.

The rest of this section is the context of TEST-parity-corpus-pins-last-runner, as it stood.

That record carried every clause of TEST-parity-corpus-pinned and changed one: where the corpus pins
the template for a release that ships no scripts.

Template release v0.15.0 ships no `scripts/` (issue #203). `nuc` carries its list, held to the last
runner (API-gate-runs-runner-lists §13). That last runner is the template's `main` at ebf7c7a7, the
merge of hivevm/nuc#161 on 2026-12-24. It and its parent 8eaa992b, the merge of hivevm/nuc#160,
prepare the tree without scripts on top of e3be5dd2, the commit frozen on 2026-12-23. The commit
that tags v0.15.0 removes `scripts/` on top of it, and moves `scripts/budget.txt` to
`docs/budget.txt`. It also drops the entry of `scripts/` from the Project Layout of
`CONTRIBUTING.md`. It raises the `minimum` of `nuc.toml` to 0.12.0, the first `nuc` that carries the
list; the maintainer decided so on 2026-12-24. So the last runner stands at no tag:

- the tag v0.14.5 lacks the changes of hivevm/nuc#148 to the GitHub adapter;
- the tag v0.15.0 has no scripts at all.

The corpus pinned the template only at the commit of a release tag. Then the last runner could
never be compared, and the list of v0.15.0 would have nothing to be held to. The maintainer decided
on 2026-12-23 to pin it by its commit. Once the tag exists, its parent must be that commit, so the
pin also guards the freeze.

A tree of the last runner names v0.14.5 in its README. As it stands, `nuc` would check it as
v0.14.5 and miss each change since. With the README naming v0.15.0 and the runner in the tree,
`nuc gate` does not decide it (API-gate-runs-runner-lists §13). So the harness compares the checks
there with the README naming the release the runner is the last of. It compares the gate between
two trees: the runner on that tree, and `nuc gate` on the same tree without `scripts/`.

The rest of this section is the context of TEST-parity-corpus-pinned, as it stood.

The strategy ports the bash scripts one by one, each proved against the bash of the matching
template release, on the template and on derived repositories (*Strategy*). Q-2 asks for zero
differences in findings and exit status on every repository of the corpus, for every ported
check, hook, and script; G-1 and G-2 state the same for `nuc check` and the hooks. A ticket of
the port is done only when the harness shows no difference. The bash scripts carry no rule IDs,
so their output has to be mapped onto the IDs of `nuc` before it can be compared (G-6).
[NUC-checks-are-bash §5](NUC-checks-are-bash.md) keeps the checks of the gate and the required
checks one list.

The trees of the corpus as pinned pass every check, so agreement there shows only that both pass a
clean tree: a ported rule that never fires would agree as well. Each rule is therefore compared
where it fires. Not every variant fits every tree of the corpus. Some checks are silent on some
trees by design: some checks of `check-docs.sh` report nothing while `TEMPLATE-SETUP.md` exists, and
the template's own trees carry it. No edit makes such a check fire there, so with every variant on
every tree those checks could bring no variant at all.

All of this was first decided with a corpus of template releases v0.5.0 and later, then from
v0.11.0 on. Now the corpus starts at template release v0.14.2, the floor of
[API-releases-nuc-knows](API-releases-nuc-knows.md). The maintainer decided
it on 2026-12-20:

- Each project that runs `nuc` carried v0.14.2 on its `main` that day. A project on an earlier
  release takes up v0.14.2 with `nuc` 0.8.0, the last that decides its release. So no project that
  runs the checks of `nuc` loses a comparison it relies on, and Q-6 holds.
- The derived repositories of the corpus were pinned at commits of v0.11.0 and v0.11.1 of their
  `main`, and this repository at commits of v0.11.0 and v0.12.0. Their pins move to commits of
  v0.14.2 or leave.
- Sixteen of the seventeen pinned trees carried a release before v0.14.2. The parity job took
  about 2000 seconds of each push, the longest of the checks the gate runs side by side.
- The rules of `nuc` carried a branch for each release at which a bash check changed since v0.11.0,
  with tests and variants for each.

The hooks are the one exception. The template's bash hooks end at v0.11.1; from v0.12.0 on its
hooks are the shims of `nuc`. The hook scenarios compare `nuc hook` with the bash hooks
([TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md)), so without the tree of
v0.11.1 they would have no oracle. The maintainer decided to keep it for them alone. `nuc hook`
decides that tree as v0.14.2. The comparison still holds, since each `hook/` rule that ports a
bash hook decides every release alike; `hook/push-fixups` has no bash hook to compare.

## Decision

We will decide parity by a harness that runs the bash scripts and `nuc` on two kinds of input. One
is the pinned trees of a corpus of template releases v0.14.2 and later, with the template at v0.11.1
for the hook scenarios alone. The other is variants derived from those trees by committed edits. It
compares their normalized findings and exit status and fails on any difference.
`scripts/check-parity.sh` runs it as a required job on Linux, and as a check `nuc.toml` declares
outside CI.

1. **Corpus.**
   - `tests/parity/corpus.toml` lists each repository by URL and commit SHA.
   - It pins the template at the commit of a release tag, and derived repositories at fixed
     commits of their `main`.
   - For a release `nuc` carries a list for, it pins the template at the commit of the last runner,
     in place of a tag. The entry carries the key `last-runner`, whose value is that release, such
     as `last-runner = "v0.15.0"`. One entry alone may carry the key for each such release.
   - Before the release's tag exists, the pin is the commit of the template's `main` the maintainer
     names. Once the tag exists, the harness must fail unless the tag's commit is a merge of two
     parents. Its first parent must be the pin. Its second parent must be a commit with an empty
     diff, the hand-off, whose one parent is the release commit. The release commit must have the
     pin as its one parent. Each of the three commits must have the tree of the variant without
     scripts below, or the harness fails. For that comparison,
     the variant's `nuc.toml` names as its `minimum` the first `nuc` that carries the release's
     list. The entry of the Feature of `nuc` in `.devcontainer/devcontainer-lock.json` names that
     `nuc` as its version. Its `resolved` and `integrity` name the digest of that Feature, and the
     rest of the lock stays. It reads the tag from the template's repository in its cache, as the
     copies of the tables are read.
   - On the entry of a last runner, the harness compares the checks, the sensors, and the variants
     with the README's `Template release` line naming that release. It writes the line into its
     copy before any comparison, as an edit of a variant does.
   - The entry of a last runner brings one variant more: the tree without `scripts/`, as the
     release removes it. Each file the release moves stands at its new path. The Project Layout of
     `CONTRIBUTING.md` lacks the entry of `scripts/` and the comment lines that continue it.
     `docs/project-layout` would fail a line that names a directory the tree lacks. On that
     variant, the harness runs `nuc gate`, with the tree's own `minimum`. The `nuc` under test may
     not bear the version of its release yet. It compares the verdict of each entry with the verdict
     of the runner's line of the same label on the entry's tree. An entry the list cuts from a part
     of a runner's line, such as `Script modes` from `Shell lint`, is compared with that line. It
     fails on any difference. It runs no bash on that variant.
   - A pull request moves a pin.
   - [API-releases-nuc-knows §8](API-releases-nuc-knows.md) decides the release each pinned tree
     must carry. It keeps one entry for the hooks: the template at v0.11.1, with the key
     `hooks = true`.
   - The harness runs only the hook scenarios on the hooks' entry. It compares no check, sensor,
     variant, gate scenario, take-up, or branch command on it. It fails on an entry with that key
     at another release, and on a second entry with that key.
2. **Variants.** Beside the harness, each ported rule brings one or more variants that make it fire,
   such as a deleted line or a broken link. A variant is one edit, or several in their order. An
   edit below means the edits of one variant together.
   - An edit names the trees of the corpus it is for, or none, which is every tree.
   - The harness applies an edit to each tree it names and compares on the result as on the tree
     itself.
   - Each of the following fails the harness, so that a moved pin cannot silently drop a
     comparison (Q-1):
     - a tree an edit names that the corpus lacks;
     - an edit that does not apply to a tree it is for;
     - a ported rule without an edit;
     - an edit on which the bash reports no finding of its rule beyond the tree's own.
   - An edit stays inside the copy it is applied to. It names a path within the tree and writes no
     other file. It runs no command but one: a row `main` of a variant runs `git branch main HEAD`,
     which creates the branch `main` in the copy's own `.git`, never in the cache.
3. **Cache.** The harness fetches the corpus into an ignored cache under `.scratch/`. It fails when
   it cannot fill the cache (Q-1). It derives the variants in a directory of its own and never
   writes to the cached trees.
4. **Normalization.** A table beside the harness maps the bash output to (rule ID, file, line). A
   bash message the table does not know is a difference.
5. **Comparison.**
   - The harness compares findings as sets, and the exit status, per check, hook, and script
     ported. Any difference fails.
   - Both sides run in the environment of a pull request into `main` marked ready.
   - So a check that reads that environment, as a check of `check-docs.sh` may read it, is compared
     in that environment only.

**Out of scope:**

- the format of the variants beyond the trees an edit names;
- which derived repositories of v0.14.2 or later form the corpus, moved by pull requests;
- when the harness is retired, once the bash leaves the template;
- a last runner of a release after v0.15.0, which takes an entry of its own by the same clause;
- the release before which `nuc` itself refuses a tree, and the release each pinned tree carries,
  which [API-releases-nuc-knows](API-releases-nuc-knows.md) decides.

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.11.0** — what this record decided on 2026-12-13. Every release from
  v0.11.0 on stays compared. But no project that runs `nuc` carries one before v0.14.2, and their
  trees, variants, and scenarios make up most of the slowest check.
- **Drop the tree of v0.11.1 as well** — no exception in the corpus. But the hook scenarios would
  have no bash hook left to compare, and the hooks would lose their oracle (Q-2).
- **The template's hook self-test of v0.14.2 as the hooks' oracle** — no tree before the floor.
  But it runs the shims against the expectations of the template, not against a bash hook, and the
  harness would need a second kind of comparison.
- **Keep the floor at v0.5.0** — what this record decided first, on 2026-10-31. Every release a
  project ever carried stays compared. But no project runs `nuc` on those releases, and their trees,
  variants, and scenarios make up most of the slowest check.
- **Keep the derived repositories at their v0.11.x pins** — no pin to move. But a pin below the
  floor is refused, so they would leave the corpus, and no derived tree would stay.
- **The pinned trees, with variants read into "the same trees of a corpus"** — the decision names
  what is compared; a new kind of input with failure modes of its own is a decision, not a reading.
- **Every edit on every tree** — a check that is silent on a tree by design can then bring no
  edit, and the harness would fail every such rule.
- **An edit that skips a tree it does not apply to** — the simplest, but a moved pin could then
  drop a comparison without anyone noticing, which is what this harness guards against.
- **Several edits in one variant, one making a check speak on trees where it is silent by design** —
  the setup file exists only on the template's trees, so the edit that deletes it would not apply to
  the derived ones.
- **No variants, the pinned trees only** — the cheapest, but a rule that never fires agrees with
  the bash on a clean tree.
- **Committed failing repositories in the corpus** — real trees, but each needs a repository kept
  red on purpose; [TEST-fixtures-keep-own-home](TEST-fixtures-keep-own-home.md) keeps committed
  repositories out of this one.
- **Corpus repositories on any release** — wider, but each earlier release's checks would need
  rule IDs of their own for behaviour the maintainer leaves out of scope.
- **Parity in CI per pull request and weekly, not in the pre-push hook** — faster pushes, but a job
  outside the gate breaks the lists NUC-checks-are-bash §5 holds together, and a ticket could be
  handed off unproved.
- **Corpus at moving branches** — a commit elsewhere would turn this repository red; pinned
  commits keep a red run a change of this repository.
- **Comparing raw output** — the bash and `nuc` word their findings differently by design (G-6);
  compared raw, every finding would differ.
- **Pin the last runner at a tag of its own, such as v0.14.6** — the old clause would hold. But
  the template would ship a release that only exists to be pinned, and its maintainer chose one
  cut.
- **Test the list of v0.15.0 without the corpus, by unit and contract tests alone** — no change of
  the harness. But the changes of the GitHub adapter after v0.14.5 would have no oracle, and the
  list no comparison with its runner on a real tree.
- **A release branch of one commit, without a hand-off** — what TEST-parity-tag-merges-last-runner
  decided. But NUC-main-only-via-pr §8 asks each branch for a hand-off at its head, and the release
  would be the one change the template ships without it.
- **Any branch of commits on the pin, the last a hand-off** — looser. But the commits between
  would go unread, as with a loose merge.
- **Move the lock in a commit on the template's `main` before the tag** — the five changes would
  stand. But the pin would have to move again, and the freeze it guards would move with it.
- **A tag on a commit with the pin as its one parent** — what TEST-parity-corpus-pins-last-runner
  decided. But the template tags the merge commit of a pull request, and a commit on `main` is
  refused, so no such tag can be made.
- **A merge whose first parent is the pin and whose tree is the variant, the second parent
  unread** — looser. But a release branch of several commits would pass, and the commits between
  would go unread.
- **Either a merge or a commit of one parent** — both forms. But the template's rules make only
  the merge, and a second form is a case to test that never occurs.
- **Pin the last runner by commit, without a check of the tag** — simpler. But a template `main`
  that moves after the pin would tag a release whose list `nuc` never compared.

## Sources / Prior art

- The template's checks, sensors, and hooks at its release tags, the oracle.
- `scripts/check-parity.sh` and its tables beside the corpus: `tests/parity/corpus.toml`, the
  variants of `tests/parity/variants.tsv`, and the map of `tests/parity/normalize.tsv`.
- The `cost` of each entry of `tests/parity/corpus.toml`, the seconds one comparison of a tree
  takes. At the decision: about 6.6 to 8.7 for the template trees, 7.7 to 10.3 for the derived ones,
  and 32.4 for mbrigl/opamp-fleet.
- The releases the README of each derived repository's `main` names, read on 2026-12-20: v0.14.2
  for hivevm/nectar, hivevm/ocelli, and mbrigl/opamp-fleet.
- Mutation testing, which changes code to show a test fails on it; the variants change the input
  to show a check fires on it.

## Consequences

- Positive: parity is a fact a check decides, on trees where each rule fires as well as where it
  passes (Q-2); the pins and the committed edits make a red run reproducible.
- Positive: the trees of v0.11.0 to v0.14.1 leave the corpus, but for the hooks' tree, and with
  them their variants and the runs of the sensor, gate, and branch scenarios, and of the hook
  scenarios on v0.11.0. The rules lose the
  behaviours of releases before v0.14.2, together with their tests.
- Negative / trade-offs: the derived repositories move from v0.11.x to v0.14.2, whose bash checks
  run longer on a tree: the template tree's `cost` in `tests/parity/corpus.toml` is 8.65 at v0.14.2
  against 6.72 to 6.79 at v0.11.x.
  Only a measured run tells the whole gain.
- Negative / trade-offs: the corpus keeps one tree under the floor, which the harness treats apart.
  A reader must not take it for a pin left behind.
- Negative / trade-offs: a project on a release before v0.14.2 that runs `nuc` anyway is refused,
  not compared. The maintainer accepts that, since no such project runs `nuc`.
- Negative / trade-offs: the pre-push hook needs the network until the cache is filled, and is
  slower by the corpus and its variants. The harness runs its comparisons in parallel, one job per
  processor or as many as `PARITY_JOBS` names, and replays their outputs in the order of the corpus
  and the variants; every run computes every tree and variant anew, so nothing is skipped by a
  cache of results. The harness runs on Linux only, where the bash runs. The normalization table
  and the edits are code to maintain, and a mistake in either can hide a difference both sides
  share.
- Positive: the list of a release without scripts is held to its last runner, entry by entry,
  and the pin of the last runner guards the freeze once the tag exists (Q-2).
- Negative / trade-offs: the release of a version without scripts is one commit and its hand-off
  on a branch of its own, merged by its pull request. A release branch of any other shape fails the
  check of its tag.
- Negative / trade-offs: the harness names the digest of the Feature of the first `nuc` that
  carries the list. It moves when hivevm/features publishes that `nuc` anew.
- Negative / trade-offs: until the tag exists, a pin of `main` can lead the release. Where the
  template's `main` moves, the pin moves in a pull request before `nuc` releases.
- Follow-ups: moving the pins with each template release; moving the floor again once no project
  of the corpus carries v0.14.2; retiring the hook scenarios, and with them the hooks' tree, when
  the hooks of `nuc` change in a way no bash hook can compare; retiring the harness after the
  switch-over.

## Enforcement

The harness's own self-test, `scripts/test-check-parity.sh`, must cite this ADR with a `Verifies:`
marker. It must check each of the following:

- A pair of outputs that differ in one finding fails.
- A pair that differs in one exit status fails.
- A pair with one unknown bash message fails.
- A pair that agrees passes.
- A corpus entry whose tree names a release before v0.14.2 fails, unless it is the hooks' entry.
- A corpus entry whose tree names v0.14.2 is compared.
- The hooks' entry at v0.11.1 runs the hook scenarios alone; at another release it fails, and so
  does a second entry with the key `hooks = true`.
- A variant that applies is compared, and so is one that names only the trees it applies to.
- An entry with `last-runner` is compared with its README naming that release.
- On its variant without scripts, an entry of the list whose verdict differs from the runner's
  fails, and no bash runs there.
- Where the tag of that release exists, a tag on a commit of one parent fails. So does a merge
  whose first parent is not the pin. So does one whose second parent is no hand-off on a release
  commit whose one parent is the pin. So does a tag where one of the three trees differs from
  that variant, the lock of the Dev Container included. A tag that does not exist yet passes.
- A second entry with `last-runner` of the same release fails.

It must check that each of the following fails:

- a variant that does not apply to one of the trees;
- one that does not apply to a tree it names;
- one that names a tree the corpus lacks;
- one that does not make its rule fire;
- a ported rule without a variant;
- a variant that reaches outside its copy.

The rule `checks/declared` of `nuc` holds that the job `checks` runs the declared check of the
harness through `nuc gate --ci`. The review holds that the second workflow runs
`scripts/check-parity.sh --shard`, since `not_gates` names it
([OPS-toolchain-checks-declared-for-gate](OPS-toolchain-checks-declared-for-gate.md)). The review
holds the required checks of its shards too.
