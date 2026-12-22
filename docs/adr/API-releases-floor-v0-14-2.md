# API-releases-floor-v0-14-2: A project's `nuc.toml` names the minimum `nuc` and the rules turned on, the template release ships both, each rule checks the tree as the bash check of the release its README names from v0.14.2 on, `nuc` refuses an earlier release, and the hooks run on defaults without it, a `hook/` rule added later off until `nuc.toml` lists it

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the format of `nuc.toml`, how `nuc` loads it and the README's `Template release` line, every rule's default state, every rule whose bash check differs between template releases, the earliest release `nuc check`, `nuc sense`, `nuc branch`, and `nuc hook` decide, the trees `tests/parity/corpus.toml` pins for each such release, and how `nuc hook` reads both
- **Supersedes:** [API-releases-from-v0-14-2](API-releases-from-v0-14-2.md)

## Context

API-releases-from-v0-14-2 decided what follows. Its clause 11 said that a hook reads the README
only where a `hook/` rule turned on needs the release.
[API-hook-checks-without-runner](API-hook-checks-without-runner.md), decided after it, has a hook
read the README in a tree without a runner as well, where the hook would have a check run. The
code does both. The survey of the design revision of 2026-12-22 found the clause stale, and on
that day the human decided that the record says what the code does. This record restates
API-releases-from-v0-14-2 with that bullet of clause 11 changed, and nothing else.

This record couples each project to `nuc` by the `nuc.toml` its template release ships, and decides
the floor of v0.14.2. `nuc hook` runs without `nuc.toml` on defaults. At first, every `hook/` rule
was on there. The maintainer decided that so the template's hook self-test and every fixture without
`nuc.toml` keep working as the bash hooks did.

[API-hook-fixups-v0-14-2](API-hook-fixups-v0-14-2.md) adds a `hook/` rule that
no bash hook has, `hook/push-fixups`. On defaults it would be on wherever `nuc.toml` is missing.
A repository that runs the shims without `nuc.toml` would then refuse a push after an update of
`nuc` alone, under an unchanged configuration. That breaks Q-6: a new check ships off, and only a
template release turns it on. The maintainer decided on 2026-12-16 that the rule ships off and
refuses only where `nuc.toml` lists it.

So clause 11 departs from the first decision in one point: the defaults without `nuc.toml` turn on
the `hook/` rules that port a bash hook, and no `hook/` rule added later.

The other reasons stand as before: the template keeps the rules (*Non-Goals*), a binary that is too
old fails closed, and without one a shim guards `main` alone (G-5), nothing passes when it could not
decide (Q-1), a rule ID stays stable (G-6), and a derived project gets the findings of the bash
checks of its release (G-1).

All of this was decided with the floor at v0.11.0, and this ADR keeps that decision but for the
floor. Its follow-up said the floor can move when no derived project carries v0.11.x any more. On
2026-12-20 each project that runs `nuc` carried v0.14.2 on its `main`: nectar, ocelli, forager,
comb, brood, opamp-fleet, imedge, and this repository. The maintainer decided that day to move the
floor to v0.14.2. Clauses 5, 6, 10, and 11 and the Enforcement name it; nothing else here
changes. A hook now decides a tree before v0.14.2 as v0.14.2, so `hook/push-fixups` also judges a
tree of v0.12.x, which API-hook-fixups-v0-14-2 records.

The floor costs. Each rule, sensor, and hook that changed between v0.11.0 and v0.14.2 carries a
branch for each behaviour, with unit tests and a tree in the parity corpus. Sixteen of the corpus's
seventeen trees carry a release before v0.14.2, the derived projects pinned at commits of v0.11.x
and v0.12.0 among them. The parity job is the longest of the checks the gate runs side by side.

## Decision

We will have each project's `nuc.toml` name the minimum `nuc` and the rules turned on, both shipped
by the template release. `nuc` reads the release the project carries from the README's
`Template release` line. Each rule checks the tree as the bash check of that release does, from
v0.14.2 on. `nuc` refuses a tree whose release it cannot place. `nuc hook` alone runs without
`nuc.toml`, on defaults.

1. **`nuc.toml`** lies at the root of the repository. It holds the minimum version of `nuc` and the
   list of rule IDs turned on.
2. **Default.** A rule is off until the `nuc.toml` of a template release lists its ID. An update of
   `nuc` alone turns nothing on.
3. **Fail closed.** `nuc` must stop with a non-zero exit and a message naming how to install or
   update it in each of these cases:
   - `nuc.toml` is missing or unreadable;
   - its minimum version is above the running one;
   - it lists a rule ID this `nuc` does not know.

   The shim decides a missing binary, as clause 11 says.
4. **Template release.** `nuc` reads the first `Template release` line of `README.md`, as the
   template's check `docs/template-release` reads it. `nuc.toml` does not repeat it. The value is a
   `vX.Y.Z` tag at its start, or `unreleased`.
5. **The floor.** v0.14.2 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, and `nuc branch` must refuse every tree whose README names an
     earlier release, with exit 2.
   - They refuse it whichever rules `nuc.toml` turns on.
   - A rule knows no behaviour of a release before v0.14.2.
6. **The behaviour.** A rule knows the releases from v0.14.2 on at which its bash check changed. It
   checks a tree as the latest of them at or before the release the tree carries. It checks a tree
   of v0.14.2 as the bash check of v0.14.2 does. A rule whose bash check never changed from v0.14.2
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
10. **The corpus.** The parity corpus pins a tree of v0.14.2, and a tree of each later release at
    which a ported check changed.
11. **Hooks.** `nuc hook` departs from the clauses above in these points only, stated here and
    nowhere else:
    - **Without `nuc.toml`:** there is no minimum, and clause 3 does not refuse the missing file.
      Every `hook/` rule that ports a bash hook is on, and clause 2 does not keep it off. These
      are the ten rules of `nuc` 0.3.1.
    - **A `hook/` rule added later** ships off, as clause 2 decides for every rule. It runs only
      where `nuc.toml` lists it, with or without a release line. `hook/push-fixups` is one.
    - **With `nuc.toml`:** clause 3 holds in full. An unreadable file, a minimum above the running
      `nuc`, and an unknown rule ID each exit 2. Its list governs the `hook/` rules.
    - **The release:** clauses 5 and 9 do not hold. Where the README or its release line is missing
      or names no release, a hook decides as the newest release `nuc` knows.
    - A hook reads the README where a `hook/` rule turned on needs the release to decide. In a
      tree with `nuc.toml` and no runner, it reads it where the hook would have a check run, as
      API-hook-checks-without-runner decides. It reads it nowhere else.
    - Where a hook cannot read the README, it exits 2 (Q-12). Such a README has a link that leads
      outside the repository, a NUL byte, or a read that fails.
    - A hook decides a release before v0.14.2 as v0.14.2. Apart from the README it cannot read, a
      hook refuses nothing for the release. The rule `docs/template-release` gates the line.
    - The release a hook decides as is the release each clause of the hook contract names.
    - The reference shims of [API-hook-contract-without-nuc](API-hook-contract-without-nuc.md)
      report the missing binary, or pass without a word, as that ADR says.

**Out of scope:**

- the field names and the rest of the format of `nuc.toml`, which
  [API-command-line-and-exits](API-command-line-and-exits.md) decides;
- options a rule may take;
- the shims themselves, which API-hook-contract-without-nuc decides;
- how `nuc upgrade` moves a project between releases, and the earliest release it takes up from,
  which [API-upgrade-from-v0-14-2](API-upgrade-from-v0-14-2.md) decides (G-4).

## Latitude

None.

## Alternatives considered

- **A hook reads the README only where a `hook/` rule turned on needs the release** — what
  API-releases-from-v0-14-2 said. A tree without a runner passes a hook without its check only
  where the README names a release that ships a runner, so the hook has to read it there too.
- **Every `hook/` rule on without `nuc.toml`** — what this record decided on 2026-12-13, with every
  other clause of this one. A `hook/` rule that no bash hook has would turn on with an update of
  `nuc` alone, against Q-6.
- **Turn the new rule on without `nuc.toml` only from a template release that lists it** — the
  release line would stand in for `nuc.toml`, but a tree without `nuc.toml` carries no list to
  read, and `nuc` would keep a table from release to rules, which the non-goals exclude.
- **Keep the floor at v0.11.0** — what this record decided on 2026-12-13. A project on any release
  from v0.11.0 on gets the findings of its own release. But no project that runs `nuc` carries one
  before v0.14.2, and every rule, sensor, and hook carries branches, tests, and corpus trees for
  twelve releases nobody checks with it.
- **The floor at v0.14.0, the first release of its minor** — one floor per minor of the template.
  But v0.14.1 and v0.14.2 changed checks `nuc` ports, the reading of fences and of the review
  binding among them, so two more behaviours would stay for releases no project carries.
- **Keep the floor at v0.5.0** — what this record decided on 2026-11-06. A project on any release
  from v0.5.0 on gets the findings of its own release. But no such project runs `nuc`, and every
  rule, sensor, and hook carries branches, tests, and corpus trees for releases nobody checks with
  it.
- **Only the newest release** — the floor would move with each template release. A project on an
  earlier release would get the findings of a release it does not carry until it takes up the
  newest, against G-1.
- **The floor for the rules that read the release alone** — what this record decided with the floor
  at v0.5.0: `nuc check` refused an early tree only when a rule turned on read the release. But a
  tree `nuc` does not decide would then pass under a configuration of rules that ignore the release,
  and the maintainer chose one refusal for every tree.
- **The floor for `nuc check` alone** — no word on the other commands. But the sensors and the
  branch commands would keep their branches for v0.11.0 to v0.14.1, and their scenarios would keep
  needing trees of those releases.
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
  decided on 2026-10-31. Every project and every fixture without `nuc.toml` would refuse every
  commit, and hook parity could not hold.

## Sources / Prior art

- [API-hook-fixups-v0-14-2](API-hook-fixups-v0-14-2.md), the first `hook/` rule
  added after the port of the bash hooks.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.
- [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html): comparing the running version with the
  minimum.
- `tests/parity/releases.tsv`: the releases at which each ported check and sensor changed, and the
  reasons a rule checks some of them alike.
- The `Template release` line of the README on `main` of each derived project, read on 2026-12-20.
- The `nuc.toml` of template release v0.12.0, which lists `docs/adr-numbering`,
  `docs/inherited-adrs`, and `docs/no-draft-on-main`, as its tag holds it. The `nuc.toml` of
  v0.13.0 and later lists none of them.
- ESLint and Clippy, from memory and not checked here: both keep a rule's ID stable and gate
  changed behaviour behind configuration. Here the carried release plays that part.

## Consequences

- Positive: which checks hold stays the template's decision, carried by its release (Q-6). Every
  case in which `nuc` cannot know what to check stops it (G-5, Q-1). The release is stated once.
  One `nuc` checks every project of the corpus by the release it carries, and a rule keeps its ID
  across releases.
- Positive: each rule, sensor, and hook keeps one behaviour up to v0.14.2. The branches, unit tests,
  and corpus trees of v0.11.0 to v0.14.1 go, and with them most of the time the parity harness
  takes. A table of the rules per release, as `nuc gate` needs one, starts at v0.14.2, with a row
  for each later release at which a ported check changed.
- Negative / trade-offs: three rules, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, report nothing on any release `nuc` decides. The bash of v0.9.0 dropped
  their checks with the numbered record. The `nuc.toml` of v0.12.0 listed them, and none from
  v0.13.0 on does. Their IDs stay known only so that a rule ID stays stable (G-6). Whether they go
  is the maintainer's to decide, not this ADR's.
- Negative / trade-offs: a project on a release before v0.14.2 that runs `nuc check`, `nuc sense`,
  or `nuc branch` gets exit 2 where it got findings. Its hooks decide as v0.14.2, not as the
  hooks of its own release do. It takes up v0.14.2 with `nuc` 0.8.0, the last that takes up from its
  release, and pins the Feature to 0.8 until then.
- Negative / trade-offs: the hooks and the checks read `nuc.toml` differently, and a hook runs on a
  tree `nuc check` refuses. `nuc` parses one line of a Markdown file. A project can edit its own
  `nuc.toml` and turn a rule off, as it can edit its bash today. A rule that changed carries both
  behaviours, together with tests and corpus trees for each. Without `docs/template-release` turned
  on, a tree with no readable release line is not decided by the rules that read it, so it exits 2
  rather than 1.
- Positive: a `hook/` rule added after the port of the bash hooks reaches a project only through
  its `nuc.toml`, as every other new rule does (Q-6).
- Negative / trade-offs: without `nuc.toml` the hooks run two kinds of `hook/` rule, those on by
  default and those off. The kind is fixed per rule and named in its ADR.
- Follow-ups: when no derived project carries v0.14.2 any more, the floor can move again.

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
  `hook/` rule on that ports a bash hook;
- without `nuc.toml`, `hook/push-fixups` refuses nothing, and with a `nuc.toml` that lists it, it
  refuses;
- with a `nuc.toml` listing no `hook/` rule, it exits 0;
- with an unreadable `nuc.toml`, a higher minimum, and an unknown rule ID, it exits 2;
- with a release before v0.14.2, it decides as on v0.14.2: `hook/push-fixups` refuses a fixup on a
  tree of v0.12.3 as on one of v0.14.2;
- with `hook/push-fixups` on, a README it cannot read changes nothing, since no `hook/` rule reads
  the README ([API-hook-fixups-v0-14-2](API-hook-fixups-v0-14-2.md));
- in a tree with `nuc.toml` and no runner, a hook reads the README. It runs its check or passes
  by the release the README names. The test
  `without_a_runner_a_hook_checks_where_no_known_release_ships_one` checks it under
  API-hook-checks-without-runner.

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- a rule checks a tree of each release at which its bash check changed as that bash check does;
- `nuc check`, `nuc sense`, and `nuc branch` refuse a tree of v0.14.1 with exit 2, whichever rules
  are turned on, a configuration with no rule that reads the release among them;
- `nuc check` decides a tree of v0.14.2;
- `nuc` refuses a tree whose release it cannot place.

`tests/releases.rs` fails on a rule of `tests/parity/releases.tsv` that does not read the release
and whose bash check changed at a release from v0.14.2 on. A reason of its row covering that
release lets it pass. The parity harness runs the template at v0.14.2 and at each later release at
which a ported check changed ([TEST-parity-corpus-v0-14-2](TEST-parity-corpus-v0-14-2.md)).
