# Ticket: nuc merges the ADR index as a git merge driver

## What to build

The port the template asks of `nuc` for v0.18.0 (#240, the maintainer's answers of 2026-12-27):
`nuc` is the git merge driver of `docs/adr/README.md`, in place of the shim
`.githooks/merge-adr-index`, which v0.18.0 deletes. Clause 8 of the template's
`NUC-hooks-and-index-run-nuc`, whose text the maintainer confirmed on 2026-12-27, has the git
configuration name the command of `nuc` directly, and a clone set it only where `nuc` is on the
PATH. Without the configuration, git merges the index as text, with conflict markers. 0.16.0 waits
for it: the maintainer decided on 2026-12-27 that it is no longer optional.

The ticket proposes, through `propose-adr`, two ADRs of this repository, and builds only after the
human's acceptance:

- API-index-driver-is-nuc names the command `nuc hook merge-adr-index %O %A %B %S %X %Y`, which
  `nuc` has carried since 0.12.0. `hooks/pin` pins `merge-adr-index` only where
  `.githooks/merge-adr-index` exists, and `devcontainer/git-settings` asks for the shim's command
  there and for the command of `nuc` elsewhere. `nuc` 0.16.0 knows no v0.18.0, so the tree's
  `.githooks/` tells the two apart, not its release.
- SEC-branch-merges-through-either-driver supersedes SEC-branch-merges-through-own-driver, which
  refuses every configured driver but the shim's command. `nuc branch` takes the command of `nuc`
  too, and runs its own driver for either.

The same ticket adds the test the answer on #240 promised: on a tree without `.sh` files,
`shell/mode` reports nothing.

## Acceptance criteria

- [x] Given two branches that each add a row to the index, when git merges them with `nuc` as the
      driver, then the driver exits 0 and the merged index holds both rows in the order of the
      record, as the shim's merge does.
- [x] Given a merge of the index that the driver cannot decide, when it runs, then it exits non-zero
      and git reports the conflict.
- [x] Given a tree without `.sh` files, when `nuc check` runs, then `shell/mode` reports nothing.
- [ ] Given a tree without `.githooks/merge-adr-index`, when `nuc check` runs, then `hooks/pin`
      holds the four shims and no `merge-adr-index`, and `devcontainer/git-settings` asks for the
      command of `nuc` as the merge driver.
- [x] Given a tree that ships the shim, when `nuc check` runs, then both rules decide as today.
- [x] Given a configuration that names the command of `nuc`, when `nuc branch ready` merges, then
      it runs its own driver and no `nuc` on the PATH.

## Where it stands

Worked on 2026-12-27 up to `devcontainer/git-settings`. `nuc branch` takes either driver, and
SEC-branch-merges-through-either-driver is accepted with its first test. `hooks/pin` pins
`merge-adr-index` only where the file exists. The merge with `nuc` as the driver, the undecidable
merge, and `shell/mode` on a tree without `.sh` files have their tests.

Open: `devcontainer/git-settings`. Clause 3 of API-index-driver-is-nuc asks for the command of
`nuc` wherever `.githooks/merge-adr-index` is absent, and clause 4 says no copied case moves. The
trees of `tests/tables/check-devcontainer.txt` have no `.githooks/`, so clause 3 as worded moves 18
of their passing cases. The human decides which clause gives way; API-index-driver-is-nuc stays
proposed until then, so that its text can still change.

## Read first

- Touches: `src/pin.rs`, `src/rules/hooks_pin.rs`, `src/rules/devcontainer_git_settings.rs`,
  `src/rules/shell_mode.rs`, `src/branch/`, `tests/contract.rs`
- `.githooks/merge-adr-index` at template v0.17.0, and how CONTRIBUTING.md enables it
- `NUC-hooks-and-index-run-nuc` at the template's main, API-index-driver-is-nuc, and
  SEC-branch-merges-through-either-driver
- The seam: a contract test that runs `git merge` on a fixture repository

## Blocked by

- docs/plan/nuc-0-16-0/14-nuc-remaps-adr-citations.md

## Mode

with the human: it builds against the text of `NUC-hooks-and-index-run-nuc` at the template's main,
which the maintainer confirmed on 2026-12-27. The template accepts that ADR only with v0.18.0, so
the ticket cannot wait for its acceptance; the user decided so on 2026-12-27. The ADRs of this
repository are the human's to accept, as usual, and the ticket builds only once the human says
"<ID> ist angenommen". After it: worked on feat/nuc-0-16-0, the stop two red runs of the gate on one
cause. The release of 0.16.0 waits for this ticket; it does not move to 0.17.0.
