# API-nuc-blobs-writes-lists: `nuc blobs <list>` writes the blob list of the base or of the hooks from the files of the working tree, `docs/base-blobs` names it as its fix, and `nuc upgrade` writes the hooks' list with the same writer

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc blobs` command, its source in the shell and in the core, its arguments, output, and exit codes, the fix text of `docs/base-blobs`, and the writer of `.githooks/nuc.blobs` that `nuc upgrade` shares

## Context

The base of a template release is fixed by blob: `docs/adr/NUC.blobs` names the blob of each `NUC-`
ADR and of `AGENTS.md` (NUC-base-is-fixed §2). `.githooks/nuc.blobs` names the release of `nuc`
the hooks come from, the blob of each hook, and the `hook/` rules of that release
(NUC-hooks-run-nuc §2). `docs/base-blobs` and `hooks/pin` read both lists.

In the template, each change of a `NUC-` ADR or of `AGENTS.md` asks for a new line in
`docs/adr/NUC.blobs`. The fix that `docs/base-blobs` prints names
`bash -c 'source scripts/lib/adr.sh && adr_blobs docs/adr'`. The template has shipped no
`scripts/` since v0.15.0, so the fix cannot be followed (hivevm/nuc-tools#256). On 2026-12-27 a
correction of two `NUC-` ADRs in the template took `git hash-object` and `sed` per file, three
times over two rounds of review. A miss shows only as `docs/base-blobs` red.

`nuc upgrade` writes the hooks of a new release, and lists `.githooks/nuc.blobs` as a judgment
where the project changed it. A session then wrote the list by hand in ticket 13 of nuc-0-16-0.
Issue #256 names one writer of blob lists for both.

The maintainer chose on 2026-12-28 a command `nuc blobs <list>`, in an ADR of its own.
API-command-line-and-claim-exits, the contract of the command line, takes the command up at the
next normalization. Its clause 7 already holds every command to the exit codes 0, 1, and 2, and
`nuc blobs` writes no finding.

## Decision

We will have `nuc blobs <list>` write a blob list from the files of the working tree, and have
`docs/base-blobs` name it as its fix.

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
   blob to the shim of the release the `release` line names, as the pin table of `nuc` carries it.
   So the list written passes `hooks/pin` only where the hooks are that release's shims. Over an
   edited hook it still fails.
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
7. **The fix of `docs/base-blobs`.** Its fix names `nuc blobs docs/adr/NUC.blobs` for the template,
   in place of the bash of `scripts/lib/adr.sh`. For a derived project it still says to restore the
   file of its release.
8. **The writer in `nuc upgrade`.** `nuc upgrade` writes `.githooks/nuc.blobs` with the writer of
   clause 5, as API-upgrade-writes-pin-drops-checks decides when.

**Out of scope:**

- which repository may rewrite `docs/adr/NUC.blobs`. A derived project keeps the list of its
  release (NUC-base-is-fixed §2), and `nuc` cannot tell the template from a project by its tree;
- a check mode that reports a stale list, which `docs/base-blobs` and `hooks/pin` already are;
- a blob list of any other file.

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
- **A successor of API-command-line-and-claim-exits with the command in it** — one contract for
  every command. But that ADR's clauses would all be copied for one command that writes no finding.
  The maintainer left it to the next normalization.
- **`.githooks/nuc.blobs` written from the row of `src/pin.rs` for the release** — the fix the
  backlog names. But a list in the tree may name a release `nuc` does not carry yet, and the blobs
  of the files at hand are what `hooks/pin` compares.

## Sources / Prior art

- hivevm/nuc-tools#256, and the maintainer's answers of 2026-12-28.
- `src/rules/docs_base_blobs.rs` and `src/shell/tree.rs` at b2f6b305: the fix text and how the rule
  hashes the base.
- `docs/backlog/upgrade-writes-hooks-without-their-pin.md`, from ticket 13 of nuc-0-16-0.
- git-hash-object(1) — <https://git-scm.com/docs/git-hash-object>.

## Consequences

- Positive: a change of the base in the template is followed by one command, and the fix of
  `docs/base-blobs` can be run as printed.
- Positive: `nuc upgrade` and the template write the hooks' list one way.
- Negative: a derived project can run the command and so hide a change of its base. Only the
  review of the list's diff sees it.
- Negative: `nuc` gains a command that writes the tree, which the structural test has to hold to
  Q-7 and Q-8.
- Follow-ups: the contract of the command line taking up `nuc blobs` at the next normalization.

## Enforcement

`tests/contract.rs` cites this ADR with `Verifies: API-nuc-blobs-writes-lists` and checks:

- that after a change of a `NUC-` ADR, `nuc blobs docs/adr/NUC.blobs` exits 0 and `docs/base-blobs`
  passes;
- that `nuc blobs .githooks/nuc.blobs` rewrites only the blob lines;
- that `hooks/pin` passes after it where the hooks are the shims of the list's release, and fails
  where a hook was edited;
- that each refusal exits 2 with its key and leaves the list as it was;
- that the fix of `docs/base-blobs` names the command.

The core's writer has unit tests on bytes as values. `tests/functional_core.rs` lists the shell
function that writes in `tests/functional_core.writers`. `tests/isolation.rs` cites this ADR and
checks that a canary filter stays unrun (Q-7).
