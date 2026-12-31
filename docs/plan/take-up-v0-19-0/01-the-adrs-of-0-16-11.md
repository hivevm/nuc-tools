# Ticket: The ADRs of 0.16.11

## What to build

Through `propose-adr`, this ticket proposes the ADRs that the human's answers to the spec's open
questions 1 to 5 call for. Each is reviewed, so that its ticket can implement it while it is still
proposed (NUC-decisions-are-proposed-then-accepted §4). With the recommended answers, there are
three:

- **The budget list leaves a derived tree.** Working title `API-budget-list-leaves-derived-trees`.
  - `nuc setup --close` removes `docs/budget.txt`.
  - On a tree without `TEMPLATE-SETUP.md`, `nuc upgrade` deletes the list whatever it holds,
    writes none, and lists no judgment for it.
  - The ADR narrows API-setup-close-names-side-effects §6, the rule of
    API-upgrade-merges-rules-and-setup on every other path, and clause 2 of
    OPS-template-rule-text-is-budgeted to the template's tree.
  - It names what `--open` prints, which is nothing new, and the keys and lines the close prints for
    the removal.
- **review-binding passes the removal of a `NUC-` ADR.** It narrows
  API-sensors-ported-settings-read-inside for `nuc sense review-binding`. A `NUC-` ADR accepted
  before the commit and deleted by it counts as corrected, where the commit's budget lines of it
  are deleted. The ADR says that it reads OPS-template-corrects-in-place §1 as covering a removal,
  and cites the maintainer's acceptance of the cut's removals on 2026-12-31.
- **This repository names the ADRs moved whole.** It narrows clauses 4 and 11 of
  API-citations-follow-the-clause-home, and what `docs/adr-refs` reads:
  - The list of ADRs moved whole holds every one that OPS-nuc-tools-governs-the-template §1 moves
    whole, the bash ADR among them.
  - `docs/adr-refs` passes a mention of such an ADR where the tree holds its `OPS-` home.
  - The contract of `decides` passes a `NUC-` half where the table of moved clauses holds its row
    and the test copy of v0.18.0 holds the clause under the row's title.
  - The ADR states that the bash ADR has no row in the table of clause 4 of
    API-citations-follow-the-clause-home, since no message of `nuc` cites it, and that the
    citation without a clause of its clause 6 changes no byte.

Where the human answered a question otherwise, the ticket drafts what the answer asks: successors,
no ADR, or an ADR for `nuc budget --lower`.

## Acceptance criteria

- [ ] Given the spec's answers, when the session ends, then each ADR they call for is `proposed`
      under `docs/adr/` with its index row. Each names what it narrows and its alternatives, the
      options of the open questions among them.
- [ ] Given each proposed ADR, when `nuc gate` and `nuc sense plain-rules --require` run, then
      neither reports it.
- [ ] Given the review of the `propose-adr` skill, when it has run, then each must-fix is fixed and
      the hand-off names the commits of ADRs that the human reviews.
- [ ] Given the ADR on `docs/adr-refs`, when its *Decision* is read against the dry run of the
      spec's question 1, then each of the 34 lines in accepted ADRs either passes under it or is
      named as moved by the map.

## Read first

- Touches: `docs/adr/` (new ADRs and `docs/adr/README.md`'s index)
- The spec of this directory, its open questions and *ADR impact*.
- `propose-adr` skill; the narrowing precedent API-release-notes-sum-the-budget.
- API-setup-close-names-side-effects §6 and §12, API-upgrade-merges-rules-and-setup (*every other
  path*), OPS-template-rule-text-is-budgeted §2, API-budget-silent-on-derived-trees *Out of
  scope*, API-citations-follow-the-clause-home §4 and §11 and its *Out of scope*,
  API-sensors-ported-settings-read-inside (*Standard output*), OPS-template-corrects-in-place.
- `.scratch/cut-v0-19-0-handoff.md`, *Doubts* of PR 1 (review-binding) and *Findings for
  nuc-tools*.
- The dry run: clone `main` outside the checkout, delete the three removed `NUC-` files, run
  `nuc check`, and read the `docs/adr-refs` lines.

## Blocked by

- None (can start immediately once this plan has landed)

## Mode

with the human: every ADR waits for the human's review and acceptance, and DEV-one-agent-one-ticket
allows no unattended work. The stop: once each ADR is proposed and reviewed, the session hands off.
