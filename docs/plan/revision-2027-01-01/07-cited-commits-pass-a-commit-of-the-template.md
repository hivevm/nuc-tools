# Ticket: A commit of the template that a document cites does not fail docs/cited-commits

## What to build

The pin of nuc 0.16.15 left `docs/cited-commits` off here, since accepted ADRs hold what it finds,
"until a normalization restates those ADRs" (the comment of the `rules` array in `nuc.toml`). The
design revision of nuc-0-16-15 ran the rule on this tree at ed0b9f5b, in a clone of the
maintainer's checkout: 64 findings, all `unreachable`, 60 of them in ADRs. They name 16 commits:

- 14 are commits of `hivevm/nuc`, the template, such as e3be5dd2 and ebf7c7a7, the pins of the
  runner. The clone holds them because `nuc upgrade` asks for the template's tags under
  `refs/template/` (README, *Commands*, `nuc upgrade`). The citations are right: the
  project ADRs of the template's governance and of the take-ups cite the template's commits. A
  normalization would restate them as they read.
- 2 are commits of this repository that a rebase rewrote: 1ff88b0 (now f66cf40a) and 68deb76, in
  DEV-mutants-sensor-runs-on-instruction. Ticket 08 of revision-2026-12-29 lists them for the
  normalization.

So the rule cannot be turned on after the normalization either. Its verdict on one tree also
depends on the clone: a clone from the host holds no commit of the template, and there a word that
names no object passes (API-cited-commits-reachable §4). The hooks of a checkout that took up a
release fail where CI passes.

API-cited-commits-reachable §5 decides this on purpose: "A commit that another branch holds and
`HEAD` does not reach fails too." Its clause 2 skips the `NUC-` ADRs because the commits they
cite are the template's. It did not weigh a project's own documents that cite the template. The
hand-off of nuc 0.16.15 named the doubt ("a commit of another repository passes or fails by the
refs the clone holds").

Draft the successor of API-cited-commits-reachable through `propose-adr`, with the alternatives
for the human, such as:

- a commit that a ref under `refs/template/` reaches passes, as one of the template's;
- a citation qualified by its repository, as `hivevm/nuc@e3be5dd2`, is not read, and a bare one is;
- the rule stays as it reads and the project rewrites its citations of the template.

Then implement the chosen form and turn the rule on in `nuc.toml` once the pin of a release that
carries it and the normalization let the tree pass.

## Acceptance criteria

- [ ] Given a fixture whose `docs/` cites a commit of a second repository that the clone holds
      under `refs/template/`, when `nuc check` runs with `docs/cited-commits` named, then the
      verdict is the one the accepted successor decides. It is the same as for a clone without
      that ref.
- [ ] Given a commit of the project that a rebase rewrote, when `nuc check` runs, then it still
      fails as `unreachable`.
- [ ] Given the change, when it lands, then an accepted ADR decides it, and `nuc explain
      docs/cited-commits` says how a commit of the template is read.

## Read first

- Touches: `src/rules/docs_cited_commits.rs`, `src/shell/cited.rs`, `tests/check.rs`, `nuc.toml`
- ADRs: API-cited-commits-reachable, DEV-own-clauses-change-by-supersession,
  DEV-checks-change-here-against-copies.
- Skill: `propose-adr`.

## Blocked by

- None (can start immediately)

## Mode

with the human: the successor changes an accepted decision, and the human chooses the form and
accepts it.
