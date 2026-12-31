# Ticket: The OPS- homes of the moved clauses

## What to build

The proposed `OPS-` ADRs, through `propose-adr`, one per moved decision, each binding the template's
repository under the governance ADR of ticket 01:

- the whole of NUC-rule-text-is-budgeted, clauses 1 to 4 of v0.18.0, and clause 5, the release sum,
  of the template's main at d7d9d3f. It says that the template's tree keeps the budget list;
- clause 1 of NUC-template-work-is-paced, and the pace of the template's own normalization. Clause
  3 stays in the template;
- clauses 2, 3, 7, and 8 of NUC-releases-are-semver-tags, the cut of a release;
- the third bullet of clause 4 and the sentence of clause 6 of
  NUC-decisions-are-proposed-then-accepted, the template's correction in place;
- NUC-template-bash-moves-into-nuc, with the release past which it goes.

Each ADR takes the identifier that OPS-nuc-tools-governs-the-template §1 gives it, word for word:
that ADR is accepted, so its table keeps its code spans and no slug changes. Each ADR names the
`NUC-` clauses it holds by identifier, number, and bold title. Ticket 04 builds its table of moved
clauses from these names.

## Acceptance criteria

- [ ] Given the drafts, when `nuc gate` runs, then the plain rules sensor names nothing in them and
      `nuc check` passes.
- [ ] Given each draft, when the human compares it with the `NUC-` clause it holds, then it changes
      no duty, and each wording change is named in its Context.
- [ ] Given clause 3 of NUC-template-work-is-paced, when the pace home is drafted, then it adds only
      the template's own normalization pace and restates nothing of clause 3.
- [ ] Given the human's acceptance, when the ADRs flip, then only their status lines change.

## Read first

- Touches: `docs/adr/`
- The six `NUC-` ADRs at template release v0.18.0, read with `git show refs/template/v0.18.0:`.
- NUC-rule-text-is-budgeted of hivevm/nuc at d7d9d3f, read with `gh api`, for clause 5.
- Issue hivevm/nuc-tools#300, the table of what is self-management.
- The ADR ticket 01 lands.
- Skill: `propose-adr`.

## Blocked by

- docs/plan/template-governance/01-the-governance-adr.md

## Mode

with the human: the drafting may start at once, but the acceptance waits for ticket 03, whose
restated Non-Goal the human lands first. Each ADR needs the human's acceptance, and
DEV-one-agent-one-ticket allows no unattended work.
