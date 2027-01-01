# Ticket: The release of template v0.20.0

## What to build

The release pull request against hivevm/nuc and the notes of v0.20.0, by the steps of *Cutting a
template release* in this repository's `CONTRIBUTING.md`. The maintainer merges the pull request
and tags its merge commit (OPS-template-cuts-its-releases §1).

- **The template pin.** Once nuc 0.16.14 is out, a pull request raises `minimum` in `nuc.toml`
  and the nuc Feature in the Dev Container lock to 0.16.14, as #212 and #223 of hivevm/nuc did.
- **The release pull request.** It moves the `Template release` line to v0.20.0. Where the
  template changed a check after the cut of ticket 08, 0.16.14 places v0.20.0 wrongly, and the
  session stops and asks the human.
- **The pace.** Before the cut, the session asks the maintainer whether the pace of releases
  resumes, and the notes record the answer (OPS-template-pace-suspended-until-asked §3).
- **The notes.** From `nuc sense release-notes` and what changed. They carry:
  - the version, a minor, with its reason (OPS-template-cuts-its-releases §2);
  - step 1, which updates `nuc` to 0.16.14 and raises the `minimum`, the Feature lock, and the
    pin of the nuc Action (hivevm/nuc#213);
  - the rebuild of the Dev Container (hivevm/nuc#225);
  - the form `OPS-<slug> §n of hivevm/nuc-tools` for a citation by hand (hivevm/nuc#219, #221);
  - the corrected map of v0.19.0 for a project that takes up both: the home of hivevm/nuc#220 and
    the marked *Latitude* of hivevm/nuc#216;
  - the release sum of the budget list and the figure of `nuc sense rule-load` (Q-13).
- **The trial.** The session follows the draft notes with nuc 0.16.14, in a clone of a derived
  project on v0.19.0. It corrects what they miss before a review reads them.
- **The answers.** Once the tag is out, a comment on each finding of the spec names where the
  release answers it. The session drafts them, and they are sent on the human's instruction.

## Acceptance criteria

- [ ] Given the merged release pull request, when `nuc gate` of 0.16.14 runs on the template's
      tree, then it passes, and `minimum` names 0.16.14.
- [ ] Given a twin of a derived project on v0.19.0, when it follows the notes, then it passes
      `nuc gate` after the listed judgments and the rebuild.
- [ ] Given the notes, when the maintainer reads them, then they name each step of the trial
      beyond the judgments, or say there is none (G-15).
- [ ] Given each finding of the spec, when v0.20.0 is tagged, then a drafted answer names what
      answers it (G-17).

## Read first

- Touches: hivevm/nuc (through pull requests only): `README.md`, `nuc.toml`,
  `.devcontainer/devcontainer-lock.json`; `.scratch/` for the notes
- `CONTRIBUTING.md`, *Cutting a template release*; OPS-template-cuts-its-releases,
  OPS-template-pace-suspended-until-asked, OPS-template-rule-text-is-budgeted §5.
- The notes of v0.19.0 (`gh release view v0.19.0 -R hivevm/nuc`), their map and Addendum.
- NUC-main-only-via-pr §2.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/10-release-0-16-14.md

## Mode

with the human: the pull request and the comments leave this machine, the tag is the maintainer's,
and DEV-one-agent-one-ticket allows no unattended work.
