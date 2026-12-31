# Ticket: The ADR that nuc-tools governs the template

## What to build

The proposed `OPS-` ADRs, through `propose-adr`, for the human to accept:

- the governance: nuc-tools governs the template's backlog, plans, release pace, rule-text budget,
  and the reading of findings. hivevm/nuc keeps only what a derived project carries. Its changes
  arrive as pull requests that nuc-tools plans and its sessions open on the human's instruction
  (NUC-main-only-via-pr §2). Projects report to hivevm/nuc and know nothing of nuc-tools. The rule
  of 2026-12-20 that nuc-tools does no work in the template ends with it.
- the home of NUC-template-learns-from-projects §5: nuc-tools' planning and design revision read
  the open issues of the template-finding form in hivevm/nuc through `gh`, on the human's
  instruction. Each issue gets a plan or a reason, recorded and closed there.

The ticket also moves the backlog entry on folding the `NUC-` ADRs into this repository's backlog.
It reads the entry from the template's main, since v0.18.0 can hold an older text. Its deletion in
hivevm/nuc rides the cut of ticket 09.

## Acceptance criteria

- [ ] Given the drafts, when `nuc gate` runs, then the plain rules sensor names nothing in them and
      `nuc check` passes.
- [ ] Given the governance ADR, when the human reads it, then it names each clause of the template
      it takes over, by its `NUC-` identifier and number, and the ADR of ticket 02 that holds it.
- [ ] Given the backlog entry, when it lands here, then its text matches the template's main and it
      names its source commit.
- [ ] Given the human's acceptance, when the ADRs flip, then only their status lines change.

## Read first

- Touches: `docs/adr/`, `docs/backlog/`
- Issue hivevm/nuc-tools#300, decisions 1 and 2 and steps 1 to 4.
- The template's NUC-template-learns-from-projects §5 and NUC-main-only-via-pr §2, at v0.18.0.
- The entry `docs/backlog/normalization-folds-nuc-adrs.md` of hivevm/nuc at d7d9d3f, read with
  `gh api`.
- Clauses 6 to 8 of NUC-large-work-is-planned, for the backlog entry.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the drafting may start at once, but the acceptance waits for ticket 03, whose
restated Non-Goal the human lands first. Each ADR needs the human's acceptance, and
DEV-one-agent-one-ticket allows no unattended work.
