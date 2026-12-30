# Ticket: Release nuc 0.16.8 with the setup

## What to build

The release of `nuc` 0.16.8, a patch under OPS-nuc-minor-names-its-floor, which carries `nuc setup`:
the bump, the tag, the notes that name each difference from the two scripts, the Feature, this
repository's pin, and a comment on nuc-tools#288 that tells the template which release carries the
setup.

## Acceptance criteria

- [ ] Given the merged tickets 07, 08, and 09, when the release is cut, then its notes name the
      command, its interface, and each difference from the scripts.

## Read first

- Touches: `Cargo.toml`, `src/pin.rs`, `release/gate/`, `nuc.toml`, `.devcontainer/`
- *Cutting a release* of `CONTRIBUTING.md`.

## Blocked by

- docs/plan/port-template-bash/08-setup-close.md
- docs/plan/port-template-bash/09-upgrade-keeps-a-sourced-library.md

## Mode

with the human: a release and a comment on an issue are the maintainer's to approve.
