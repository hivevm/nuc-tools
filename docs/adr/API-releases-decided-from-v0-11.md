# API-releases-decided-from-v0-11: A project's `nuc.toml` names the minimum `nuc` and the rules turned on, the template release ships both, each rule checks the tree as the bash check of the release its README names from v0.11.0 on, `nuc` refuses an earlier release, and the hooks run on defaults without it

- **Status:** ⚪ superseded by API-releases-decided-new-hooks-off
- **Date:** 2026-12-17
- **Deciders:** Markus Brigl
- **Applies to:** the format of `nuc.toml`, how `nuc` loads it and the README's `Template release` line, every rule's default state, every rule whose bash check differs between template releases, the earliest release `nuc check`, `nuc sense`, `nuc branch`, and `nuc hook` decide, the trees `tests/parity/corpus.toml` pins for each such release, and how `nuc hook` reads both
- **Supersedes:** [API-version-coupling-hook-defaults](API-version-coupling-hook-defaults.md)

## Context

The template keeps the rules; the tool decides only what is mechanical and states no rule of its own
(*Non-Goals*). The template and its derived projects are coupled to `nuc` by a minimum version in
their `nuc.toml` (*Constraints*). A tool update never turns a green project red: a new check ships
off, and only a template release turns it on (Q-6). A missing or too old binary fails closed with a
message naming how to install it (G-5), and nothing passes when it could not decide (Q-1).
[NUC-releases-are-semver-tags §4](NUC-releases-are-semver-tags.md) has every repository name its
release in the `Template release` line of its README, whose form the template's rule
`docs/template-release` holds. `nuc upgrade` needs that release as its starting point (G-4).

A derived project gets the findings of the bash checks of the template release it carries (G-1).
Template releases change those checks, and the projects do not move at once. A rule that follows
only one release reports false findings on the trees of another, or passes what that release
fails. A rule ID stays stable (G-6). The bash hooks read neither `nuc.toml` nor the release line,
and the fixtures of the template's hook self-test carry neither. The maintainer decided that a hook
works without `nuc.toml`, on defaults
([API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md)).

[API-version-coupling-hook-defaults](API-version-coupling-hook-defaults.md) decided all of this with
v0.5.0 as the earliest release the rules port. This ADR restates that decision in full and changes
one point: the earliest release `nuc` decides is v0.11.0. The maintainer decided it on 2026-12-13:

- Projects run the checks, sensors, and hooks of `nuc` only from template release v0.12.0 on. A
  project on an earlier release runs the template's own bash scripts. Its one use of `nuc` is
  `nuc upgrade`, which takes up v0.12.0 from v0.9.0 to v0.11.1
  ([API-upgrade-by-blob-toml-optional](API-upgrade-by-blob-toml-optional.md)) and keeps its own
  bound. So no project that runs `nuc` turns red, and Q-6 holds.
- The rules carry a branch for each release at which a bash check changed from v0.5.0 on: v0.6.0,
  v0.6.1, v0.7.0, v0.8.0, v0.9.0, and v0.10.0. The sensors and the hooks carry more. Every rule
  checks v0.11.0 as v0.10.0, so from v0.11.0 on a rule has one behaviour below v0.12.0.
- The parity corpus starts at v0.11.0
  ([TEST-parity-corpus-from-v0-11](TEST-parity-corpus-from-v0-11.md)), so no tree would compare a
  branch for an earlier release.

`nuc sense` reports as the sensor of the release the tree carries "as the rules do"
([API-sensor-cores-ask-the-shell](API-sensor-cores-ask-the-shell.md)), and `nuc branch` acts as the
script of that release "as `nuc sense` does"
([API-branch-commands-keep-remote-hooks](API-branch-commands-keep-remote-hooks.md)). The
maintainer decided on 2026-12-13 that both follow the floor of the rules through these references,
without successors, and this ADR states the floor for both. The sensor ADR also has
`tests/parity/releases.tsv` name the releases at which each sensor changed, and the corpus pin a
tree of each. Both clauses read "from v0.11.0 on" under this floor.

The predecessor named a follow-up: how `nuc upgrade` moves the README line and `nuc.toml` together.
[API-upgrade-by-blob-toml-optional](API-upgrade-by-blob-toml-optional.md) decides it since, so this
ADR names it no more.

## Decision

We will have each project's `nuc.toml` name the minimum `nuc` and the rules turned on, both shipped
by the template release. `nuc` reads the release the project carries from the README's `Template
release` line. Each rule checks the tree as the bash check of that release does, from v0.11.0 on.
`nuc` refuses a tree whose release it cannot place. `nuc hook` alone runs without `nuc.toml`, on
defaults.

1. **`nuc.toml`** lies at the root of the repository. It holds the minimum version of `nuc` and the
   list of rule IDs turned on.
2. **Default.** A rule is off until the `nuc.toml` of a template release lists its ID. An update of
   `nuc` alone turns nothing on.
3. **Fail closed.** `nuc` must stop with a non-zero exit and a message naming how to install or
   update it in each of these cases:
   - `nuc.toml` is missing or unreadable;
   - its minimum version is above the running one;
   - it lists a rule ID this `nuc` does not know.

   The shim that hands the hook over reports a missing binary.
4. **Template release.** `nuc` reads the first `Template release` line of `README.md`, as the
   template's check `docs/template-release` reads it. `nuc.toml` does not repeat it. The value is a
   `vX.Y.Z` tag at its start, or `unreleased`.
5. **The floor.** v0.11.0 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, and `nuc branch` must refuse every tree whose README names an
     earlier release, with exit 2.
   - They refuse it whichever rules `nuc.toml` turns on.
   - A rule knows no behaviour of a release before v0.11.0.
6. **The behaviour.** A rule knows the releases from v0.11.0 on at which its bash check changed. It
   checks a tree as the latest of them at or before the release the tree carries. It checks a tree
   of v0.11.0 as the bash check of v0.11.0 does. A rule whose bash check never changed from v0.11.0
   on does not read the release.
7. **A later release.** `nuc` checks a release newer than any it knows as the newest one it knows.
   The `nuc.toml` of a release that changes a check raises its minimum to a `nuc` that ports the
   change.
8. **`unreleased`.** `nuc` checks it as the newest release it knows.
9. **Not decided.**
   - `nuc` refuses a tree without a `README.md`, whatever rules are turned on.
   - It refuses a tree whose README has no `Template release` line, or a line that names no
     release, unless `docs/template-release` is turned on.
   - With that rule on, the rule fails the run with the finding the bash reports. A rule that reads
     the release then reports only the findings it reports on every release it knows. No release
     takes those findings back.
10. **The corpus.** The parity corpus pins a tree of v0.11.0, and a tree of each later release at
    which a ported check changed.
11. **Hooks.** `nuc hook` departs from the clauses above in these points only, stated here and
    nowhere else:
    - **Without `nuc.toml`:** every `hook/` rule is on and there is no minimum. Clause 3 does not
      refuse the missing file, and clause 2 does not keep the `hook/` rules off.
    - **With `nuc.toml`:** clause 3 holds in full. An unreadable file, a minimum above the running
      `nuc`, and an unknown rule ID each exit 2. Its list governs the `hook/` rules.
    - **The release:** clauses 5 and 9 do not hold. Where the README or its release line is missing
      or names no release, a hook decides as the newest release `nuc` knows.
    - A hook decides a release before v0.11.0 as v0.11.0. A hook refuses nothing for the release.
      The rule `docs/template-release` gates the line.
    - The release a hook decides as is the release each clause of the hook contract names.
    - The reference shims of [API-hook-contract-keyed-shims](API-hook-contract-keyed-shims.md)
      report the missing binary.

**Out of scope:**

- the field names and the rest of the format of `nuc.toml`, which
  [API-command-line-with-sense](API-command-line-with-sense.md) decides;
- options a rule may take;
- the shims themselves, which API-hook-contract-keyed-shims decides;
- how `nuc upgrade` moves a project between releases, and the earliest release it takes up from,
  which [API-upgrade-by-blob-toml-optional](API-upgrade-by-blob-toml-optional.md) decides (G-4).

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.5.0** — what API-version-coupling-hook-defaults decided, accepted on
  2026-11-06. A project on any release from v0.5.0 on gets the findings of its own release. But no
  such project runs `nuc`, and every rule, sensor, and hook carries branches, tests, and corpus
  trees for releases nobody checks with it.
- **The floor at v0.12.0, the first release whose projects run `nuc`** — one behaviour fewer for
  the rules that changed at v0.12.0. But the derived repositories of the corpus are on v0.11.x.
  A project on v0.11.x runs `nuc upgrade` to take up v0.12.0, and `nuc check` on its tree shows
  where it stands. The last bash hooks, those of v0.11.x, would have no tree to compare.
- **The floor for the rules that read the release alone** — what the predecessor decided: `nuc
  check` refused an early tree only when a rule turned on read the release. But a tree `nuc` does
  not decide would then pass under a configuration of rules that ignore the release, and the
  maintainer chose one refusal for every tree.
- **The floor for `nuc check` alone** — no word on the other commands. But the sensors and the
  branch commands would keep their branches for v0.5.0 to v0.10.0, and their scenarios would keep
  needing trees of those releases.
- **`nuc upgrade` under the floor too** — one floor for every command. But `nuc upgrade` reads the
  old release by its blobs and decides no rule of it. The take-up of v0.12.0 from v0.9.0 to
  v0.11.1 is the one that puts a project on `nuc`. Its ADR keeps its own bound, so nothing it does
  changes here.
- **A refusal by the hooks below the floor** — one rule for every command. But a hook refuses or
  passes a commit; a refusal there blocks the project's work, where the hook of a later release
  passes.
- **The template release in `nuc.toml` as well** — easier to parse, but two statements of one fact
  in the same repository, free to drift apart.
- **A table in `nuc` from template release to the rules turned on** — the tool would decide which
  rules hold, which the non-goals exclude.
- **New rules on by default** — a tool update could turn a green project red, against Q-6.
- **A new rule ID for each changed bash check** (`docs/adr-supersessions-2`). No rule would read
  the release. But the ID of the same rule would change with every release that touches its check,
  against G-6, and `nuc explain` would have to tell the two apart.
- **The hooks under the same clauses as every command** — the first coupling of the versions,
  accepted on 2026-10-31. Every project and every fixture without `nuc.toml` would refuse every
  commit, and hook parity could not hold.

## Sources / Prior art

- [API-version-coupling-hook-defaults](API-version-coupling-hook-defaults.md), the decision this
  ADR restates.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.
- [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html): comparing the running version with the
  minimum.
- `tests/parity/releases.tsv`: the releases at which each ported check and sensor changed, and the
  reasons a rule checks some of them alike; from v0.11.0 on, only v0.11.0, v0.11.1, v0.12.0, and
  v0.12.1 appear there, and only for the sensors and the rules of v0.12.0.
- The `nuc.toml` of template release v0.12.0, which lists `docs/adr-numbering`,
  `docs/inherited-adrs`, and `docs/no-draft-on-main`, as the cached tree of the parity corpus holds
  it.
- ESLint and Clippy, from memory and not checked here: both keep a rule's ID stable and gate
  changed behaviour behind configuration. Here the carried release plays that part.

## Consequences

- Positive: which checks hold stays the template's decision, carried by its release (Q-6). Every
  case in which `nuc` cannot know what to check stops it (G-5, Q-1). The release is stated once.
  One `nuc` checks every project of the corpus by the release it carries, and a rule keeps its ID
  across releases.
- Positive: each rule, sensor, and hook keeps one behaviour below v0.12.0. The branches, unit
  tests, and corpus trees of v0.5.0 to v0.10.0 can go. A table of the rules per release, as
  `nuc gate` needs one, has two rows: v0.11.x and v0.12.0 on.
- Negative / trade-offs: three rules, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, report nothing on any release `nuc` decides. The bash of v0.9.0 dropped
  their checks with the numbered record. The `nuc.toml` of v0.12.0 still lists them, so their IDs
  stay known, and a reader must not take them for dead code to delete.
- Negative / trade-offs: a project on a release before v0.11.0 that runs `nuc check`, `nuc sense`,
  or `nuc branch` gets exit 2 where it got findings. Its hooks decide as v0.11.0, not as its bash
  hooks do: `pre-commit` asks for the documentation check off `main`, which the bash hooks before
  v0.9.0 never ran.
- Negative / trade-offs: the hook contract in force says that `pre-commit` answers 0 there on a tree
  before v0.9.0. Under clause 11 no hook decides such a release any more. A successor of the hook
  contract drops that answer and its test.
- Negative / trade-offs: the hooks and the checks read `nuc.toml` differently, and a hook runs on a
  tree `nuc check` refuses. `nuc` parses one line of a Markdown file. A project can edit its own
  `nuc.toml` and turn a rule off, as it can edit its bash today. A rule that changed carries both
  behaviours, together with tests and corpus trees for each. Without `docs/template-release` turned
  on, a tree with no readable release line is not decided by the rules that read it, so it exits 2
  rather than 1.
- Follow-ups: when no derived project carries v0.11.x any more, the floor can move again; the
  successor of the hook contract without the answer before v0.9.0.

## Enforcement

Tests must cite this ADR with a `Verifies:` marker and run `nuc check` on fixtures in each of these
cases. Each checks that it exits non-zero with the message:

- `nuc.toml` missing;
- `nuc.toml` unreadable;
- a higher minimum;
- an unknown rule ID.

One with a rule known to `nuc` but not listed checks that the rule reports nothing.

Others, in `tests/hooks.rs`, must run `nuc hook` and check each of the following:

- without `nuc.toml` and without a release line, it decides as the newest release with every
  `hook/` rule on;
- with a `nuc.toml` listing no `hook/` rule, it exits 0;
- with an unreadable `nuc.toml`, a higher minimum, and an unknown rule ID, it exits 2;
- with a release before v0.11.0, it decides as v0.11.0.

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- a rule checks a tree of each release at which its bash check changed as that bash check does;
- `nuc check`, `nuc sense`, and `nuc branch` refuse a tree of v0.10.0 with exit 2, whichever rules
  are turned on, a configuration with no rule that reads the release among them;
- `nuc check` decides a tree of v0.11.0;
- `nuc` refuses a tree whose release it cannot place.

`tests/releases.rs` fails on a rule of `tests/parity/releases.tsv` that does not read the release
and whose bash check changed at a release from v0.11.0 on. A reason of its row covering that
release lets it pass. The parity harness runs the template at v0.11.0 and at each later release at
which a ported check changed ([TEST-parity-corpus-from-v0-11](TEST-parity-corpus-from-v0-11.md)).
