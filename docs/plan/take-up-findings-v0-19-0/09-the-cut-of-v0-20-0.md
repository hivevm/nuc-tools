# Ticket: The cut of template release v0.20.0

## What to build

The pull requests against hivevm/nuc that carry the template's part of the findings, opened on
the human's instruction. The template's maintainer merges them
(OPS-nuc-tools-governs-the-template). They carry:

- **`propose-adr`** (hivevm/nuc#204). The skill says when an ADR whose list the review of its
  implementation completes is handed to the human for acceptance: once that review has ended.
  Until then each difference the review finds returns as a revision of the proposed ADR. Its
  `supersede.md` drops the sentence that `nuc remap` reads no file under `docs/adr/`.
- **NUC-template-learns-from-projects** (hivevm/nuc#220). The sentence after its clauses names
  OPS-template-findings-get-answered as the home of the removed clause 5. This is the template's
  correction in place (OPS-template-corrects-in-place), in a commit of ADRs only, with its lines
  of the budget list and of `docs/adr/NUC.blobs`.
- **Section 7 of `normalize`.**
  - One sentence says that the rule on commits of ADR text apart does not bind a take-up
    (hivevm/nuc#215). See the open question below.
  - Step 5 names `nuc remap` for the move, and the form `OPS-<slug> §n of hivevm/nuc-tools` for a
    home the tree lacks.
  - A step names the rebuild of the Dev Container after a `minimum` rises, with a hand-off note
    for the next session before it (hivevm/nuc#225).
- **`CONTRIBUTING.md`** (hivevm/nuc#218). *Integration branches* loses the step of the template's
  own correction with its budget lines.

Each file that the budget list counts rises or falls by what the change adds. The hand-off names
each rise for the maintainer to accept (OPS-template-rule-text-is-budgeted §3).

Open question for the human, raised by the plan: NUC-procedures-are-skills §3 says a skill must not
state a rule. The sentence of hivevm/nuc#215 exempts a take-up from a rule. The other home is a
second bullet of NUC-decisions-are-proposed-then-accepted §4, beside the normalization, by the
template's correction in place. The session asks before it writes the sentence.

## Acceptance criteria

- [ ] Given the merged pull requests, when `nuc gate` of 0.16.14 runs on the template's tree, then
      it passes.
- [ ] Given `git grep OPS-template-findings-are-read` on the template's tree, when it runs, then it
      finds the name in no file but the notes of earlier releases.
- [ ] Given the template's `CONTRIBUTING.md`, when it is read, then no step names the template's
      correction or `docs/budget.txt`.
- [ ] Given section 7 of `normalize`, when a session follows it, then it names one way to the new
      `nuc` and the qualified form.
- [ ] Given the hand-off, when the maintainer reads it, then it names each finding each pull
      request answers and each rise of the budget.

## Read first

- Touches: hivevm/nuc (through pull requests only): `.agents/skills/propose-adr/`,
  `.agents/skills/normalize/SKILL.md`, `docs/adr/NUC-template-learns-from-projects.md`,
  `docs/adr/NUC.blobs`, `docs/budget.txt`, `CONTRIBUTING.md`
- The issues #204, #215, #218, #220, and #225 of hivevm/nuc.
- OPS-template-corrects-in-place, OPS-template-rule-text-is-budgeted, NUC-procedures-are-skills.
- Golden path: template-governance ticket 09, in
  `git show 7dbe7642^:docs/plan/template-governance/09-the-cut-in-the-template.md`.
- NUC-main-only-via-pr §2: nothing leaves this machine without the human's instruction.

## Blocked by

- docs/plan/take-up-findings-v0-19-0/08-release-0-16-14.md

## Mode

with the human: the pull requests leave this machine and are another repository's to merge, and
DEV-one-agent-one-ticket allows no unattended work.
