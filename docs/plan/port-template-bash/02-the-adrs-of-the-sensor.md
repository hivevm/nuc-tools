# Ticket: The ADRs of the repository settings sensor

## What to build

The proposed ADRs that the port of the sensor needs, through `propose-adr`, for the human to accept
before ticket 03 starts:

- `nuc` starts `gh` for `nuc sense repo-settings` alone, on instruction only: a successor of
  ARCH-rules-ported-or-declared, now ARCH-rules-ported-gh-for-settings, whose clause on the
  processes names `gh` beside git and the program of a declared check, and of the clause that leaves
  `repo-settings` unported, in
  API-sensors-ported-or-own, now API-sensors-ported-settings-through-gh;
- how `nuc` finds `gh`, what of the environment and of the git configuration reaches it, and who may
  name another program, as a decision of security: the template proposed a stand-in first on the
  `PATH` of the tests and no variable that names a program;
- the command: its name, its option `--root`, that it hands `gh` the script's `--jq` expressions and
  reads only what `gh` prints, as the template proposed, its report on a tree without the GitHub
  adapter, what it prints, its exit codes, and each way it differs from the script.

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
- ARCH-rules-ported-gh-for-settings, SEC-gate-jobs-split-declared-checks,
  API-sensors-ported-settings-through-gh, API-remap-names-its-differences,
  API-tree-without-adapter-reports-nothing, API-command-line-explains-clauses; the template's
  NUC-template-bash-moves-into-nuc §1, §2 and NUC-checks-run-by-nuc §5.
- The script and its self-test at template release v0.18.0:
  `.github/scripts/sensor-repo-settings.sh`, `.github/scripts/test-sensor-repo-settings.sh`.
- The template's proposal in its comment on nuc-tools#288 of 2026-12-30.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: each ADR needs the human's acceptance.
