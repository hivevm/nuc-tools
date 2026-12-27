# API-releases-from-v0-15-0: `nuc` decides the template releases from v0.15.0 on, refuses every other tree naming `nuc` 0.14.0, places a tree at the newest release it knows at or before the tree's, and keeps only the tree of the last runner of v0.15.0 for parity

- **Status:** ⚪ superseded by API-releases-from-v0-16-0
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the earliest release `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` decide, the list of the releases `nuc` knows in `src/placement.rs`, the release a rule and a sensor check a tree as, the blobs of the template's scripts `nuc` carries, the rows of `tests/parity/releases.tsv`, the trees `tests/parity/corpus.toml` pins, the hook scenarios under `tests/parity/`, and the releases of the copies of the template's tables under `tests/tables/`
- **Supersedes:** [API-releases-nuc-knows](API-releases-nuc-knows.md), [TEST-hook-scenarios-on-bash-hooks](TEST-hook-scenarios-on-bash-hooks.md)

## Context

API-releases-nuc-knows has `nuc` decide each template release from v0.14.2 on. A rule decides a
tree up to v0.14.5 as that release's bash does, and the parity harness compares it with that bash
on the pinned trees of its corpus. TEST-hook-scenarios-on-bash-hooks runs each hook against the
bash hooks of the pinned trees up to v0.11.1. A tree from v0.15.0 on has no bash: `nuc` carries its
list, and the copied tables of the last runner of v0.15.0 hold its verdicts
(TEST-tables-copied-from-last-runner).

On 2026-12-26 the projects that run `nuc` carried these releases on their `main`: the template and
mbrigl/opamp-fleet v0.16.0; nuc-tools, nectar, ocelli, forager, comb, and mbrigl/imedge v0.15.0;
brood v0.14.5 and scout v0.14.3. The maintainer decided that day that `nuc` 0.15.0 decides only
v0.15.0 and later. A project before v0.15.0 takes up v0.15.0 with `nuc` 0.14.0, the last that
decides its release. Its lock pins the `nuc` it runs, so it meets 0.15.0 only when it moves the pin.

The floor costs. Each rule, sensor, and hook that changed from v0.14.2 to v0.14.5 carries a branch
for each behaviour, with unit tests, copied cases, and a tree in the parity corpus. `nuc gate`
carries the blobs of the scripts of each such release and runs a runner's lines as bash. The parity
check is the slowest of every push, 20 to 28 minutes, almost all of it spent on trees before
v0.15.0. Thirteen accepted ADRs carry clauses that decide only those releases.

G-1 asks that a derived project get the findings of the checks of its own release, Q-1 that nothing
pass when it could not decide, Q-2 that the parity harness report zero differences, and Q-6 that an
update of `nuc` alone turn no green project red.

## Decision

We will have `nuc` decide the template releases from v0.15.0 on and refuse every other tree. Each
clause of the record that decides only an earlier release is void.

1. **The floor.** v0.15.0 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` must refuse
     every tree whose README names an earlier release, whichever rules `nuc.toml` turns on. The
     hooks refuse too: they fail closed (Q-1).
   - They must refuse a tree that has `scripts/check-all.sh`, whatever its README names. A runner
     is a release before v0.15.0.
   - Each refusal names `nuc` 0.14.0 as the release that takes the tree up to v0.15.0, and ends in
     the key of its command with the reason `floor`. `nuc check`, `nuc sense`, `nuc branch`, and
     `nuc gate` exit 2. A hook refuses as its refusals do.
2. **The behaviour.** A rule knows the releases from v0.15.0 on at which its check changed, by an
   ADR of this repository (DEV-checks-change-here-after-bash). It checks a tree as the latest of
   them at or before the release the tree carries. It checks a tree of v0.15.0 as the last runner
   of v0.15.0 did, as the copied tables hold it.
3. **A later release.** `nuc` checks a release newer than any it knows as the newest one it knows.
   `nuc` 0.15.0 knows v0.15.0 and v0.16.0. The `nuc.toml` of a release that changes a check raises
   its minimum to a `nuc` that carries the change.
4. **`unreleased`.** `nuc` checks it as the newest release it knows, but for a tree with a runner,
   which clause 1 refuses.
5. **Not decided.**
   - `nuc` refuses a tree without a `README.md`, whatever rules are turned on.
   - It refuses a tree whose README has no `Template release` line, or a line that names no
     release, unless `docs/template-release` is turned on.
   - With that rule on, the rule fails the run with the finding the last runner reports. A rule
     that reads the release then reports only the findings it reports on every release it knows.
6. **The sensors.** `nuc sense` must report as the sensor of the release the tree carries, as the
   rules do. Where the README names no release, it must report as the newest release `nuc` knows.
   A tree whose release has no such sensor is not decided. `nuc sense` must exit 2 there, with the
   key `[sense/<name>:release]`.
7. **The blobs.** `nuc` carries no blob of a template script. A release from v0.15.0 on ships none
   that `nuc` ports.
8. **The parity harness.** The corpus pins the tree of the last runner of v0.15.0 alone. The harness
   runs no hook scenario on bash hooks: the shims of `nuc` are held by the hooks' contract tests.
   - The harness must refuse every other entry and must never compare it.
   - `tests/parity/releases.tsv` keeps the rows of the releases from v0.15.0 on.
9. **The copies of the tables.** The copies are those of the last runner of v0.15.0. No copy of the
   cases of a bash self-test of an earlier release stays.
10. **The record.** From `nuc` 0.15.0 on, a clause of another ADR in force holds no longer where it
    decides only a tree before v0.15.0. The same goes for a clause that decides only a tree with a
    runner. Such a clause is no obligation: no tree, blob, copy, scenario, or comparison of such a
    release is kept for it. Each clause that decides v0.15.0 and later stays as it reads. The next
    normalization of the record drops the void clauses.

**Out of scope:**

- what `nuc.toml` holds and the default state of a rule, which API-toml-rules-and-hooks decides;
- what `nuc upgrade` takes up, which API-upgrade-from-v0-15-0 decides;
- how the copies of the tables are taken and run, which TEST-tables-copied-from-last-runner
  decides;
- what the harness compares on the tree it keeps, which TEST-parity-runs-as-declared-check decides.

## Latitude

None.

## Alternatives considered

- **Keep the floor at v0.14.2** — what API-releases-nuc-knows decided. Two projects on v0.14.x
  could move to the newest `nuc`. But every rule, sensor, and hook keeps branches, tests, and corpus
  trees for four releases two projects carry, and every push waits for them. Those two projects
  take up v0.15.0 with `nuc` 0.14.0.
- **The hooks warn and pass on an old tree** — git stays usable. But a project that moved its pin
  to 0.15.0 by mistake would commit and push unchecked, which Q-1 forbids. Its lock pins the `nuc`
  it runs, so the refusal meets only that mistake.
- **A tree with a runner read by its runner** — a template `main` before v0.15.0 would still be
  decided. But `nuc` would keep the whole runner code for a tree no project carries.
- **A successor of each ADR whose clauses decide an old release** — about seven successors, each
  carrying every other clause word for word, with some 350 `Verifies:` markers moved. The record
  would read clean now. The maintainer chose one ADR that voids those clauses and the next
  normalization to drop them, since a void clause binds nothing.
- **A normalization now** — the cleanest record. But it restates the whole record in a session of
  its own and holds up a release the template waits for.
- **Bash hook scenarios on the shims of the last runner** — the hooks would keep a comparison. But
  the template's hooks from v0.15.0 on are the shims of `nuc` itself, so there is no bash to compare
  with. The hooks' contract tests assert each refusal and warning instead.

## Sources / Prior art

- The `Template release` line of the README on `main` of each project that runs `nuc`, read on
  2026-12-26.
- The maintainer's decisions of 2026-12-26: the floor, the hooks refusing, the runner refused, the
  parity harness on the last runner alone, and one ADR rather than seven successors.
- `src/placement.rs`, `tests/parity/corpus.toml`, `tests/parity/releases.tsv`, and the times of the
  parity check in the pushes of nuc-tools#230 to #233.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.

## Consequences

- Positive: the code, the tests, and the parity trees of four releases go, and a push waits for one
  parity tree, not the corpus.
- Positive: the releases `nuc` knows stand in one record and one list of the code, as before.
- Negative / trade-offs: a project before v0.15.0 that moves its pin to 0.15.0 gets refusals,
  from its hooks too, until it takes up v0.15.0 with 0.14.0. The release notes of 0.15.0 name the
  floor and this ADR.
- Negative / trade-offs: until the next normalization, thirteen ADRs in force carry clauses this ADR
  voids, and a reader reads this one beside them.
- Negative / trade-offs: the shims lose their comparison with bash hooks; their contract tests are
  what holds them.
- Follow-ups: the next normalization drops the void clauses; the floor moves again when no project
  carries v0.15.0.

## Enforcement

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- `nuc check`, `nuc sense`, `nuc branch`, `nuc gate`, `nuc hook`, and `nuc upgrade` refuse a tree
  of v0.14.5 with the reason `floor`, naming `nuc` 0.14.0, whichever rules are turned on;
- each of them refuses a tree with `scripts/check-all.sh` whose README names v0.15.0 or
  `unreleased`;
- `nuc check` decides a tree of v0.15.0 and one of v0.16.0;
- a rule checks a tree of v0.15.0 as the copied tables of the last runner say.

The parity harness refuses every corpus entry but the tree of the last runner of v0.15.0, and its
self-test holds that. `tests/bash_cases.rs` must cite this ADR. It fails on a list under
`tests/bash_cases/` frozen at a release before v0.15.0.
