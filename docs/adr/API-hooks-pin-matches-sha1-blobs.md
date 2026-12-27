# API-hooks-pin-matches-sha1-blobs: From template release v0.16.0, `hooks/pin` fails a pin whose SHA-1 blobs are not the shims of the release it names, or whose `rule hook/…` lines are not the `hook/` rules of that release

- **Status:** 🟢 accepted
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the rule `hooks/pin` on a tree `nuc` decides, the table of the shims' blobs and `hook/` rules of each release of nuc-tools that `nuc` carries and its test, the rule's reasons, keys, and `nuc explain` text, the base of the copy `check-hooks` in `tests/tables.rs`, and the cases of `tests/tables.cases` it moves
- **Supersedes:** [API-hooks-pin-matches-its-release](API-hooks-pin-matches-its-release.md)

## Context

This ADR carries every clause of API-hooks-pin-matches-its-release word for word, and adds two
sentences to clause 3. The pin list takes a blob as a git object name of SHA-1 or of SHA-256. The
table of clause 2 holds the SHA-1 names of the shims alone, since the tags of nuc-tools live in a
SHA-1 repository. So in a repository of SHA-256 objects, each hook pinned right would fail with
`blob`. The review of ticket 08 of nuc 0.16.0 found it. The maintainer decided on 2026-12-27 that
the table decides SHA-1 blobs alone, and that a hook listed by a SHA-256 name is not held to it.

The rest of this section is the context of API-hooks-pin-matches-its-release, as it stood.

`NUC-hooks-run-nuc §2` of the template pins the five hooks under `.githooks/` by a blob list beside
them, `.githooks/nuc.blobs`. The list names the release of nuc-tools the hooks come from, the blob
of each hook as that release's `shims/` holds it, and each `hook/` rule of that release, which
`nuc.toml` turns on. A newer release replaces the hooks and the list in one change.

The rule `hooks/pin` holds the form of the list and each hook to its listed blob. It reads the
`release` line only for its form, and each `rule` line only for being a `hook/` rule. So a pin of
`release v0.11.0` with the blobs of v0.15.0 passes, and so does a pin with one rule line deleted.
The review of this repository's take-up of `nuc` 0.15.0 found it (nuc-tools#240). A hand-edited pin
then names a release whose hooks it does not hold, and `hooks/toml` holds `minimum` against a
release that says nothing of the hooks.

From template release v0.15.0 on, a change of what a check decides is this repository's to make
(DEV-checks-change-here-against-copies §2). The maintainer decided on 2026-12-26 that
`hooks/pin` holds the three parts of the pin together.

## Decision

We will have `hooks/pin` hold the blobs and the rule lines of a pin to the release it names.

1. **The rule and the first release.** The rule is `hooks/pin`. The change decides from template
   release v0.16.0 on, on every tree `nuc` decides.
2. **The table.** `nuc` carries, for each release of nuc-tools from v0.11.0 on, two things:
   - the blob of each hook in that release's `shims/`, the five hooks or the four without
     `merge-adr-index`;
   - the `hook/` rules of that release.

   v0.11.0 is the release the hooks of template release v0.16.0 come from, the earliest template
   release `nuc` decides. A release adds its own row in the change that releases it. A row once
   released never changes.
3. **The blobs.** The rule fails a pin where a hook it lists has a blob other than that hook's in
   the release the `release` line names. The reason is `blob`, and the finding names the hook. A
   pin of the four hooks without `merge-adr-index`, as API-index-driver-is-nuc §2 allows, is held
   to the blobs of the four it lists. A hook the pin lists by a SHA-256 name is not held to the
   table, and the rule reports no `blob` for it. Its listed blob is still held to the hook, as
   clause 6 keeps.
4. **The rule lines.** The rule fails a pin whose `rule hook/…` lines are not the `hook/` rules of
   that release, each once. The reason is `rule`, and the finding names each rule missing or extra.
5. **An unknown release.** The rule fails a pin whose `release` line names a release the table
   lacks, with the reason `unknown`. A release before v0.11.0 is one such. A release newer than the
   running `nuc` is another: its
   `minimum`, which `hooks/toml` holds, refuses the run first.
6. **What stays.** Each finding the rule reports today stays. A pin without a `release` line still
   fails with `release`, and the checks of clauses 3 to 5 then do not run.
7. **The text.** The rule's `nuc explain` text says that the blobs and the rule lines must be those
   of the release the pin names.
8. **The copied tables.** The base of the copy `check-hooks` in `tests/tables.rs` writes stand-in
   hooks and pins them as a release whose `hook/` rules they do not match. Under clauses 3 and 4,
   every case that keeps that base would fail with `blob` and `rule`.
   - So the runner's base must pin a release the table carries. It writes each hook that release's
     `shims/` holds as that shim, and lists that release's `hook/` rules, so that its pin matches.
   - The cases then build their pins from that base, and no case moves for the base.
   - Each case the change moves after all is listed in `tests/tables.cases` as decided by this ADR,
     with its cause.

**Out of scope:**

- what `nuc upgrade` writes into the pin, which API-upgrade-from-v0-16-0 decides;
- the `minimum` the pin's release asks of `nuc.toml`, which `hooks/toml` holds.

## Latitude

None.

## Alternatives considered

- **A table of both hashes** — each row carries the SHA-256 name of each shim too, so a SHA-256
  repository is decided as well. But no repository the template or its projects run on holds
  SHA-256 objects, and each row would carry a column that no tree reads.
- **Leave it for 0.17.0** — no change now. But the rule as accepted fails every pin of a SHA-256
  repository, a false finding that 0.16.0 would release.
- **A row for each release that ships `shims/`, from v0.1.0 on** — every pin of a hook passes the
  table. But no template release `nuc` decides pins a release before v0.11.0, and the eighteen
  rows would hold thirteen that no tree of the floor needs.

- **Hold the blobs alone** — a smaller table. But a pin with a rule line deleted still passes, and
  `hooks/toml` then lets `nuc.toml` leave that rule off.
- **Read the shims of the release from the network** — no table in `nuc`. But Q-11 keeps the checks
  off the network, and a check that cannot fetch would decide nothing.
- **Accept any release whose shims carry the listed blobs** — a pin of an earlier release with
  unchanged shims passes. But the `release` line then says nothing, and `hooks/toml` holds
  `minimum` against a release the hooks do not come from.
- **Keep the runner's stand-in base, and list every case of `check-hooks` that moves** — no change
  of the runner. But each such case would be decided by this ADR for a cause in the runner, not in
  the rule, and a case that passes would pass on a pin no release ships.
- **Leave it to review** — no table. But a pin is a file nobody reads by hand, and the check exists
  to catch a hand edit.

## Sources / Prior art

- nuc-tools#240, the comment on the review of this repository's take-up of `nuc` 0.15.0.
- `NUC-hooks-run-nuc §2` and `.githooks/nuc.blobs` of template release v0.17.0, read at its tag.
- `src/rules/hooks_pin.rs`, `src/pin.rs`, and the tags of nuc-tools with their `shims/`, as they
  stand on 2026-12-26.
- The review of ticket 08 of nuc 0.16.0, on the pin list's SHA-256 names, 2026-12-27.

## Consequences

- Positive: a pin's three parts hold together, so `hooks/toml` holds `minimum` against the release
  the hooks come from (Q-1).
- Negative: a tree whose pin was edited by hand, or whose `release` line was never moved with its
  hooks, turns red under 0.16.0. The release notes name this ADR and the rule
  (DEV-checks-change-here-against-copies §4). The fix is the pin of the release the hooks come
  from.
- Negative: `nuc` carries one more table, which each release of nuc-tools extends.
- Negative: in a repository of SHA-256 objects, a hook pinned by the blob of another release
  passes. Its `release` line and its rule lines are still held.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-hooks-pin-matches-sha1-blobs`:

- a pin of one release with a hook's blob of another release: the rule fails with `blob`;
- a pin with a rule line deleted, and one with a `hook/` rule of a later release added: the rule
  fails with `rule`;
- a pin that lists a hook by a SHA-256 name: the rule reports no `blob` for it;
- a pin that names a release the table lacks: the rule fails with `unknown`;
- a pin of the newest release with its own shims and rules: the rule passes.

`tests/tables.rs` cites this ADR and runs the cases of `check-hooks` on a base whose pin passes
the rule.

A test holds the row of the release being built to the files under `shims/` and to the `hook/`
rules of the code. It cites this ADR.
