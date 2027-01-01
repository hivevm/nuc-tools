# Ticket: The ADRs of the seven checks

## What to build

Through `propose-adr`, with the human, this ticket drafts the seven new ADRs of the checks of
#332. It drafts the one successor the spec's *ADR impact* names beside them. Each decides its
check as the spec's *Implementation decisions* describe it, and names the alternatives listed
there. Each is
reviewed, so that its ticket can implement it before the acceptance
(NUC-decisions-are-proposed-then-accepted §4).

- **The successor of API-sensors-ported-pass-take-ups** (now API-sensors-join-by-own-adrs)
  restates it whole, with `Supersedes:` (DEV-own-clauses-change-by-supersession). It changes only
  these parts:
  - a sensor of `nuc`'s own, and an option of `nuc`'s own on a ported sensor, join by an ADR that
    names it in `Extends:`;
  - the report of `repo-settings` carries the points its new ADR adds, after the script's;
  - its *Out of scope* no longer names the Dependabot settings.
- **Check 1** names the words it reads as paths, and whether a `NUC-` ADR is read (it is not).
- **Check 2** names the name pattern, the forms that name a test's file, and its three reasons.
  It says which cases of the two scripts of mbrigl/opamp-fleet it takes.
- **Check 3** names the sensor `adr-text`, its range and arguments, its report, and `--require`.
  It lists the parts of hivevm/ocelli's variant it does not take, each with its reason. Its
  *Enforcement* cites NUC-decisions-are-proposed-then-accepted too, as the self-test it replaces
  does.
- **Check 4** names the words it reads, the objects it asks git for, the reasons `unreachable` and
  `shallow`, and the files it skips.
- **Check 5** names the options, their syntax, and which form each combines with.
- **Check 6** names when `--require` fails, and that the report keeps its bytes.
- **Check 7** names the two `gh` calls, the two points, their wording, and the expectation.

The ticket also drafts the change of G-12 for the human: `repo-settings` reports as the script of
v0.18.0 did, plus the two Dependabot points. The draft stands in the hand-off; ticket 12 lands it.

This ticket writes only ADR text, about 1,500 lines. It cannot be cut below 400 lines: each ADR is
one decision, and the human reviews them as one set. The review reads them clause by clause.

## Acceptance criteria

- [ ] Given the eight drafts, when `nuc gate` runs from the repository root, then it passes.
- [ ] Given each draft, when the human reads it, then it names its check of #332, its
      alternatives, and the test its *Enforcement* asks.
- [ ] Given the successor, API-sensors-join-by-own-adrs, when it is compared with
      `API-sensors-ported-pass-take-ups`, then it differs only in the three parts above.
- [ ] Given `nuc sense plain-rules --require` on the drafts, when it runs, then it passes.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- `.agents/skills/propose-adr/SKILL.md`; API-clause-citations-name-held-clauses as the prior art of
  a rule off by default; API-sensors-ported-pass-take-ups (now API-sensors-join-by-own-adrs)
  whole.
- The scripts each check ports, read by `env -u GH_TOKEN -u GITHUB_TOKEN /usr/bin/gh api`, as #332
  names them.
- The spec's *Implementation decisions*.

## Blocked by

- None (can start immediately)

## Mode

with the human: an ADR is the human's to accept, and G-12 is the human's text.
