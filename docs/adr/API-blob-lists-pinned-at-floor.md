# API-blob-lists-pinned-at-floor: `nuc blobs <list>` writes the blob list of the base or of the hooks from the working tree, and `hooks/pin` holds the hooks' list to the shims and `hook/` rules of the release it names

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc blobs` command, its source in the shell and in the core, its arguments, output, and exit codes, the fix text of `docs/base-blobs`, the writer of `.githooks/nuc.blobs` that `nuc upgrade` shares, the rule `hooks/pin` on a tree `nuc` decides, the table of the shims' blobs and `hook/` rules of each release of nuc-tools that `nuc` carries and its test, the rule's reasons, keys, and `nuc explain` text, the base of the copy `check-hooks` in `tests/tables.rs`, and the cases of `tests/tables.cases` it moves
- **Supersedes:** [API-blob-lists-written-and-pinned](API-blob-lists-written-and-pinned.md)

## Context

The base of a template release is fixed by blob: `docs/adr/NUC.blobs` names the blob of each `NUC-`
ADR and of `AGENTS.md` (NUC-base-is-fixed §2). `.githooks/nuc.blobs` names the release of nuc-tools
the hooks come from, the blob of each hook, and the `hook/` rules of that release
(NUC-hooks-and-index-run-nuc §2). `nuc.toml` turns those rules on. A newer release replaces the
hooks and the
list in one change. `docs/base-blobs` and `hooks/pin` read both lists. This ADR decides how the two
lists are written, and what `hooks/pin` holds the hooks' list to.

**Writing a list.** In the template, each change of a `NUC-` ADR or of `AGENTS.md` asks for a new
line in `docs/adr/NUC.blobs`. The fix that `docs/base-blobs` printed named a bash library the
template no longer ships, so the fix could not be followed (hivevm/nuc-tools#256). On 2026-12-27 a
correction of two `NUC-` ADRs in the template took `git hash-object` and `sed` per file, three
times over two rounds of review. A miss shows only as `docs/base-blobs` red. `nuc upgrade` writes
the hooks of a new release, and a session once wrote `.githooks/nuc.blobs` by hand after it (ticket
13 of nuc-0-16-0). Issue #256 names one writer of blob lists for both. The maintainer chose on
2026-12-28 a command `nuc blobs <list>`. API-command-line-explains-clauses §7 holds every command to
the exit codes 0, 1, and 2, and `nuc blobs` writes no finding.

**Holding the pin.** Before this decision, `hooks/pin` read the `release` line only for its form,
and each `rule` line only for being a `hook/` rule. So a pin of `release v0.11.0` with the blobs of
v0.15.0 passed, and so did a pin with one rule line deleted. The review of this repository's
take-up of `nuc` 0.15.0 found it (nuc-tools#240). A hand-edited pin then names a release whose hooks
it does not hold, and `hooks/toml` holds `minimum` against a release that says nothing of the hooks.
A change of what a check decides is this repository's to make
(DEV-checks-change-here-against-copies §2). The maintainer decided on 2026-12-26 that `hooks/pin`
holds the three parts of the pin
together.

**SHA-1 names.** The pin list takes a blob as a git object name of SHA-1 or of SHA-256. The table of
clause 10 holds the SHA-1 names of the shims alone, since the tags of nuc-tools live in a SHA-1
repository. So in a repository of SHA-256 objects, each hook pinned right would fail with `blob`.
The review of ticket 08 of nuc 0.16.0 found it. The maintainer decided on 2026-12-27 that the table
decides SHA-1 blobs alone, and that a hook listed by a SHA-256 name is not held to it.

**The floor.** API-blob-lists-written-and-pinned decided all this with a table from v0.11.0 on.
v0.11.0 is the release the hooks of template release v0.16.0 come from, then the earliest template
release `nuc` decided. API-floor-at-v0-19-0 raises that floor to v0.19.0. The `.githooks/nuc.blobs`
of template releases v0.19.0 and v0.20.0 both pin `release v0.16.2`, with four hooks. So the rows of
v0.11.0 to v0.16.1 serve only trees that `nuc` 0.19.0 refuses.

DEV-own-clauses-change-by-supersession §1 has an ADR that changes a clause of this repository
supersede the ADR that holds it, restated whole. This ADR restates API-blob-lists-written-and-pinned
whole. Each clause keeps its number. What the floor changes:

- clause 10: the table starts at v0.16.2, the release the hooks of template release v0.19.0 come
  from;
- clause 13: a release before v0.16.2 is one the table lacks.

## Decision

We will have `nuc blobs <list>` write a blob list from the working tree, and `hooks/pin` hold the
hooks' list to the release it names.

1. **The argument.** `<list>` is one path from the root: `docs/adr/NUC.blobs` or
   `.githooks/nuc.blobs`. `nuc blobs` takes no other argument and no option.
2. **The blobs.** Each blob is the one git would store for the file of the working tree, as
   `docs/base-blobs` and `hooks/pin` compute it. A file whose attributes name a filter is not
   decided, as for those rules (Q-7).
3. **`docs/adr/NUC.blobs`.** The list holds one line `<blob> <name>` for each file `NUC-*.md` of
   `docs/adr/`, in the byte order of the names, and then one for `AGENTS.md`. It holds nothing else.
   The file is written whole.
4. **`.githooks/nuc.blobs`.** Each line `<blob> <hook>` gets the blob of `.githooks/<hook>`. Every
   other line, the comments, the `release` line, and the `rule` lines among them, stays byte for
   byte. The list must exist, and each hook it names must be a file. `hooks/pin` also holds each
   blob to the shim of the release the `release` line names (clause 11). So the list written passes
   `hooks/pin` only where the hooks are that release's shims. Over an edited hook it still fails.
5. **The writer.** The core turns the list's bytes and the blobs into the new bytes, with no
   effect. The shell reads, hashes with git alone, and writes the one file. `nuc blobs` spawns git
   alone and executes no repository content (SEC-gate-jobs-split-declared-checks §1).
6. **Output and exit codes.** `nuc blobs` writes nothing on the standard output. On the standard
   error it names the list and whether it changed. It exits 0 when the list is written or was
   already right, and 2 when it cannot decide, writing nothing then. Each refusal ends in
   `[blobs/run:<reason>]`:
   - `usage`: no argument, more than one, or a path other than the two lists;
   - `missing`: `.githooks/nuc.blobs` is missing, or a hook it names is no file;
   - `unreadable`: a list that is no UTF-8, or a line of `.githooks/nuc.blobs` of no known form;
   - `hash`: git cannot hash a file, or its attributes name a filter.
7. **The fix of `docs/base-blobs`.** Its fix names `nuc blobs docs/adr/NUC.blobs` for the template.
   For a derived project it says to restore the file of its release.
8. **The writer in `nuc upgrade`.** `nuc upgrade` writes `.githooks/nuc.blobs` with the writer of
   clause 5, as API-upgrade-merges-rules-and-setup decides when.
9. **The rule.** The rule is `hooks/pin`. It holds the blobs and the rule lines of a pin to the
   release the pin names, on every tree `nuc` decides.
10. **The table.** `nuc` carries, for each release of nuc-tools from v0.16.2 on, two things:
    - the blob of each hook in that release's `shims/`, the five hooks or the four without
      `merge-adr-index`;
    - the `hook/` rules of that release.

    v0.16.2 is the release the hooks of template release v0.19.0 come from. v0.19.0 is the earliest
    template release `nuc` decides. A release adds its own row in the change that releases it. A
    row once released never changes.
11. **The blobs of a pin.** The rule fails a pin where a hook it lists has a blob other than that
    hook's in the release the `release` line names. The reason is `blob`, and the finding names the
    hook. A pin of the four hooks without `merge-adr-index`, as API-index-driver-is-nuc §2 allows,
    is held to the blobs of the four it lists. A hook the pin lists by a SHA-256 name is not held to
    the table, and the rule reports no `blob` for it. Its listed blob is still held to the hook, as
    clause 14 keeps.
12. **The rule lines.** The rule fails a pin whose `rule hook/…` lines are not the `hook/` rules of
    that release, each once. The reason is `rule`, and the finding names each rule missing or extra.
13. **An unknown release.** The rule fails a pin whose `release` line names a release the table
    lacks, with the reason `unknown`. A release before v0.16.2 is one such. A release newer than the
    running `nuc` is another: its `minimum`, which `hooks/toml` holds, refuses the run first.
14. **What stays.** The rule still holds the form of the list and each hook to its listed blob.
    Each finding it reported before clauses 11 to 13 stays. A pin without a `release` line still
    fails with `release`, and the checks of clauses 11 to 13 then do not run.
15. **The text.** The rule's `nuc explain` text says that the blobs and the rule lines must be those
    of the release the pin names.
16. **The copied tables.** The base of the copy `check-hooks` in `tests/tables.rs` wrote stand-in
    hooks and pinned them as a release whose `hook/` rules they do not match. Under clauses 11 and
    12, every case that kept that base would fail with `blob` and `rule`.
    - So the runner's base must pin a release the table carries. It writes each hook that release's
      `shims/` holds as that shim, and lists that release's `hook/` rules, so that its pin matches.
    - The cases then build their pins from that base, and no case moves for the base.
    - Each case the change moves after all is listed in `tests/tables.cases` as decided by this ADR,
      with its cause.

**Out of scope:**

- which repository may rewrite `docs/adr/NUC.blobs`. A derived project keeps the list of its
  release (NUC-base-is-fixed §2), and `nuc` cannot tell the template from a project by its tree;
- a check mode of `nuc blobs` that reports a stale list, which `docs/base-blobs` and `hooks/pin`
  already are;
- a blob list of any other file;
- what and when `nuc upgrade` writes into the hooks' list, which API-upgrade-merges-rules-and-setup
  decides;
- the `minimum` the pin's release asks of `nuc.toml`, which `hooks/toml` holds.

## Latitude

None.

## Alternatives considered

- **`nuc blobs --write`, with no path** — the form #256 names. But one command then writes one list
  alone, and the hooks' list would need a second option.
- **A subcommand of `nuc upgrade` or of `nuc check`** — no new command. But `nuc upgrade` refuses a
  dirty tree, and `nuc check` writes nothing.
- **A refusal in a derived project** — it would keep NUC-base-is-fixed §2 by the tool. But the
  template's README names its own release as a project's does, so `nuc` has no mark to tell them
  apart. The fix says which repository runs it, and a review sees the list change.
- **The fix names `git hash-object` per file** — no new command. But it is the step that failed
  three times on 2026-12-27.
- **The command in the contract of the command line** — one contract for every command. But that
  ADR's clauses would all be copied for one command that writes no finding. The maintainer left it
  to a normalization, and API-command-line-explains-clauses holds the exit codes it uses.
- **`.githooks/nuc.blobs` written from the row of `src/pin.rs` for the release** — the fix the
  backlog named. But a list in the tree may name a release `nuc` does not carry yet, and the blobs
  of the files at hand are what `hooks/pin` compares.
- **The table held to every listed blob, SHA-256 names included** — what
  an earlier ADR decided, now carried here. But the table holds SHA-1 names
  alone, so each hook pinned right in a SHA-256 repository failed with `blob`.
- **A table of both hashes** — each row carries the SHA-256 name of each shim too, so a SHA-256
  repository is decided as well. But no repository the template or its projects run on holds
  SHA-256 objects, and each row would carry a column that no tree reads.
- **Leave the SHA-256 names for a later release** — no change then. But the rule as first accepted
  failed every pin of a SHA-256 repository, a false finding that `nuc` 0.16.0 would release.
- **A row for each release that ships `shims/`, from v0.1.0 on** — every pin of a hook passes the
  table. But no template release `nuc` decides pins a release before v0.16.2, and most rows would
  serve no tree of the floor.
- **Keep the rows from v0.11.0 on** — what API-blob-lists-written-and-pinned decided. A pin a
  project moved back by hand to an earlier release would still pass. But the seven rows of v0.11.0
  to v0.16.1 serve trees of v0.16.0 to v0.18.0, which `nuc` refuses from the floor v0.19.0 on. The
  take-up to v0.19.0 writes the pin of v0.16.2.
- **Hold the blobs alone** — a smaller table. But a pin with a rule line deleted still passes, and
  `hooks/toml` then lets `nuc.toml` leave that rule off.
- **Read the shims of the release from the network** — no table in `nuc`. But Q-11 keeps the checks
  off the network, and a check that cannot fetch would decide nothing.
- **Accept any release whose shims carry the listed blobs** — a pin of an earlier release with
  unchanged shims passes. But the `release` line then says nothing, and `hooks/toml` holds
  `minimum` against a release the hooks do not come from.
- **Keep the stand-in base of `check-hooks`, and list every case that moves** — no change of the
  copy's base. But each such case would be decided by this ADR for a cause in the base, not in the
  rule, and a case that passes would pass on a pin no release ships.
- **Leave it to review** — no table. But a pin is a file nobody reads by hand, and the check exists
  to catch a hand edit.

## Sources / Prior art

- hivevm/nuc-tools#256, and the maintainer's answers of 2026-12-28.
- hivevm/nuc-tools#240, the comment on the review of this repository's take-up of `nuc` 0.15.0.
- `src/rules/docs_base_blobs.rs` and `src/shell/tree.rs` at b2f6b305: the fix text and how the rule
  hashes the base.
- `src/rules/hooks_pin.rs`, `src/pin.rs`, and the tags of nuc-tools with their `shims/`, as they
  stood on 2026-12-26.
- `NUC-hooks-and-index-run-nuc §2` and `.githooks/nuc.blobs` of template release v0.17.0, read at
  its tag.
- The backlog entry on the hooks written without their pin, from ticket 13 of nuc-0-16-0.
- The review of ticket 08 of nuc 0.16.0, on the pin list's SHA-256 names, 2026-12-27.
- git-hash-object(1) — <https://git-scm.com/docs/git-hash-object>.
- `.githooks/nuc.blobs` of template releases v0.19.0 and v0.20.0, read at their tags on 2027-01-01:
  each names `release v0.16.2` and four hooks.
- API-floor-at-v0-19-0, and the maintainer's decision of 2027-01-01 that everything before v0.19.0
  may go.

## Consequences

- Positive: a change of the base in the template is followed by one command, and the fix of
  `docs/base-blobs` can be run as printed.
- Positive: `nuc upgrade` and the template write the hooks' list one way.
- Positive: a pin's three parts hold together, so `hooks/toml` holds `minimum` against the release
  the hooks come from (Q-1).
- Negative: a derived project can run `nuc blobs` and so hide a change of its base. Only the review
  of the list's diff sees it.
- Negative: `nuc` has a command that writes the tree, which the structural test has to hold to Q-7
  and Q-8.
- Negative: a tree whose pin was edited by hand, or whose `release` line was never moved with its
  hooks, is red. The release notes of `nuc` 0.16.0 named the rule
  (DEV-checks-change-here-against-copies §4). The fix is the pin of the release the hooks come
  from.
- Negative: `nuc` carries one more table, which each release of nuc-tools extends.
- Negative: a tree of v0.19.0 or later whose pin names a release before v0.16.2 fails with
  `unknown`. The take-up of v0.19.0 writes the pin of v0.16.2, so only a pin moved back by hand or
  kept as a judgment meets it. The fix is the pin of the release the hooks come from.
- Negative: in a repository of SHA-256 objects, a hook pinned by the blob of another release
  passes. Its `release` line and its rule lines are still held.
- Follow-ups: the contract of the command line taking up `nuc blobs`.

## Enforcement

`tests/contract.rs` cites this ADR with a `Verifies:` marker and checks:

- that after a change of a `NUC-` ADR, `nuc blobs docs/adr/NUC.blobs` exits 0 and `docs/base-blobs`
  passes;
- that `nuc blobs .githooks/nuc.blobs` rewrites only the blob lines;
- that `hooks/pin` passes after it where the hooks are the shims of the list's release, and fails
  where a hook was edited;
- that each refusal of `nuc blobs` exits 2 with its key and leaves the list as it was;
- that the fix of `docs/base-blobs` names the command.

The core's writer has unit tests on bytes as values. `tests/functional_core.rs` lists the shell
function that writes in `tests/functional_core.writers`. `tests/isolation.rs` cites this ADR and
checks that a canary filter stays unrun (Q-7).

The unit tests of `hooks/pin` cite this ADR with a `Verifies:` marker:

- a pin of one release with a hook's blob of another release: the rule fails with `blob`;
- a pin with a rule line deleted, and one with a `hook/` rule of a later release added: the rule
  fails with `rule`;
- a pin that lists a hook by a SHA-256 name: the rule reports no `blob` for it;
- a pin that names a release the table lacks, v0.16.1 among them: the rule fails with `unknown`;
- a pin of the newest release with its own shims and rules: the rule passes.

`tests/tables.rs` cites this ADR and runs the cases of `check-hooks` on a base whose pin passes
the rule.

A test in `tests/check.rs` holds the row of the release being built to the files under `shims/`
and to the `hook/` rules of the code. It cites this ADR.
