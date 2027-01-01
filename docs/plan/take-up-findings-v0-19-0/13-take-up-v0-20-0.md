# Ticket: This repository takes up template release v0.20.0

## What to build

After this repository pins nuc 0.16.15, it carries template release v0.20.0, on a branch and pull
request of its own. It follows section 7 of the `normalize` skill and the notes of v0.20.0, as a
derived project, with what is its own:

- **The base and the other files.** `nuc upgrade v0.20.0` from `refs/template/v0.20.0` replaces
  the `NUC-` files, `AGENTS.md`, and `docs/adr/NUC.blobs`. The skills `propose-adr` and `normalize`
  and `CONTRIBUTING.md` are merged by each judgment it lists, by the command its `both` judgments
  name. The README's `Template release` line names v0.20.0.
- **The template's own step.** v0.20.0 removes the step of the template's correction from
  *Integration branches*. Here it becomes this repository's own text, beside *Cutting a template
  release*. It cites OPS-template-corrects-in-place §1.
- **The minimum.** `nuc.toml` keeps this repository's minimum, 0.16.15 by then, and the Dev
  Container lock keeps its Feature pin.
- **The commit.** The take-up stands in one commit, which `nuc sense review-binding` passes since
  0.16.14. Where the take-up moves a citation, the commit carries the map under `ADR map:`.
- **The template pin pull request.** Against hivevm/nuc, it raises `minimum` and the Feature lock
  to 0.16.15, on the human's instruction. The maintainer merges it.

## Acceptance criteria

- [ ] Given the tree, when `nuc gate` runs, then every check passes, and `docs/adr/NUC.blobs`
      equals the tag's.
- [ ] Given `nuc sense review-binding` on the branch, when it runs, then it lists no mixed commit.
- [ ] Given `CONTRIBUTING.md`, when it is read, then the step of the template's correction is this
      repository's own text. It cites its `OPS-` home.
- [ ] Given the README, when `docs/template-release` reads it, then it names v0.20.0.
- [ ] Given the hand-off, when it is read, then it names the two tags and each judgment taken. It
      names the template pin pull request.

## Read first

- Touches: `docs/adr/` (the `NUC-` files, `NUC.blobs`, the index), `AGENTS.md`, `CONTRIBUTING.md`,
  `.agents/skills/propose-adr/`, `.agents/skills/normalize/`, `README.md`, `nuc.toml`,
  `.devcontainer/devcontainer-lock.json`
- Skill `normalize`, section 7, as v0.20.0 ships it; the notes of v0.20.0.
- The upgrade successor of ticket 01.
- Golden path: the take-up of v0.19.0 here, hivevm/nuc-tools#318.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/12-release-0-16-15.md

## Mode

with the human: the merge by hand of the template's files takes judgments. The template pin pull
request leaves this machine, and DEV-one-agent-one-ticket allows no unattended work. The stop: the
session may fail twice to bring the tree to a passing gate. It then writes what it found into this
file and hands off.
