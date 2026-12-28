# OPS-nuc-minor-names-its-floor: The minor of a release of `nuc` is the minor of the earliest template release it decides, and every release that keeps that floor is a patch

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the version in `Cargo.toml` and `Cargo.lock` that a release of `nuc` moves, the release tag `vX.Y.Z` it names, the pull request that prepares a release, and the first entry of the list of the releases `nuc` knows in `src/placement.rs`, as it sets the minor
- **Supersedes:** [OPS-nuc-version-by-change](OPS-nuc-version-by-change.md)

## Context

OPS-nuc-version-by-change took the part of each version of `nuc` by what its changes do to a
project. A change a project may rely on, or a change of what a rule decides, was a minor. So the
minor of `nuc` moved at its own pace and said nothing about the template. A project reads two
numbers that do not line up: its `Template release` line and the `minimum` of its `nuc.toml`.

The floor of `nuc` has moved with the template for three releases. `nuc` 0.14.0 decided template
releases from v0.14.2 on, 0.15.0 from v0.15.0 (API-releases-from-v0-15-0), and 0.16.0 from v0.16.0
(API-releases-from-v0-16-0). The first entry of `KNOWN` in `src/placement.rs` is that floor, and
the refusals of the floor name it.

The maintainer decided on 2026-12-28 that the minor of a release of `nuc` is the minor of its
floor. A release that keeps the floor is a patch, whatever it adds or changes. The floor rises
only where a release of `nuc` decides to raise it, by an ADR of its own; a new template minor does
not raise it. So `nuc` 0.16.x decides template v0.16.0 and each later release it knows, until a
release raises the floor.

This deviates from the practice of SemVer before `1.0.0`. Under Cargo's reading, a change of `y` in
`0.y.z` is the incompatible one, and a patch is compatible. Here a patch may add a rule or break
what a project relies on. A reader who expects SemVer would take such a patch for a mistake, which
is why this is recorded. `nuc` is a binary, not a library: no crate depends on it, and a project
pins it by the major tag `v0` and its `minimum`, never by a range of Cargo.

The rest of this section is the context of OPS-nuc-version-by-change, as it stood.

[NUC-releases-are-semver-tags §3](NUC-releases-are-semver-tags.md) says how the template picks
major, minor, or patch. It decides the template's releases, not those of `nuc`, which this
repository ships as binaries, an Action, and through `hivevm/features` a Dev Container Feature
([OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md)). That ADR fixes one rule for
the version of `nuc`: the release as an interface, its tag, asset names, `SHA256SUMS`, and
attestations, changes only with a major. Nothing said which part a change to what `nuc` decides
or prints takes.

The gap cost a rework. The shims' keyed refusals were prepared as v0.3.0 (#102). After the merge
the maintainer chose a patch: the binary decides and answers as before, and only the shims' own
refusals gained a key. The release went out as v0.2.1 in a pull request of its own (#103).

## Decision

We will give each release of `nuc` the minor of the earliest template release it decides, and make
every release that keeps that floor a patch.

1. **The floor names the minor.** The major and the minor of a release of `nuc` are those of the
   first entry of `KNOWN` in `src/placement.rs`, the earliest template release it decides. `nuc`
   0.16.x decides template releases from v0.16.0 on.
2. **Patch.** A release that keeps the floor is a patch, whatever its changes do to a project:
   - a fix, a change of wording, a key added, or a change to the documentation, the build, the
     tests, or the release tooling;
   - a rule, a command, an option, an output format, or a template release `nuc` now knows;
   - a change of what a rule or a hook decides;
   - a rule ID, a key, an option, or an exit code removed or given another meaning.

   The notes of such a release name what a project acts on, as the field "A derived project acts
   on" of each hand-off feeds them.
3. **Major.** A release is a major when one of its changes alters the interface that
   [OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md) holds, as that ADR decides.
   It makes its release `v1.0.0`.
4. **Minor.** A release that raises the floor takes the floor's new minor, with patch 0. The floor
   rises only by an ADR of its own that decides it, never because the template released a minor.
   A rise past several template minors skips the minors between.
5. **When.** The author of the pull request that prepares a release names in it whether the
   release raises the floor, and the ADR that does. The reviewer checks that against the changes
   since the last tag.

**Out of scope:**

- how the version reads from `v1.0.0` on;
- the template's versions, which NUC-releases-are-semver-tags §3 decides;
- the version of the Feature, which `hivevm/features` decides;
- when the floor rises, which each ADR of the floor decides;
- the template's tags in a local clone.

## Latitude

None.

## Alternatives considered

- **The part by what the change does** — what OPS-nuc-version-by-change decided. It follows
  SemVer. But the minor of `nuc` then says nothing about the template releases it decides, and a
  project reads the two numbers apart.
- **A minor for each template minor `nuc` learns** — 0.17.0 once `nuc` knows v0.17.0, the floor
  kept. The minor would follow the newest release, not the earliest. But a project on v0.16.0
  could then not tell from the minor whether `nuc` still decides its tree.
- **The floor rises with each template minor** — the minor of `nuc` and the newest template line
  up. But every template release would drop the projects one release behind, and `nuc` would
  release a minor that only refuses more.
- **A minor for a break even while the floor stays** — SemVer kept for breaks. But a break would
  then take the floor's minor or a number of its own, and the rule would read the floor no longer.
- **No test** — the rule held by review alone. But a release that moves `Cargo.toml` and not the
  floor, or the floor and not `Cargo.toml`, is a mistake a test reads from two constants.

## Sources / Prior art

- [Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html), items 4, 6, 7, and 8: before
  `1.0.0` anything may change; a patch is a backward-compatible fix; a minor adds
  backward-compatible function; a major breaks the public API.
- [Cargo's SemVer compatibility guide](https://doc.rust-lang.org/cargo/reference/semver.html),
  under which a change of `y` in `0.y.z` is incompatible.
- NUC-releases-are-semver-tags §3, the template's own rule for its parts.
- The releases 0.14.0, 0.15.0, and 0.16.0 with their floors v0.14.2, v0.15.0, and v0.16.0.
- The maintainer's decisions of 2026-12-28: the minor names the floor, a release that keeps it is a
  patch, the floor rises only by decision, and a test holds the two numbers.

## Consequences

- Positive: a project reads from the minor of `nuc` the earliest template release it decides
  (G-1, G-5). `minimum = "0.16.0"` names a `nuc` that decides template v0.16.0.
- Positive: a test holds the version of `Cargo.toml` to the floor, so a release cannot move one
  without the other.
- Negative / trade-offs: a patch may add a rule or break what a project relies on, against the
  practice of SemVer. The moved tag `v0` brings it to every project that runs the Action at once,
  and its notes carry what a project does.
- Negative / trade-offs: a project that needs a rule of a later patch names that patch in its
  `minimum`, as `0.16.3`, not a minor.
- Negative / trade-offs: the minor no longer counts the releases with new function; the patch
  counts them.
- Follow-ups: the version from `v1.0.0` on.

## Enforcement

`tests/releases.rs` must cite this ADR with `Verifies: OPS-nuc-minor-names-its-floor` and `G-5`. It
fails where the major or the minor of the crate's version, as Cargo sets `CARGO_PKG_VERSION`,
differs from the first entry of `KNOWN` in `src/placement.rs`.

**Not mechanically decidable:** whether a release raises the floor depends on the ADR that decides
it. The review of a release's pull request checks the part it names against clauses 2 to 4 and the
changes since the last tag.
