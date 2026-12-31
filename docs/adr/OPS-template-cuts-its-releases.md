# OPS-template-cuts-its-releases: Only a human cuts a template release, picks its version by the change, maps a re-cut record, and ships no undecided `NUC-` ADR

- **Status:** 🟡 proposed
- **Date:** 2026-12-31
- **Deciders:** Markus Brigl
- **Applies to:** the tags of the template repository hivevm/nuc, the pull request that lands a template release, its version, and the notes of the tag and of the host's release

## Context

NUC-releases-are-semver-tags releases the template as SemVer tags, and every repository names the
release it carries. Four of its clauses bind only the template's own repository, the cut of a
release:

- clause 2, *Cut*;
- clause 3, *Version*;
- clause 7, *Re-cut*;
- clause 8, *Accepted only*.

OPS-nuc-tools-governs-the-template moves these four clauses here. Each binds through its `NUC-` text
until the template release that removes it. From that release on, it binds through this ADR.
Clauses 1, 4, 5, and 6 stay in the template: the form of the tag, the release line, its move, and
the take-up.

The text is the same at template release v0.18.0 and at d7d9d3f of hivevm/nuc. The wording changes:

- the clauses run 1 to 4 here, each under its title, and each ends with the clause it restates;
- clause 3 says "per clause 2 above" where the template's clause 7 says "per clause 3";
- clause 4 cites NUC-base-is-fixed §1 without a link, as this repository's ADRs cite the template;
- the Out of scope drops two bullets of the template's. Which releases receive fixes stays with its
  `SECURITY.md`, and OPS-template-corrects-in-place holds the correction in place;
- the Enforcement adds clause 3 to what the review holds, and names whether the notes carry the map.

Paths are those of the tree of hivevm/nuc.

The plan is `docs/plan/template-governance/`.

## Decision

We will have a human cut each template release, with a fitting version, a map for a re-cut
record, and no undecided `NUC-` ADR.

1. **Cut.** Only a human cuts a release. A pull request moves the release line to the new
   version. The human tags the merge commit. The tag's annotation must say what changed and what a
   derived project does to take it up. So must the host's release built from it, where the host
   has one. This restates NUC-releases-are-semver-tags §2.
2. **Version.** The maintainer picks the part of the version by the change:
   - a major is a change a derived project must act on, such as a `NUC-` clause changed in
     meaning;
   - a minor adds a check, an ADR, a skill, a catalogue entry, or a document;
   - a patch changes wording, or fixes a script without changing what it decides.

   Before `v1.0.0` a minor may break, per SemVer item 4. The maintainer may pick another part.
   Then the notes must name the part this clause gives and the steps a derived project takes. This
   restates NUC-releases-are-semver-tags §3.
3. **Re-cut.** A release that merges, splits, or removes a `NUC-` ADR is a major. Before `v1.0.0`
   it may be a minor, per clause 2 above. Its notes must carry the map from each old identifier and
   clause to its new home. This restates NUC-releases-are-semver-tags §7.
4. **Accepted only.** A release carries no `proposed` `NUC-` ADR. A derived project can neither
   accept nor reject one, since it never edits a `NUC-` file (NUC-base-is-fixed §1). A proposed
   `NUC-` ADR waits on a branch of its own until the human accepts it.

   This restates NUC-releases-are-semver-tags §8.

**Out of scope:**

- the form of the tag, the release line, its move, and the take-up. Clauses 1, 4, 5, and 6 of
  NUC-releases-are-semver-tags keep them in the template;
- how often the template cuts a release, which OPS-template-releases-keep-a-pace decides;
- a changelog file and release automation.

## Latitude

None.

## Alternatives considered

- **Move clauses 1 to 4, as nuc-tools#300 proposed.** The form of the tag and the release line bind
  every derived project. The rule `docs/template-release` reads the line, and `nuc upgrade` reads
  the tag. The maintainer kept them in the template.
- **Keep the cut in the template.** Every derived project would keep reading how the template cuts
  a release, which it never does.
- **CalVer, a changelog file, or release branches.** NUC-releases-are-semver-tags weighs these.
  Moving the clauses changes none of those reasons.

## Sources / Prior art

- NUC-releases-are-semver-tags at template release v0.18.0 and at d7d9d3f of hivevm/nuc.
- Semantic Versioning 2.0.0 — <https://semver.org/spec/v2.0.0.html>, item 4 on `0.y.z`.
- nuc-tools#300, the table of what is self-management.

## Consequences

- Positive: a derived project reads the tag and the line it uses, not how the template cuts them.
- Negative / trade-offs: a release of the template follows clauses of two repositories.
- Follow-ups: the citation of this ADR by `docs/template-release` once the template no longer holds
  clause 8. The cut of ticket 09 of `docs/plan/template-governance/` decides whether
  NUC-releases-are-semver-tags renumbers its remaining clauses. If it does, the map of v0.19.0 moves
  the references here.

## Enforcement

The rule `docs/template-release` of `nuc` decides clause 4. It fails on each 🟡 proposed `NUC-` ADR
when the change moves the version on the release line. The ticket on the other citers of
`docs/plan/template-governance/` adds this ADR to its `decides`.

**Not mechanically decidable:** clauses 1 to 3. The review of the release pull request holds
whether the version fits the change, whether the tag exists, and whether the notes carry the map.
