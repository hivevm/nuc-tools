# Ticket: The ADRs of the repository settings sensor

## What to build

The proposed ADRs that the port of the sensor needs, through `propose-adr`, for the human to accept
before ticket 03 starts:

- `nuc` starts `gh` for `nuc sense repo-settings` alone, on instruction only: a successor of
  ARCH-rules-ported-or-declared whose clause on the processes names `gh` beside git and the program
  of a declared check, and of the clause of API-sensors-ported-or-own that leaves `repo-settings`
  unported;
- the command: its name, its option `--root`, how it finds `gh` and the stand-in its tests use,
  whether it hands `gh` the `--jq` expressions of the script or reads the JSON itself, what it
  prints, its exit codes, and each way it differs from the script.

## Acceptance criteria

- [ ] Given the drafts, when `nuc gate` runs, then the plain rules sensor names no long sentence in
      them and `nuc check` passes.
- [ ] Given a successor of an accepted ADR, when it is proposed, then its *Applies to* keeps each
      path the old one names and the Decision still binds, and the hand-off names each path it
      drops.
- [ ] Given the human's acceptance, when the ADRs flip, then each superseded ADR flips in the same
      change and the citations move as section 5 of `propose-adr` says.

## Read first

- Touches: `docs/adr/`
- ARCH-rules-ported-or-declared, API-sensors-ported-or-own, API-remap-names-its-differences,
  API-command-line-explains-clauses; the template's NUC-template-bash-moves-into-nuc §1, §2 and
  NUC-checks-run-by-nuc §5.
- The script and its self-test at template release v0.18.0:
  `.github/scripts/sensor-repo-settings.sh`, `.github/scripts/test-sensor-repo-settings.sh`.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: each ADR needs the human's acceptance.
