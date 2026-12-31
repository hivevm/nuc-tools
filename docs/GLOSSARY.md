# Glossary — nuc-tools

> The **vocabulary** of this project: the terms everyone, humans and agents alike, uses in code,
> comments, documentation, and ADRs. What an entry holds, and who adds it when, is
> [NUC-documents-are-fixed §5](adr/NUC-documents-are-fixed.md).

One term per concept, only terms specific to this domain.

List each synonym under _Avoid:_ as one to three words, without prose around them. A synonym
inside a longer term of this glossary, such as "shape" in **Node shape**, is no synonym there.

- **derived project** — A repository created from the NUC template, or one that took the template
  up, that carries a template release.
  _Avoid:_ downstream project, consumer repo.
- **template release** — A tagged version `vX.Y.Z` of the NUC template; a derived project names the
  one it carries in its README
  ([NUC-releases-are-semver-tags §4](adr/NUC-releases-are-semver-tags.md)).
- **carried release** — The template release a tree names in the Template release line of its
  README; a rule whose bash check changed between releases checks the tree as that release does
  ([API-floor-at-v0-16-0](adr/API-floor-at-v0-16-0.md)).
- **floor** — The earliest template release `nuc` decides, the first of `placement::KNOWN`. Every
  command that decides a tree refuses one before it and names the `nuc` that takes it up; the minor
  version of `nuc` names the floor's
  ([OPS-nuc-minor-names-its-floor](adr/OPS-nuc-minor-names-its-floor.md)).
  _Avoid:_ support floor.
- **check** — A mechanical test of a repository's tree or history that fails a commit, a push, or
  CI on a finding.
- **sensor** — A mechanical reading of a repository that reports what it counts and fails on
  nothing until a decision turns it into a check.
- **gate** — The checks and hooks that keep a change from landing while a check fails.
- **shim** — The thin script that git runs as a hook and that hands over to `nuc hook <name>`;
  the reference shims stand under `shims/`, for a project's `.githooks/`.
- **finding** — One violation a check reports, named by its rule ID and its `file:line`.
- **not decided** — What `nuc` reports where it cannot check a tree as the bash would: it names
  the cause, exits 2, and never passes (Q-1).
- **rule ID** — The stable identifier of one rule `nuc` checks; it never changes meaning once
  released, and `nuc explain <id>` gives its reason.
- **area** — The first part of a rule ID, before the slash, as `docs` or `traceability`, named
  after the bash check its rules port.
- **parity** — The state in which `nuc` and the bash scripts of the same template release report
  the same findings and exit status on the same tree.
- **parity harness** — The test that ran the bash scripts of the last runner and `nuc` on the tree
  of the corpus, its variant, and fixtures built from it, and compared their reports and exit
  status. It is retired from `nuc` 0.16.0 on, since no release it decides ships bash; the copies of
  the template's tables are the record of the bash
  ([TEST-copied-tables-record-the-bash](adr/TEST-copied-tables-record-the-bash.md)).
- **bait repository** — The fixture of `tests/support/bait.rs`: a checkout, with a bare remote and a
  submodule, whose configuration and attributes name each command a repository can have git run.
  Each such command writes a file when it runs, and the table of `tests/isolation.rs` runs every
  command of `nuc` against the fixture and fails where one of those files appears.
- **corpus** — The tree of the template the parity harness ran on: its last runner, of v0.15.0.
- **variant** — The copy of the corpus tree without `scripts/`, as a release without the runner
  has it, on which the parity harness ran `nuc gate` against the runner on the tree.
- **base** — The files of a template release a derived project never edits: `AGENTS.md`,
  `docs/adr/NUC.blobs`, and each `docs/adr/NUC-*.md`
  ([NUC-base-is-fixed §2](adr/NUC-base-is-fixed.md)). Not the base of a diff or a rebase in git,
  which these documents name by its commit.
- **take-up** — The move of a derived project from its carried release to a later template
  release: the base replaced, the other files the template changed taken up, and the Template
  release line moved
  ([API-upgrade-drops-unchanged-template-tables](adr/API-upgrade-drops-unchanged-template-tables.md)).
- **migration** — One mechanical change of a take-up that `nuc upgrade` decides from the two
  template releases and the project's tree: a file written or deleted, or the release line moved.
  _Avoid:_ upgrade step.
- **judgment** — What a take-up leaves to the maintainer because `nuc upgrade` cannot decide it: a
  file both the template and the project changed, a citation of a `NUC-` ADR the new release lacks,
  or the notes of a skipped release. It lists each as a finding of an `upgrade/` rule and writes
  nothing for it.
- **`nuc.toml`** — The file in a derived project that names the minimum version of `nuc` it
  requires.
- **release commit** — The commit the release workflow writes on top of the source commit a
  trigger tag `source/vX.Y.Z` names, carrying the checksums and the version the Action installs
  from; tagged `vX.Y.Z` from 0.16.1 on, and `pinned/vX.Y.Z` up to 0.16.0.
- **major tag** — The tag `vN` that names the release commit of the latest release of major
  version N, and by which projects reference the Action.
- **marker** — A `Verifies:` line in a file git does not ignore that cites ADRs or criteria by
  their identifiers, naming the test that decides them
  ([NUC-decisions-cite-tests §2](adr/NUC-decisions-cite-tests.md)).
- **pending criterion** — A criterion of the specification no marker cites yet; the summary of
  `nuc check` names it, and it never fails the run.
