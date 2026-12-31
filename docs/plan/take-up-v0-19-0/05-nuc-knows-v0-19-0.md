# Ticket: nuc knows template release v0.19.0

## What to build

`nuc` reads a tree whose README names v0.19.0 as v0.19.0, not as v0.18.0. The session compares
the template's `main` after the cut with v0.18.0 and decides which list checks v0.19.0:

- v0.17.0's, if no check of the template changed;
- otherwise one of its own, with the ADR that decides the change
  (DEV-checks-change-here-against-copies).

`nuc upgrade` takes a twin of a derived project on v0.18.0 to v0.19.0. The tag does not exist yet,
so the twin reads an annotated tag that the session makes locally on the cut's merge commit, in a
clone outside this checkout. After the listed judgments, the twin passes `nuc gate`:

- the three removed `NUC-` files are deleted;
- the budget list is gone (ticket 02);
- each own citation of a moved clause is dropped or names its home in a code span, as step 4 of
  the notes says. A derived twin has no `OPS-` file.

Each step of the notes of v0.19.0 that `nuc upgrade` does not do is named in the hand-off. These
steps are candidates for the notes or for a finding (G-15).

The two template-governance tickets that block this one close once the cut's pull requests are
merged on the template's `main`; the tag is not needed. Once `gh pr view` shows them merged, the
first commit of this ticket deletes `docs/plan/template-governance/09-the-cut-in-the-template.md`
and `docs/plan/template-governance/10-the-template-takes-up-the-commands.md`. Those two files are
still in the tree when this ticket is claimed, so the plan frontier shows it as blocked. It is
claimed by the maintainer's instruction, and its hand-off names that.

## Acceptance criteria

- [ ] Given a tree whose README names v0.19.0, when `nuc check` runs, then it reads the tree as
      v0.19.0 and reports what it reports on the same tree named v0.18.0. Any difference is listed
      with its ADR.
- [ ] Given the table of known releases, when its test runs, then it holds v0.19.0 and the list
      that checks it.
- [ ] Given a twin of a derived project on v0.18.0 and the local tag v0.19.0 on the cut's `main`,
      when `nuc upgrade v0.19.0` runs and the judgments it lists are done, then `nuc gate` passes
      and the twin holds no `docs/budget.txt`.
- [ ] Given the hand-off, when it is read, then it names each step of the draft notes of v0.19.0
      beyond the judgments, or says that there are none.

## Read first

- Touches: `src/placement.rs`, `src/gate/` (the lists per release), `tests/releases.tsv`,
  `tests/releases.rs`, `nuc.toml` (the comment that names the releases nuc places)
- API-floor-at-v0-16-0, API-gate-runs-lists-per-release,
  API-upgrade-merges-rules-and-setup (now API-upgrade-deletes-the-budget-list),
  DEV-checks-change-here-against-copies.
- The template's `main` after template-governance tickets 09 and 10, read in the clone
  `/tmp/nuc-cut` or with `gh api`. `.scratch/cut-v0-19-0-handoff.md`, *The map of v0.19.0* and
  *Release-notes draft*.
- Golden path: the take-up of v0.18.0 into nuc (7a210872), its part on `KNOWN` and
  `tests/releases.tsv`.

## Blocked by

- docs/plan/take-up-v0-19-0/02-tracer-the-budget-list-leaves-a-derived-tree.md
- docs/plan/template-governance/09-the-cut-in-the-template.md
- docs/plan/template-governance/10-the-template-takes-up-the-commands.md

## Mode

with the human: it changes what every derived project's checks decide, and DEV-one-agent-one-ticket
allows no unattended work.
