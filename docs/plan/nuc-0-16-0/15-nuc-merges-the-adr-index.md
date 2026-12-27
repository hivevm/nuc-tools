# Ticket: nuc merges the ADR index as a git merge driver

## What to build

The port the template asks of `nuc` for v0.18.0 (#240, the maintainer's answers of 2026-12-27):
`nuc` is the git merge driver of `docs/adr/README.md`, in place of the shim
`.githooks/merge-adr-index`, which v0.18.0 deletes. The git configuration names `nuc` directly.
Without `nuc` on the PATH, git reports a conflict on the index and leaves our side in the file;
there is no shell fallback. As the template said on #240, the configuration is set only where `nuc`
is on the PATH. For a release that ships the driver, `hooks/pin` holds four shims in place of five,
and `devcontainer/git-settings` reads the driver's command as `nuc` names it. 0.16.0 waits for it:
the maintainer decided on 2026-12-27 that it is no longer optional.

The ticket first proposes, through `propose-adr`, the ADR of this repository that the draft of
`NUC-hooks-and-index-run-nuc` on hivevm/nuc#188 needs, and builds only after the human's acceptance
and against that draft. The same
ticket adds the test the answer on #240 promised: on a tree without `.sh` files, `shell/mode`
reports nothing.

## Acceptance criteria

- [ ] Given two branches that each add a row to the index, when git merges them with `nuc` as the
      driver, then the merged index holds both rows in the order of the record, as the shim's
      merge does.
- [ ] Given a merge of the index that the driver cannot decide, when it runs, then it exits non-zero
      and git reports the conflict.
- [ ] Given a tree without `.sh` files, when `nuc check` runs, then `shell/mode` reports nothing.
- [ ] Given a tree of a template release that ships the driver, when `nuc check` runs, then
      `hooks/pin` holds the four shims and no `merge-adr-index`, and `devcontainer/git-settings`
      reads the merge driver's command that names `nuc`.

## Read first

- Touches: `src/cli.rs`, a module of its own under `src/`, `tests/contract.rs`,
  `src/rules/shell_mode.rs`, `src/rules/hooks_pin.rs`, `src/rules/devcontainer_git_settings.rs`
- `.githooks/merge-adr-index` at template v0.17.0, and how CONTRIBUTING.md enables it
- The draft of `NUC-hooks-and-index-run-nuc` on hivevm/nuc#188, as the maintainer confirms it
- The seam: a contract test that runs `git merge` on a fixture repository

## Blocked by

- docs/plan/nuc-0-16-0/14-nuc-remaps-adr-citations.md

## Mode

with the human: it builds against the draft of `NUC-hooks-and-index-run-nuc` on hivevm/nuc#188,
linked on #240, and starts once the template's maintainer confirms that its text stands. The
template accepts that ADR only with the release that takes up a `nuc` with the driver, v0.18.0, so
the ticket cannot wait for its acceptance; the user decided so on 2026-12-27. The ADR of this
repository is the human's to accept, as usual, and the session stops after the proposal until the
human says "<ID> ist angenommen". After it: worked on feat/nuc-0-16-0, the stop two red runs of the
gate on one cause. The release of 0.16.0 waits for this ticket; it does not move to 0.17.0.
