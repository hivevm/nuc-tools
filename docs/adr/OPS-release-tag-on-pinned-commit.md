# OPS-release-tag-on-pinned-commit: `nuc` ships as attested GitHub Release binaries and a GitHub Action, built from a trigger tag `source/vX.Y.Z` and tagged `vX.Y.Z` on the commit that carries the checksums from 0.16.1 on, pinned by major tag or by that commit's SHA, and its Dev Container Feature is published from `hivevm/features`

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the release workflow, the release tags and the trigger tags `source/vX.Y.Z` of this repository, the release artifacts and their names, checksums, and attestations, the GitHub Action, the Install section of `README.md` on how to reference the Action, and the absence of `feature/` and of any Feature publication from this repository
- **Supersedes:** [OPS-feature-in-hivevm-features](OPS-feature-in-hivevm-features.md)

## Context

This ADR carries the decision of OPS-feature-in-hivevm-features over word for word, with the
changes below:

- **The trigger tag.** A human pushes `source/vX.Y.Z` on the source commit, in place of `vX.Y.Z`.
  The release workflow builds and attests from it.
- **The release tag.** The workflow tags the release commit `vX.Y.Z`, in place of `pinned/vX.Y.Z`.
  So from 0.16.1 on, `vX.Y.Z` names the commit that carries the checksums under `release/pinned/`.
- **The pin by SHA.** A project may pin the Action by the full SHA of the commit `vX.Y.Z` names,
  as well as by `vN`.
- **The refusal.** The workflow refuses a version whose tag `vX.Y.Z` exists already.
- **The recovery.** A run that fails after it pushed `vX.Y.Z` moves no tag. The release stays a
  draft for the human.
- **The rebuild.** Q-3's rebuild of `vX.Y.Z` now builds the release commit, whose crate is that of
  its parent.
- **The title.** It names the trigger tag and the SHA pin, and no longer names Dependabot, which
  the item *In the projects* keeps.
- **The citations.** SEC-workflows-hold-no-secret stands in place of SEC-no-stored-secrets, which
  it superseded.

A project that pins every action by its full commit SHA, as SEC-action-shas-declared-in-toml has
this repository do, lets Dependabot move the pin to the SHA a new tag `vX.Y.Z` names
(hivevm/nuc-tools#252). Up to 0.16.0 that tag names the source commit. That commit carries no
checksums, so the Action installs nothing there and says so. A SHA pin of the Action therefore fails
at each release Dependabot takes. The commit that carries the checksums has a tag of its own,
`pinned/vX.Y.Z`, which Dependabot does not read as a version.

The maintainer chose on 2026-12-28 that the release tag names the release commit. The human pushes a
trigger tag on the source commit, and the workflow writes the release tag. No tag ever moves, and
the tags of earlier releases stay. The README says from which release a SHA pin works.

Two statements of OPS-feature-in-hivevm-features stand against the move:

- **The interface.** That ADR names the release tag `vX.Y.Z` and its download location among what
  changes only with a major release. The tag's name and the location stay. What commit a tag names
  is not among the items of the interface. `hivevm/features` takes a release by `gh release view`
  and `gh release download` of `vX.Y.Z`, and verifies each binary by `--repo` and
  `--signer-workflow` alone. Neither reads the commit a tag names. So the interface stays, and a
  release that is no major may make this change.
- **The source commit.** That ADR has `vX.Y.Z` keep naming the source commit the attestation
  names. The attestation names the commit the workflow ran on and the ref that started it. From
  0.16.1 on, that is the trigger tag. A verifier gets from `vX.Y.Z` to it by the release commit's
  one parent, or by the trigger tag of the same version.

The rest of this section is the context of OPS-feature-in-hivevm-features, as it stood.

`nuc` runs in the hooks and CI of every derived project, so a compromised artifact reaches all of
them. The published artifact is the trust boundary of the supply chain (*Threats*). Q-3 asks for
a SHA-256 checksum and a build-provenance attestation per artifact, and for a rebuild of the tag
to yield the published checksum per target. Q-4 names Linux x64 and arm64, macOS, and Windows x64.
The constraints name the distribution formats: GitHub Releases, the Dev Container Feature
specification, and GitHub Actions. The vision has a fix reach a project with a Dependabot update.

The maintainer wants the Dev Container Features of several tools under one namespace,
`ghcr.io/hivevm/features`, with `nuc` one of them. Several repositories can push Features into one
namespace, and each Feature stays installable by its ID, but not its listing. Each publish also
pushes the namespace's collection metadata, `devcontainer-collection.json`, tagged `latest`. That
file is built from the Features of the publishing repository alone, so each repository would drop
the others from the listing tools read to discover them. So one repository, `hivevm/features`,
holds and publishes every Feature of the namespace, as `devcontainers/features` does for its own.
It exists since 2026-11-07 and carries the Feature `nuc` in its sources. This repository publishes
what only it can build: the binaries, their checksums and attestations, and the Action that runs
them. It holds no `feature/` directory and no workflow step that publishes a Feature.

A release here cannot push into `hivevm/features`. That would need a token or an app with write
access to another repository, which SEC-workflows-hold-no-secret rules out.
So `hivevm/features` pulls each release. It relies on the release as this repository publishes
it. That release is an interface, and it changes only with a major release, so that a minor
release of `nuc` never breaks the Feature. How `hivevm/features` takes a release is its own
record's to decide. The maintainer's defaults for it, each open to change there, are three: a
Renovate pull request per release of `nuc`, which a human merges after its workflow has verified
the attestations and written the checksums; a Feature version equal to the version of `nuc` it
installs; and an installer of its own rather than one attached to each release.

## Decision

We will release `nuc` as attested binaries and a GitHub Action, built from `source/vX.Y.Z` and
tagged `vX.Y.Z` on the commit that holds their checksums.

- **What ships:** the binaries come with checksums and build-provenance attestations on GitHub
  Releases of this repository. The Action installs the binary of its own release after verifying
  its checksum. The Dev Container Feature is left to `hivevm/features`, which takes each release
  from here.

- **Tags and builds:** a human pushes a trigger tag `source/vX.Y.Z` on the source commit. The
  release workflow builds from it and runs on no other tag. It refuses, before it builds, a version
  that is not the one in `Cargo.toml`, and a version whose tag `vX.Y.Z` exists already.
- **Targets:** `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, statically linked;
  `aarch64-apple-darwin`; `x86_64-pc-windows-msvc`.
- **Artifacts:** one binary per target, a `SHA256SUMS` file, and a build-provenance attestation
  per binary through `actions/attest-build-provenance`.
- **The release as an interface:** what another repository may rely on, and what changes only
  with a major release:
  - the release tag `vX.Y.Z` and the download location
    `https://github.com/hivevm/nuc-tools/releases/download/vX.Y.Z/<asset>`;
  - the asset name of each target's binary, `nuc-<target>`, with `.exe` on Windows;
  - `SHA256SUMS`, one line `<sha256>  <asset>` per binary;
  - an attestation per binary that `gh attestation verify --repo hivevm/nuc-tools
    --signer-workflow hivevm/nuc-tools/.github/workflows/release.yml` accepts.

  The commit a tag names is no item of the interface. The name of the trigger tag is none either,
  since only the human of this repository pushes it.
- **GitHub Action:** `hivevm/nuc-tools@vN`; it installs the binary of its release, verifies the
  checksum, and runs `nuc` with the arguments it is given.
- **Release commit:** the commit a trigger tag names cannot hold the checksums of the binaries
  built from it.
  - With the release created as a draft, the release workflow writes `SHA256SUMS` and the version
    into the Action under `release/pinned/`. It does so in a commit of its own, whose one parent is
    the source commit.
  - It tags that commit `vX.Y.Z` and makes the release public. Only then does it move the major
    tag `vN` to that commit, unless `vN` already names a later release. So a failed run never
    leaves `vN` on a draft.
  - It writes no tag `pinned/vX.Y.Z` from 0.16.1 on.
- **No tag moves:** once pushed, a trigger tag and a release tag keep naming their commit. Only the
  major tag `vN` moves, as the item above says.
- **The attestation:** it names the source commit and the ref `refs/tags/source/vX.Y.Z` that started
  the workflow. A verifier gets from `vX.Y.Z` to it in either of two ways. The commit `vX.Y.Z` names
  has the source commit as its one parent. The trigger tag of the same version names it too, and
  `gh attestation verify` takes it by `--source-digest` or `--source-ref`.
- **A failed run:** a run that fails after it pushed `vX.Y.Z`, and before it made the release
  public, moves no tag, `vN` among them. The human checks the draft and publishes it by hand, or
  cuts the next patch.
- **The rebuild:** Q-3's rebuild of the tag `vX.Y.Z` builds the release commit. Its crate is that
  of the source commit: the release commit changes only `release/pinned/`, and no `build.rs` and no
  `include_str!` or `include_bytes!` of the crate reads that directory.
- **Earlier releases:** each release up to 0.16.0 keeps its tags as they stand. There, `vX.Y.Z`
  names the source commit, and `pinned/vX.Y.Z` the release commit.
- **Pinning the Action:** projects reference the Action by `vN`, or by the full SHA of the commit
  a release tag `vX.Y.Z` names, from 0.16.1 on. The Install section of `README.md` names 0.16.1 as
  the first release a SHA pin installs from. A SHA pin of an earlier release tag lands on a source
  commit, which, like `main`, carries no checksums, installs nothing, and says so.
- **Dev Container Feature:** this repository publishes none and no workflow here writes to
  `hivevm/features`; the Feature `nuc` is published there as `ghcr.io/hivevm/features/nuc`.
- **In the projects:** the Action and the Feature are referenced by major tag or by SHA. Dependabot
  updates them, and the minimum in `nuc.toml` holds the floor
  ([API-toml-rules-and-hooks](API-toml-rules-and-hooks.md)).

**Out of scope:**

- how `hivevm/features` takes a release, verifies it, versions and tests its Feature, and
  publishes, which its own record decides;
- crates.io, Homebrew, winget, and other channels;
- macOS on x64;
- signing beyond the attestation;
- how this repository references the actions it runs, a decision of its own;
- a ruleset that guards the tags against a move.

## Alternatives considered

- **`vX.Y.Z` stays on the source commit, and projects pin by `vN` alone** — what
  OPS-feature-in-hivevm-features decided. No change, but a project that pins every action by SHA
  gets a failing pin from Dependabot at each release (#252).
- **The workflow moves `vX.Y.Z` from the source commit to the release commit** — the human keeps
  pushing `vX.Y.Z`. But a moved tag reads as a tampered one, a clone that fetched it keeps the old
  commit, and Dependabot may already have read the first SHA.
- **The source commit carries the checksums** — a two-step release: build, commit the checksums,
  tag that commit. But the binaries would be built from a commit before the one tagged, and the
  checksums could not name binaries of the commit they stand in.
- **The Action downloads `SHA256SUMS` from the release when it finds none** — every commit
  installs. But the checksum then comes from the same place as the binary, the case the alternative
  below rejects.
- **The tags of earlier releases rewritten too** — every SHA pin would work. But each of them would
  move, against the rule that no tag moves, and the releases are public.
- **The Feature published from here, as `ghcr.io/hivevm/nuc-tools/nuc`** — the record of
  2026-10-31. Each version of the Feature installed the `nuc` of the same version and verified it
  against the checksum the Feature carried, and the release workflow wrote the checksums into the
  Feature as well and published it from the release commit. One release published all three
  channels. It did not stand: the Feature lay under `ghcr.io/hivevm/nuc-tools`, not in the one
  namespace of all Features the maintainer wants.
- **This repository publishes into `ghcr.io/hivevm/features` itself** — through the action's
  namespace option, with no second repository; the Feature would install, but each repository
  publishing there rewrites the namespace's listing with its own Features alone, so the Features
  of other tools would drop out of it.
- **The release workflow pushes into `hivevm/features`** — no second workflow to keep, but it needs
  a stored token or an app with write access to another repository, against
  SEC-workflows-hold-no-secret, and a compromised release would publish its Feature unreviewed.
- **`hivevm/features` polls on a schedule and publishes itself, or is started by hand per
  release** — for its record to weigh: the one publishes a release without a review there, the
  other is easily forgotten.
- **The installer attached to each release as an asset** — `hivevm/features` would keep no copy,
  but it becomes one more artifact to attest, and the Feature would download code to run where it
  carries its own.
- **The Feature or the Action downloading the latest release** — the version would move without a
  pull request in the project, and a compromised release would reach every project at once.
- **The installers fetching `SHA256SUMS` from the release** — no release commit and no moved tag,
  but the checksum would come from the same place as the binary, so a replaced release asset
  would pass with its own checksum.
- **macOS on x64 as well** — Intel Macs are going out of use, and each target costs a
  reproducible build (Q-3) and a CI leg (Q-4).
- **Linux linked against glibc** — ties the binary to the glibc of the build host, and makes the
  build harder to reproduce.
- **crates.io** — `cargo install` builds from source on the user's machine, with no attestation of
  what ran; a later channel if asked for.

## Sources / Prior art

- hivevm/nuc-tools#252, the failing SHA pin, and the maintainer's answers of 2026-12-28.
- `hivevm/features`, `scripts/take-nuc-release.sh`: `gh release view` and `gh release download` of
  `vX.Y.Z`, and `gh attestation verify` with `--repo` and `--signer-workflow`, without a source ref.
- GitHub Docs, *Dependabot options reference*, the `devcontainers` and `github-actions`
  ecosystems —
  <https://docs.github.com/en/code-security/reference/supply-chain-security/dependabot-options-reference>.
- GitHub CLI, `gh attestation verify --help`, the options `--source-ref` and `--source-digest`.
- git, *git-tag*, the section on re-tagging, on why a published tag is not moved —
  <https://git-scm.com/docs/git-tag>.
- GitHub Docs, *Use artifact attestations* —
  <https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations>.
- Dev Container Features specification, *Distribution*, the collection metadata of a namespace,
  tagged `latest` —
  <https://containers.dev/implementors/features-distribution/>.
- `devcontainers/cli`, which packages the collection metadata from the publishing repository's
  source folder alone — <https://github.com/devcontainers/cli>.
- `devcontainers/features`, one repository that publishes many Features under one namespace —
  <https://github.com/devcontainers/features>.
- `devcontainers/action`, its `features-namespace` input —
  <https://github.com/devcontainers/action>.
- Renovate, the `github-releases` datasource, which tracks the releases of another repository —
  <https://docs.renovatebot.com/modules/datasource/github-releases/>.

## Consequences

- Positive: every artifact a project runs is still checked against a checksum fixed in a version
  it pinned, and traced to the workflow that built it (Q-3); the Features of several tools live in
  one namespace with one listing; this repository's release publishes two channels instead of
  three, and its workflow writes nowhere else; updates arrive as reviewable pull requests.
- Positive: from 0.16.1 on, a project that pins the Action by SHA gets a working pin from
  Dependabot at each release.
- Negative / trade-offs: a release of `nuc` is not in the Feature until `hivevm/features` takes
  it; that repository has a workflow of its own to keep, and its record is still to be written;
  the release is an interface that changes only with a major release; the Feature's installer
  lives in `hivevm/features` beside the Action's here, two copies that can drift, of which only
  the Action's is tested here; Intel Macs get no binary.
- Negative: the tags have two forms, one up to 0.16.0 and one from 0.16.1 on, and a reader of the
  tags needs the README to tell them apart. A release has two tags of its version.
- Negative: a verifier who wants the source commit takes one step more, through the parent or the
  trigger tag.
- Follow-ups: the record of `hivevm/features`; how the release proves the rebuild of Q-3; whether
  the Action also verifies the attestation; further channels; a ruleset that refuses a move of a
  release tag.

## Enforcement

`scripts/test-release.sh`, cited with `Verifies:` and this ADR's identifier, runs in the local
gate, in the required checks, and in the release workflow before it builds. It checks the asset
names `release/build.sh` and `release/sums.sh` write against the literal list of the interface
and each line of `SHA256SUMS` against its form. It checks that the Action's installer rejects a
binary whose checksum differs. It fails while `feature/` or a workflow step that publishes a
Feature remains in this repository. It checks that the release workflow starts on the tags
`source/vX.Y.Z` alone, and that it writes no tag `pinned/`. It checks that the version step
refuses a version whose tag `vX.Y.Z` exists, and that it moves `vN` after the step that publishes.
It checks that the repository has no `build.rs`, and that no `include_str!` or `include_bytes!`
under `src/` names `release/pinned/`, so the rebuild of the release commit builds the source
commit's crate. `release-test.yml` is cited the same
way. It builds each target with `release/build.sh` on every pull request that changes the release
tooling. It checks that the installer refuses each binary once one byte of it differs. The
release workflow checks that every binary carries an attestation the command of the interface
accepts. It does so before it creates the release as a draft, and fails the release otherwise, so
nothing is published.

**Not mechanically decidable:** that the interface changes only with a major release, and that no
tag moves once pushed. The test pins today's names and forms, so a change to them fails it. The
review of that change decides whether it waits for a major release. A move of a tag is a push no
test in this repository sees.
