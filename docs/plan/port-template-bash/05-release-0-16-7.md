# Ticket: Release nuc 0.16.7 with the sensor

## What to build

The release of `nuc` 0.16.7, a patch under OPS-nuc-minor-names-its-floor, which carries
`nuc sense repo-settings`: the bump, the tag, the notes that name each difference from the script,
the Feature, and this repository's pin. A comment on nuc-tools#288 tells the template which release
carries the sensor, so that its release can delete the script.

## Acceptance criteria

- [ ] Given the merged tickets 03 and 04, when the release is cut, then its notes name the command,
      its interface, and each difference from the script.
- [ ] Given the release, when this repository pins it, then its own copy of the script stays until
      it takes up the template release that deletes it.

## Read first

- Touches: `Cargo.toml`, `src/pin.rs`, `release/gate/`, `nuc.toml`, `.devcontainer/`
- *Cutting a release* of `CONTRIBUTING.md`; the chain of 0.16.6 (#292, features#30, #294).

## Blocked by

- docs/plan/port-template-bash/04-the-sensor-reads-the-rulesets-and-secret-scanning.md

## Mode

with the human: a release and a comment on an issue are the maintainer's to approve.
