# TEST-parity-corpus-from-v0-11: A parity harness compares `nuc` with the bash scripts on the pinned trees of a corpus of releases v0.11.0 and later and on variants derived from those trees, each on the trees it is for, as a required check that fails on any difference

- **Status:** ⚪ superseded by TEST-parity-corpus-v0-14-2
- **Date:** 2026-12-21
- **Deciders:** Markus Brigl
- **Applies to:** `tests/parity/`, its manifest `tests/parity/corpus.toml`, the variants kept beside it, `scripts/check-parity.sh`, its job in `.github/workflows/parity-and-platforms.yml`, and the map from bash messages to rule IDs

## Context

The strategy ports the bash scripts one by one, each proved against the bash of the matching
template release, on the template and on derived repositories (*Strategy*). Q-2 asks for zero
differences in findings and exit status on every repository of the corpus, for every ported
check, hook, and script; G-1 and G-2 state the same for `nuc check` and the hooks. A ticket of
the port is done only when the harness shows no difference. The bash scripts carry no rule IDs,
so their output has to be mapped onto the IDs of `nuc` before it can be compared (G-6).
[NUC-checks-are-bash §5](NUC-checks-are-bash.md) keeps the checks, `scripts/check-all.sh`, and the
required checks one list.

The trees of the corpus as pinned pass every check, so agreement there shows only that both pass a
clean tree: a ported rule that never fires would agree as well. Each rule is therefore compared
where it fires. Not every variant fits every tree of the corpus. Some checks are silent on some
trees by design: some checks of `check-docs.sh` report nothing while `TEMPLATE-SETUP.md` exists, and
the template's own trees carry it. No edit makes such a check fire there, so with every variant on
every tree those checks could bring no variant at all.

All of this was first decided with a corpus of template releases v0.5.0 and later. Now the corpus
starts at template release v0.11.0. The maintainer decided the new floor on 2026-12-13:

- Projects run the checks, sensors, and hooks of `nuc` only from template release v0.12.0 on, the
  first whose hooks are the shims of `nuc`. A project on an earlier release runs the template's own
  bash scripts. Its one use of `nuc` is `nuc upgrade`, which takes up v0.12.0 from v0.9.0 to
  v0.11.1 ([API-upgrade-by-blob-toml-optional](API-upgrade-by-blob-toml-optional.md)). So no
  project that runs the checks of `nuc` loses a comparison it relies on, and Q-6 holds.
- Every derived repository of the corpus is on v0.11.0 or later on its `main`: hivevm/nectar and
  hivevm/ocelli on v0.11.0, mbrigl/opamp-fleet on v0.11.1. Their pins moved there from commits of
  v0.6.1.
- Before this decision, the parity job was the slowest check, about 800 to 1000 seconds a push. The
  template trees from v0.5.0 to v0.10.0 and this repository on v0.7.0 were eleven of the nineteen
  pinned trees. The scenarios of the sensors, the hooks, and the branch commands ran on each
  template tree.
- The rules of `nuc` carried a branch for each release at which a bash check changed since v0.5.0,
  with tests and variants for each. A rule checks v0.11.0 as v0.10.0, so the floor keeps one
  behaviour per rule below v0.12.0.

## Decision

We will decide parity by a harness that runs the bash scripts and `nuc` on two kinds of input. One
is the pinned trees of a corpus of template releases v0.11.0 and later. The other is variants
derived from those trees by committed edits. It compares their normalized findings and exit status
and fails on any difference. `scripts/check-parity.sh` runs it as a required job on Linux, and from
`scripts/check-all.sh` outside CI.

1. **Corpus.**
   - `tests/parity/corpus.toml` lists each repository by URL and commit SHA.
   - It pins the template at the commit of a release tag, and derived repositories at fixed
     commits of their `main`.
   - A pull request moves a pin.
   - Each pinned tree must carry template release v0.11.0 or later.
   - The harness must refuse an entry whose tree names an earlier release or none, and must never
     compare it.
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
- which derived repositories of v0.11.0 or later form the corpus, moved by pull requests;
- when the harness is retired, once the bash leaves the template;
- the release before which `nuc` itself refuses a tree, which
  [API-releases-decided-new-hooks-off](API-releases-decided-new-hooks-off.md) decides.

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.5.0** — what this record decided first, on 2026-10-31. Every release a
  project ever carried stays compared. But no project runs `nuc` on those releases, and their trees,
  variants, and scenarios make up most of the slowest check.
- **The floor at v0.12.0, the first release whose projects run `nuc`** — the fewest trees. But the
  derived repositories of the corpus are on v0.11.x and would leave it. The trees of v0.11.0 and
  v0.11.1 are the last whose hooks are bash, and the hook scenarios would have no tree left.
  `nuc upgrade` takes a project from v0.9.0 to v0.11.1 up to v0.12.0, and `nuc check` shows such a
  project on v0.11.x where it stands.
- **Keep the derived repositories at their v0.6.1 pins** — no pin to move. But a pin below the
  floor is refused, so they would leave the corpus, and no derived tree of a template release
  would stay but this repository's.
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
  red on purpose; [TEST-fixtures-with-own-home](TEST-fixtures-with-own-home.md) keeps committed
  repositories out of this one.
- **Corpus repositories on any release** — wider, but each earlier release's checks would need
  rule IDs of their own for behaviour the maintainer leaves out of scope.
- **Parity in CI per pull request and weekly, not in the pre-push hook** — faster pushes, but a job
  outside `scripts/check-all.sh` breaks the lists NUC-checks-are-bash §5 holds together, and a
  ticket could be handed off unproved.
- **Corpus at moving branches** — a commit elsewhere would turn this repository red; pinned
  commits keep a red run a change of this repository.
- **Comparing raw output** — the bash and `nuc` word their findings differently by design (G-6);
  compared raw, every finding would differ.

## Sources / Prior art

- The template's checks, sensors, and hooks at its release tags, the oracle.
- `scripts/check-parity.sh` and its tables beside the corpus: `tests/parity/corpus.toml`, the
  variants of `tests/parity/variants.tsv`, and the map of `tests/parity/normalize.tsv`.
- The `cost` of each entry of `tests/parity/corpus.toml`, the seconds one comparison of a tree
  takes. At the decision: about 0.4 to 1.1 for the template trees up to v0.9.1, and about 6 to 9 for
  those from v0.10.0 on and for this repository on v0.11.0 and v0.12.0.
- The releases the README of each derived repository's `main` names, checked by the maintainer on
  2026-12-13: hivevm/nectar v0.11.0, hivevm/ocelli v0.11.0, mbrigl/opamp-fleet v0.11.1.
- Mutation testing, which changes code to show a test fails on it; the variants change the input
  to show a check fires on it.

## Consequences

- Positive: parity is a fact a check decides, on trees where each rule fires as well as where it
  passes (Q-2); the pins and the committed edits make a red run reproducible.
- Positive: eleven pinned trees leave the corpus, and with them their variants and the runs of the
  sensor, hook, and branch scenarios on each template tree among them. The rules lose the
  behaviours of releases before v0.11.0, together with their tests.
- Negative / trade-offs: the derived repositories move from v0.6.1 to v0.11.x, whose bash checks
  run about ten times longer on a tree. The comparisons of trees gain less than the count of trees
  suggests. The scenarios gain most. Only a measured run tells the whole gain.
- Negative / trade-offs: a project on a release before v0.11.0 that runs `nuc` anyway is refused,
  not compared. The maintainer accepts that, since no such project runs `nuc`.
- Negative / trade-offs: the pre-push hook needs the network until the cache is filled, and is
  slower by the corpus and its variants. The harness runs its comparisons in parallel, one job per
  processor or as many as `PARITY_JOBS` names, and replays their outputs in the order of the corpus
  and the variants; every run computes every tree and variant anew, so nothing is skipped by a
  cache of results. The harness runs on Linux only, where the bash runs. The normalization table
  and the edits are code to maintain, and a mistake in either can hide a difference both sides
  share.
- Follow-ups: moving the pins with each template release; moving the floor again once no project
  of the corpus carries v0.11.x; retiring the harness after the switch-over.

## Enforcement

The harness's own self-test, `scripts/test-check-parity.sh`, must cite this ADR with a `Verifies:`
marker. It must check each of the following:

- A pair of outputs that differ in one finding fails.
- A pair that differs in one exit status fails.
- A pair with one unknown bash message fails.
- A pair that agrees passes.
- A corpus entry whose tree names a release before v0.11.0 fails.
- A corpus entry whose tree names v0.11.0 is compared.
- A variant that applies is compared, and so is one that names only the trees it applies to.

It must check that each of the following fails:

- a variant that does not apply to one of the trees;
- one that does not apply to a tree it names;
- one that names a tree the corpus lacks;
- one that does not make its rule fire;
- a ported rule without a variant;
- a variant that reaches outside its copy.

The rule `github/check-lists` of
[`scripts/host/github/check-github.sh`](../../scripts/host/github/check-github.sh) holds that
`scripts/check-all.sh` runs each script of the second workflow
([OPS-parity-and-platforms-run-apart](OPS-parity-and-platforms-run-apart.md)). The review holds the
required checks of its shards.
