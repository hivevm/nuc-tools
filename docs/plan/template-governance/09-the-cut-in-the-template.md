# Ticket: The cut in the template for v0.19.0

## What to build

The pull requests against hivevm/nuc that cut its self-management for template release v0.19.0,
opened on the human's instruction. The template's maintainer merges them. The pace of template
releases is suspended since 2026-12-31 (nuc-tools#300), so v0.19.0 may come before 2027-01-11, and
the session asks the human before the cut whether the pace resumes. They carry:

- the removal of NUC-rule-text-is-budgeted and NUC-template-bash-moves-into-nuc, the latter with
  the take-up of `nuc` 0.16.8 that v0.19.0 carries;
- the split ADRs without their moved parts: NUC-template-work-is-paced,
  NUC-template-learns-from-projects, NUC-releases-are-semver-tags, and
  NUC-decisions-are-proposed-then-accepted, with the clauses that stay;
- each mention of a moved clause in `AGENTS.md`, the skills, and the documents, moved by the map;
- the map from each moved `NUC-` clause to its `OPS-` home, for the notes of v0.19.0;
- *Cutting a release* of `CONTRIBUTING.md`, which leaves the template;
- the part on the template's own repository of the design revision's template-findings reference;
- the lines of removed text in the template's budget list. GitHub's template copies the list into
  each new project, which keeps it until `nuc setup --close` removes it; the take-up spec of
  v0.19.0 adds that removal and the deletion in projects already set up;
- the deletion of the backlog entry ticket 01 moved;
- `minimum = "0.16.10"` in the template's `nuc.toml`.

A comment on hivevm/nuc-tools#300 names each deviation of this plan from the issue. They are the
clauses of the releases and decisions ADRs that stay, clause 3 of the pace ADR that stays, the
shorter list of step 5, and the renumbered goals. The `normalize` skill's citation of clause 3
stays.

## Acceptance criteria

- [ ] Given the cut, when `nuc gate` of 0.16.10 runs on the template's tree, then it passes.
- [ ] Given a twin of a derived project on v0.18.0, when the cut's files replace its base, then
      `nuc check` of 0.16.10 cites each moved clause by its `OPS-` home and reports no budget
      finding.
- [ ] Given the map, when each moved clause is looked up, then it names its `OPS-` home and the
      clause it holds, and no moved clause is missing.
- [ ] Given the comment on #300, when the template's maintainer reads it, then it names each
      deviation with its reason.

## Read first

- Touches: hivevm/nuc (through pull requests only), `docs/adr/` of this repository for the map
- The `OPS-` ADRs of tickets 01 and 02; NUC-releases-are-semver-tags §7 for the map of a re-cut.
- Issue hivevm/nuc-tools#300, the tables of what moves.
- The template's `main`, read with `gh api`, since v0.19.0 also removes the hooks ADR
  that NUC-hooks-and-index-run-nuc superseded.
- NUC-main-only-via-pr §2: nothing leaves this machine without the human's instruction.

## Blocked by

- docs/plan/template-governance/08-release-0-16-10.md

## Mode

with the human: the pull requests leave this machine and are another repository's to merge, and
DEV-one-agent-one-ticket allows no unattended work.
