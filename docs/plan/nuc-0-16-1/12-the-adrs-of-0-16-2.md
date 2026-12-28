# Ticket: The ADRs of 0.16.2

## What to build

Milestone 0.16.2. Propose, through `propose-adr`, every ADR the tickets of 0.16.2 need, each after a
round of questions with the human, and have the batch read in one fresh review:

- a new ADR of the command `nuc budget --lower`, under the command-line contract of
  API-command-line-and-claim-exits: it lowers each line of `docs/budget.txt` whose text is now
  shorter and never raises one; the ratchet stays as NUC-rule-text-is-budgeted decides (#236, point
  1);
- a successor of API-sensors-ported-to-the-list, whose set of sensors is closed to those ported from
  the template: a sensor of `nuc`'s own lists, for each accepted ADR, the files that cite it (#236,
  point 2). Its report keeps API-command-line-and-claim-exits §5, the standard output and nothing
  else there;
- a successor of API-command-line-and-claim-exits, whose clause 10 takes one name: each rule's
  metadata names the clauses it decides, and `nuc explain <ADR> [§n]` lists the rules, their keys,
  and the sensors (#236, point 3);
- a successor of API-gate-runs-the-carried-list, which owns the list `nuc` carries for each template
  release: the list for v0.17.0 and later drops `docs/check-lists`, and a tree on v0.17.0 whose
  `nuc.toml` still names it stays green (#236, point 4; Q-6);
- a successor of the successor of
  API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks) accepted in ticket
  01: `nuc upgrade` writes the release's `rules` list into `nuc.toml`, keeping each rule the
  project added, and leaves the setup parts out of a tree without a setup guide;
- the locale `boundary/core` decides in. From the floor on the template ships no bash, so only
  `boundary/core` differs: a Unicode space between `gh` and `api` passes it
  (`docs/backlog/ported-checks-decide-in-the-c-locale.md`). The gap of `budget/size` lies on v0.13.1
  to v0.13.3, below the floor;
- whether `nuc measure --branch` counts messages from before the branch (#236). This ticket finds
  out with a fixture of transcripts; where it does, an ADR on what `--branch` counts joins the
  batch, since it changes what `nuc measure` prints.

## Acceptance criteria

- [ ] Given each ADR, when it is proposed, then `nuc check` passes and the plain-rules sensor names
      no long sentence in it.
- [ ] Given each ADR, when it is proposed, then it names the ADR it supersedes, or says that it
      supersedes none.
- [ ] Given the batch, when one fresh review has read it, then its findings are answered before the
      stop.
- [ ] Given the maintainer's acceptance of the batch, when the ADRs flip, then the ADRs they
      supersede flip in the same change, and the citations move as `propose-adr` section 5 says.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: NUC-rule-text-is-budgeted, API-budget-counts-adrs-in-force, NUC-decisions-cite-tests,
  API-command-line-and-claim-exits, API-sensors-ported-to-the-list, API-rules-read-the-carried-list,
  API-gate-runs-the-carried-list, API-floor-at-v0-16-0, API-reads-outside-measure-alone, the
  successor of API-upgrade-keeps-sourced-libraries (now API-upgrade-writes-pin-drops-checks),
  DEV-checks-change-here-against-copies
- Issue: #236, points 1 to 4, and its question on `nuc measure --branch`

## Blocked by

- docs/plan/nuc-0-16-1/11-this-repository-takes-up-0-16-1.md

## Mode

with the human: it proposes every ADR of its milestone, each after a round of questions with the
human, has them read in one fresh review, and stops once for the maintainer's acceptance of the
batch. The code tickets of the milestone follow without a further stop.
