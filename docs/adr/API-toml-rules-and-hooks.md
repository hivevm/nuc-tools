# API-toml-rules-and-hooks: A project's `nuc.toml` names the minimum `nuc` and the rules turned on, the template release ships both, `nuc` reads the release from the README, and the hooks run on defaults without `nuc.toml`, a `hook/` rule added later off until `nuc.toml` lists it

- **Status:** 🟢 accepted
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the format of `nuc.toml`, how `nuc` loads it and the README's `Template release` line, every rule's default state, and how `nuc hook` reads both

## Context

This record couples each project to `nuc` by the `nuc.toml` its template release ships.
[API-releases-nuc-knows](API-releases-nuc-knows.md) decides which releases `nuc` knows and as which
it checks a tree. `nuc hook` runs without `nuc.toml` on defaults. At first, every `hook/` rule was
on there. The maintainer decided that so the template's hook self-test and every fixture without
`nuc.toml` keep working as the bash hooks did.

[API-hook-fixups-v0-14-2](API-hook-fixups-v0-14-2.md) adds a `hook/` rule that no bash hook has,
`hook/push-fixups`. On defaults it would be on wherever `nuc.toml` is missing. A repository that
runs the shims without `nuc.toml` would then refuse a push after an update of `nuc` alone, under an
unchanged configuration. That breaks Q-6: a new check ships off, and only a template release turns
it on. The maintainer decided on 2026-12-16 that the rule ships off and refuses only where
`nuc.toml` lists it. So clause 5 departs from the first decision in one point: the defaults without
`nuc.toml` turn on the `hook/` rules that port a bash hook, and no `hook/` rule added later.

[API-hook-checks-without-runner](API-hook-checks-without-runner.md) has a hook read the README in a
tree without a runner as well, where the hook would have a check run. The design revision of
2026-12-22 found that the clause on the hooks still said a hook reads the README only where a
`hook/` rule needs the release, and the human decided that day that the record says what the code
does.

The other reasons stand as before: the template keeps the rules (*Non-Goals*), a binary that is too
old fails closed, and without one a shim guards `main` alone (G-5), nothing passes when it could not
decide (Q-1), a rule ID stays stable (G-6), and a derived project gets the findings of the bash
checks of its release (G-1).

## Decision

We will have each project's `nuc.toml` name the minimum `nuc` and the rules turned on, both shipped
by the template release. `nuc` reads the release the project carries from the README's
`Template release` line. `nuc hook` alone runs without `nuc.toml`, on defaults.

1. **`nuc.toml`** lies at the root of the repository. It holds the minimum version of `nuc` and the
   list of rule IDs turned on.
2. **Default.** A rule is off until the `nuc.toml` of a template release lists its ID. An update of
   `nuc` alone turns nothing on.
3. **Fail closed.** `nuc` must stop with a non-zero exit and a message naming how to install or
   update it in each of these cases:
   - `nuc.toml` is missing or unreadable;
   - its minimum version is above the running one;
   - it lists a rule ID this `nuc` does not know.

   The shim decides a missing binary, as clause 5 says.
4. **Template release.** `nuc` reads the first `Template release` line of `README.md`, as the
   template's check `docs/template-release` reads it. `nuc.toml` does not repeat it. The value is a
   `vX.Y.Z` tag at its start, or `unreleased`.
5. **Hooks.** `nuc hook` departs from the clauses above in these points only, stated here and
   nowhere else:
   - **Without `nuc.toml`:** there is no minimum, and clause 3 does not refuse the missing file.
     Every `hook/` rule that ports a bash hook is on, and clause 2 does not keep it off. These
     are the ten rules of `nuc` 0.3.1.
   - **A `hook/` rule added later** ships off, as clause 2 decides for every rule. It runs only
     where `nuc.toml` lists it, with or without a release line. `hook/push-fixups` is one.
   - **With `nuc.toml`:** clause 3 holds in full. An unreadable file, a minimum above the running
     `nuc`, and an unknown rule ID each exit 2. Its list governs the `hook/` rules.
   - **The release:** clauses 1 and 5 of [API-releases-nuc-knows](API-releases-nuc-knows.md) do not
     hold. Where the README or its release line is missing or names no release, a hook decides as
     the newest release `nuc` knows.
   - A hook reads the README where a `hook/` rule turned on needs the release to decide. In a tree
     with `nuc.toml` and no runner, it reads it where the hook would have a check run, as
     [API-hook-checks-without-runner](API-hook-checks-without-runner.md) decides. It reads it
     nowhere else.
   - Where a hook cannot read the README, it exits 2 (Q-12). Such a README has a link that leads
     outside the repository, a NUL byte, or a read that fails.
   - A hook decides a release before v0.14.2 as v0.14.2. Apart from the README it cannot read, a
     hook refuses nothing for the release. The rule `docs/template-release` gates the line.
   - The release a hook decides as is the release each clause of the hook contract names.
   - The reference shims of [API-hook-checks-without-runner](API-hook-checks-without-runner.md)
     report the missing binary, or pass without a word, as that ADR says.

**Out of scope:**

- the field names and the rest of the format of `nuc.toml`, which
  [API-command-line-and-exits](API-command-line-and-exits.md) decides;
- options a rule may take;
- the releases `nuc` knows, the floor, and as which release a rule checks a tree, which
  [API-releases-nuc-knows](API-releases-nuc-knows.md) decides;
- the shims themselves, which [API-hook-checks-without-runner](API-hook-checks-without-runner.md)
  decides;
- how `nuc upgrade` moves a project between releases, and the earliest release it takes up from,
  which [API-upgrade-from-v0-14-2](API-upgrade-from-v0-14-2.md) decides (G-4).

## Latitude

None.

## Alternatives considered

- **A hook reads the README only where a `hook/` rule turned on needs the release** — what was
  decided until 2026-12-22. A tree without a runner passes a hook without its check only where the
  README names a release that ships a runner, so the hook has to read it there too.
- **Every `hook/` rule on without `nuc.toml`** — what was decided on 2026-12-13, with every other
  clause of this one. A `hook/` rule that no bash hook has would turn on with an update of `nuc`
  alone, against Q-6.
- **Turn the new rule on without `nuc.toml` only from a template release that lists it** — the
  release line would stand in for `nuc.toml`, but a tree without `nuc.toml` carries no list to
  read, and `nuc` would keep a table from release to rules, which the non-goals exclude.
- **A refusal by the hooks below the floor** — one rule for every command. But a hook refuses or
  passes a commit; a refusal there blocks the project's work, where the hook of a later release
  passes.
- **The template release in `nuc.toml` as well** — easier to parse, but two statements of one fact
  in the same repository, free to drift apart.
- **A table in `nuc` from template release to the rules turned on** — the tool would decide which
  rules hold, which the non-goals exclude.
- **New rules on by default** — a tool update could turn a green project red, against Q-6.
- **The hooks under the same clauses as every command** — the first coupling of the versions,
  decided on 2026-10-31. Every project and every fixture without `nuc.toml` would refuse every
  commit, and hook parity could not hold.

## Sources / Prior art

- [API-hook-fixups-v0-14-2](API-hook-fixups-v0-14-2.md), the first `hook/` rule added after the
  port of the bash hooks.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.
- [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html): comparing the running version with the
  minimum.
- The `nuc.toml` of template release v0.12.0, which lists `docs/adr-numbering`,
  `docs/inherited-adrs`, and `docs/no-draft-on-main`, as its tag holds it. The `nuc.toml` of
  v0.13.0 and later lists none of them.
- ESLint and Clippy, from memory and not checked here: both keep a rule's ID stable and gate
  changed behaviour behind configuration. Here the carried release plays that part.

## Consequences

- Positive: which checks hold stays the template's decision, carried by its release (Q-6). Every
  case in which `nuc` cannot know what to check stops it (G-5, Q-1). The release is stated once.
- Negative / trade-offs: three rules, `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main`, report nothing on any release `nuc` decides. The bash of v0.9.0 dropped
  their checks with the numbered record. The `nuc.toml` of v0.12.0 listed them, and none from
  v0.13.0 on does. Their IDs stay known only so that a rule ID stays stable (G-6). Whether they go
  is the maintainer's to decide, not this ADR's.
- Negative / trade-offs: a project on a release before v0.14.2 has its hooks decide as v0.14.2, not
  as the hooks of its own release do.
- Negative / trade-offs: the hooks and the checks read `nuc.toml` differently, and a hook runs on a
  tree `nuc check` refuses. `nuc` parses one line of a Markdown file. A project can edit its own
  `nuc.toml` and turn a rule off, as it can edit its bash today.
- Positive: a `hook/` rule added after the port of the bash hooks reaches a project only through
  its `nuc.toml`, as every other new rule does (Q-6).
- Negative / trade-offs: without `nuc.toml` the hooks run two kinds of `hook/` rule, those on by
  default and those off. The kind is fixed per rule and named in its ADR.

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
