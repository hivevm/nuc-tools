# Ticket: nuc setup --close closes the core's part of the setup

## What to build

The core's part of `nuc setup --close`, which removes the setup file and what exists only for it:
`TEMPLATE-SETUP.md`, the README's notes that point at it, its row in the Project Layout, the
`[[check]]` tables of the skill, the skill and its pointer, and the template's plan and backlog that
the commit of the setup file added. It refuses, and removes nothing, on the template's title and on
a copy no commit holds. Its core takes the files it edits, the listings of `docs/plan/` and
`docs/backlog/`, and the paths the commit of the setup file added, as values, and returns the edits
and removals as a plan, which the shell writes, as the core of `nuc upgrade` does
(API-setup-reads-the-repository-itself §9). The cases of `--close` of the core's self-test hold; the
adapter's part is ticket 09.

It removes the interim texts of ticket 07 that say the close is not built: the sentence of the
README's entry of `nuc setup` that starts "This `nuc` does not close a setup yet", the sentence
"The close is not built yet." of the building block Setup in `docs/ARCHITECTURE.md`, and the usage
error of `Mode::Close` in `src/shell/setup.rs` with its comment.

## Acceptance criteria

- [ ] Given each case of `--close` of the core's self-test at template release v0.18.0, when the
      command runs on its fixture repository, then the tree and the output are those the case
      expects.
- [ ] Given a file the project wrote under `docs/plan/` or `docs/backlog/`, when the close runs,
      then the file stays and the output names it as kept.
- [ ] Given the template's title in the README, or a setup file no commit holds, when the close
      runs, then it exits 2 and changes nothing.
- [ ] Given a path the close would remove that resolves outside the repository, when the close runs,
      then it exits 2 and names it (Q-12).

## Read first

- Touches: the core module of the setup under `src/`, `src/shell/`, `tests/contract.rs`
- The ADR of ticket 06, its clause 9 above all; API-upgrade-merges-rules-and-setup for the plan;
  the seam of ticket 07.

## Blocked by

- None (can start immediately)

## Mode

with the human: the close rewrites a project's tree; the human reviews what it removes.
