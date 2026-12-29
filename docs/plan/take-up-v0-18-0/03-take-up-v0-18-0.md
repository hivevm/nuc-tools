# Ticket: This repository takes up template release v0.18.0

## What to build

This repository carries template release v0.18.0, in the steps of the release's notes and of section
7 of the `normalize` skill: `nuc upgrade v0.18.0`, the merge by hand of each file it lists, the
citations of NUC-hooks-run-nuc moved to its successor, `[lanes]` with this repository's risky paths,
the findings of the rules the release turns on, the *Last design revision* line counting to 150
changes, and the README's `Template release` line at v0.18.0.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` runs, then every check passes with the rules list of v0.18.0,
      and `.githooks/merge-adr-index` is gone.
- [ ] Given `nuc remap --check` with the map line of the notes, when it runs, then it reports
      nothing left outside `docs/adr/` and the copies; the project ADRs that cited NUC-hooks-run-nuc
      cite the successor.
- [ ] Given `nuc.toml`, when it is read, then `[lanes]` names as risky `release/`,
      `.github/workflows/release.yml`, `src/shell/git.rs`, `action.yml`, and `shims/`.
- [ ] Given a script of the adapter that sourced `.agents/lib/pin.sh`, when the gate runs it, then
      it passes without that library.
- [ ] Given `docs/ARCHITECTURE.md`, when it is read, then its *Last design revision* line counts to
      150 changes.
- [ ] Given the README, when `docs/template-release` reads it, then it names v0.18.0.

## Read first

- Touches: `nuc.toml`, `.githooks/`, `docs/adr/` (the `NUC-` files, `NUC.blobs`, the index),
  `AGENTS.md`, `CONTRIBUTING.md`, `.agents/`, `.github/`, `.devcontainer/`, `.gitattributes`,
  `README.md`, `docs/ARCHITECTURE.md`, the files the new rules name
- Skill: `normalize`, section 7; the notes of template release v0.18.0.
- ADRs: API-upgrade-merges-rules-and-setup, NUC-releases-are-semver-tags §6, the template's ADR of
  the three lanes, TEST-copies-keep-foreign-identifiers.

## Blocked by

- docs/plan/take-up-v0-18-0/01-run-nuc-0-16-4.md

## Mode

with the human: the merge by hand of the template's files takes judgments, and the human sets the
repository's settings.
