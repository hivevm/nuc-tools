# API-index-driver-is-nuc: The merge driver of the ADR index is `nuc hook merge-adr-index`, `hooks/pin` pins its shim only where a tree carries it, and `devcontainer/git-settings` asks for the `nuc` command where `.githooks/` holds the four other hooks and no shim

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the command line of the merge driver of `docs/adr/README.md` that `nuc` carries, the rule `hooks/pin` and the list of pinned hooks in `src/pin.rs`, the rule `devcontainer/git-settings` and its settings, their reasons, keys, and `nuc explain` texts, and their tests

## Context

The template's `NUC-hooks-and-index-run-nuc` drops the fifth shim, `.githooks/merge-adr-index`.
The maintainer confirmed its text on 2026-12-27. Its clause 8 has the git configuration
`merge.adr-index.driver` name the command of `nuc` that merges the index, with no shim between. A
clone sets the configuration only where `nuc` is on the `PATH`. Without it, git merges the index
as text, with conflict markers. The configuration takes the command line of the first `nuc` that
carries the driver. hivevm/nuc-tools#240 holds the request. Template release v0.18.0 is the first
to ship it.

`nuc` has carried the driver since 0.12.0. The shim hands every merge of the index to
`nuc hook merge-adr-index`, with the arguments `%O %A %B %S %X %Y` git passes. The command exits 0
where it merged, 1 where the merge is a conflict, and 2 where it cannot decide. Two rules read the
shim:

- `hooks/pin` asks the blob list `.githooks/nuc.blobs` to pin five hooks, `merge-adr-index` among
  them. It fails a tree without the file (`NUC-hooks-and-index-run-nuc §2`).
- `devcontainer/git-settings` asks the Dev Container to set `merge.adr-index.driver` to the shim's
  command, `.githooks/merge-adr-index %O %A %B %S %X %Y`.

A tree of v0.18.0 would fail both. `nuc` knows the template releases v0.16.0 and v0.17.0, so it
cannot tell v0.18.0 by its release. A tree's `.githooks/` can tell. A tree that ships the shim
still pins it. A tree whose `.githooks/` holds the four other hooks and no shim names `nuc`. This
repository goes on shipping `shims/merge-adr-index` (API-pre-push-names-uncommitted-paths) for the
releases that carry it. The change of the two rules is decided here, as
DEV-checks-change-here-against-copies asks.

## Decision

We will name `nuc hook merge-adr-index` as the driver's command, and have the rules that read its
shim ask for the shim only where a tree carries it.

1. **The command.** The command line the configuration names is
   `nuc hook merge-adr-index %O %A %B %S %X %Y`, as `nuc` has carried it since 0.12.0. Its exit
   codes stay 0, 1, and 2 as above. No `minimum` moves for it.
2. **`hooks/pin`.** The four hooks `pre-commit`, `pre-merge-commit`, `pre-push`, and
   `reference-transaction` are pinned on every tree. `merge-adr-index` is pinned where
   `.githooks/merge-adr-index` exists. Where neither the file nor its line in the list exists, the
   rule reports nothing for it. A line that pins it without the file fails as `missing`.
3. **`devcontainer/git-settings`.** Where `.githooks/` holds the four other hooks of clause 2 and
   no `merge-adr-index`, the Dev Container's `postStartCommand` must set `merge.adr-index.driver`
   to `nuc hook merge-adr-index %O %A %B %S %X %Y`. Elsewhere it must set it to the shim's
   command. That is a tree with the shim, a tree whose `.githooks/` lacks one of the four, and a
   tree without `.githooks/`. Each miss is `absent @ merge.adr-index.driver`. The message names
   the command the tree calls for.
4. **The copies.** The copied cases of `check-hooks` pin releases that ship the shim. Those of
   `check-devcontainer` build trees without `.githooks/`. So none of them moves. New cases outside
   the copies hold a tree without the shim.

**Out of scope:**

- how the driver merges the rows and the prose of the index, which
  API-pre-push-names-uncommitted-paths decides;
- which driver `nuc branch` passes to its own merges, which SEC-branch-driver-and-identity
  decides;
- whether `hooks/pin` checks the blobs against the release they name, which
  API-blob-lists-written-and-pinned decides;
- where a clone outside the Dev Container sets the configuration, which the template's
  `CONTRIBUTING.md` says.

## Latitude

None.

## Alternatives considered

- **Ask for four shims from template release v0.18.0 on** — the gate by release the other rules
  use. `nuc` knows no v0.18.0, and a tree that took up v0.18.0 would fail until a newer `nuc`.
- **A new subcommand, such as `nuc merge-index`** — a name of its own for what is no hook. But the
  command exists, a second name is a second command line to pin, and #240 asked for no new one.
- **Stop shipping `shims/merge-adr-index`** — one file fewer here. But trees of v0.16.0 and
  v0.17.0 pin it and take it from a release of this repository.
- **The `nuc` command wherever the shim is missing** — the first wording of clause 3. A tree
  without `.githooks/`, as the copied cases of `check-devcontainer` build it, would then ask for the
  `nuc` command. 18 copied cases would move from the bash they record.
- **The `nuc` command accepted on every tree, the shim's too** — no rule reads `.githooks/`. But a
  tree that ships the shim and names `nuc` leaves a pinned file nothing runs.

## Sources / Prior art

- The template's `NUC-hooks-and-index-run-nuc`, clause 8, at its main on 2026-12-27.
- hivevm/nuc-tools#240: the template's request for v0.18.0.
- git, *gitattributes*, *Defining a custom merge driver*: the placeholders `%O %A %B %S %X %Y`.

## Consequences

- Positive: a tree of v0.18.0 passes both rules, and an older tree passes as before.
- Positive: the driver is one command of `nuc`, so a fix to it ships in `nuc` alone.
- Negative: a tree that deletes the shim by hand, before it takes up v0.18.0, passes `hooks/pin`
  too. Its git settings must then name `nuc`, so the rule still holds one driver per tree.
- Neutral: nothing in this repository's own tree changes, since its `.githooks/` ships the shim.

## Enforcement

The tests of the two rules cite this ADR:

- a tree with the four hooks pinned and no `.githooks/merge-adr-index` passes `hooks/pin`
  (`a_tree_without_the_shim_of_the_index_pins_the_four_hooks_and_passes` in
  `src/rules/hooks_pin.rs`);
- in the same test, a tree with `.githooks/merge-adr-index` unlisted fails as `unlisted`;
- a tree whose `.githooks/` holds the four other hooks and no shim passes
  `devcontainer/git-settings` where its Dev Container names the `nuc` command. It fails as
  `absent @ merge.adr-index.driver` where the Dev Container names the shim's command
  (`a_tree_with_the_four_hooks_and_no_shim_asks_for_the_nuc_command` in
  `src/rules/devcontainer_git_settings.rs`);
- in the same test, a tree without `.githooks/`, or with only some of the four, keeps the shim's
  command;
- `a_tree_without_the_shim_pins_four_hooks_and_names_nuc_as_the_driver` in `tests/check.rs` runs
  both rules on such a tree;
- a merge test runs git with the configuration naming `nuc hook merge-adr-index %O %A %B %S %X %Y`,
  exits 0, and the merged index holds the rows of both sides
  (`nuc_as_the_driver_keeps_both_rows_and_stops_on_a_rule_both_sides_changed` in
  `tests/hooks.rs`).
