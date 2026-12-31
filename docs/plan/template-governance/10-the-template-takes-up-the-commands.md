# Ticket: The template takes up `nuc sense repo-settings` and `nuc setup`

## What to build

The pull requests against hivevm/nuc that take up the commands of `nuc` 0.16.7 and 0.16.8, opened
on the human's instruction, beside the cut of ticket 09 in template release v0.19.0. The template's
maintainer asked for them on nuc-tools#300 on 2026-12-31. Until they land, `nuc setup` refuses every
tree the template ships, since each still holds the scripts (`setup/open:script`,
`setup/close:script`). Both tickets touch `CONTRIBUTING.md`, `nuc.toml`, and the `NUC-` ADRs, so
one hand makes them. They carry, as the comment lists them at 4420d33:

- `minimum` of the template's `nuc.toml` at the release ticket 09 names, at least 0.16.9 for the
  fix of #303, since the template runs `nuc blobs` and `nuc budget --lower` itself;
- the deletion of `.github/scripts/sensor-repo-settings.sh`,
  `.agents/skills/setup-project/setup.sh`, and `.github/scripts/setup.sh`, each with its self-test,
  in one change (NUC-template-bash-moves-into-nuc §3);
- the deletion of `.agents/lib/`, which no script of the template sources after that;
- the five `[[check]]` tables of `nuc.toml` that run those self-tests and ShellCheck on them, and
  the header lines that name them;
- each mention of the scripts moved to the commands: `TEMPLATE-SETUP.md`, `CONTRIBUTING.md`,
  `README.md`, the skills `setup-project` and `normalize`, and the `NUC-` ADRs that name them.
  Those change by the template's correction in place (OPS-template-corrects-in-place), in a commit
  of ADRs only, with their lines of `docs/budget.txt` and `docs/adr/NUC.blobs`;
- each difference of the commands from the scripts, in the hand-off and the notes of v0.19.0:
  among them `--repo` for `--root`, no variable `GH`, the keys of `nuc`, and the differences
  API-setup-close-names-side-effects §12 (now API-setup-close-removes-budget-list) lists.

## Acceptance criteria

- [ ] Given the take-up, when `nuc gate` of 0.16.10 runs on the template's tree, then it passes and
      runs no script of the three.
- [ ] Given the template's tree after the take-up, when `nuc setup --open` runs, then it lists
      what the setup leaves open instead of refusing the tree.
- [ ] Given `git grep` on the template's tree for the three script paths and `.agents/lib/`, when
      it runs, then it finds none outside the notes of earlier releases.
- [ ] Given the hand-off, when the maintainer reads it, then it names each difference of the
      commands from the scripts.

## Read first

- Touches: hivevm/nuc (through pull requests only)
- The two comments of 2026-12-31 on hivevm/nuc-tools#300.
- API-sensors-ported-settings-read-inside and
  API-setup-close-names-side-effects (now API-setup-close-removes-budget-list), for the differences
  of the commands; OPS-template-bash-moves-into-nuc §3.
- The template's `main`, read with `gh api`.
- NUC-main-only-via-pr §2: nothing leaves this machine without the human's instruction.

## Blocked by

- docs/plan/template-governance/08-release-0-16-10.md

## Mode

with the human: the pull requests leave this machine and are another repository's to merge, and
DEV-one-agent-one-ticket allows no unattended work.
