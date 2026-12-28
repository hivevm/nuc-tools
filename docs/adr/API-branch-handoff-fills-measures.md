# API-branch-handoff-fills-measures: `nuc branch handoff <draft>` writes the hand-off commit with its trailers and its Measures line, and `nuc branch ready` refuses `tokens -` where the branch's transcripts can be read

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the subcommand `handoff` of `nuc branch`, its source in the shell and in the core, its arguments, output, exit codes, and the keys `branch/handoff:<reason>` of its refusals; the record of `nuc gate`'s last run and the function that writes it; the refusal of `tokens -` by `nuc branch ready` and its key; the option `--transcripts` of both subcommands; and their tests

## Context

Issue #266 counts what a hand-off costs a session. The session writes the commit by hand from the
form in `review/handoff.md`. It runs `git rev-parse` twice for the trailers `Reviewed-tree:` and
`Reviewed-base:`, runs `nuc measure --branch` for the tokens, and finds the gate's seconds in its
output. Then it runs `nuc branch ready`, and on a refusal it amends and runs it again. On this
repository, sessions wrote `tokens -` while `nuc measure` could read their tokens. Hand-offs
missing the trailers went unseen by the sensors that read them.

NUC-main-only-via-pr §8 decides the hand-off: an empty commit at the head, its two trailers, and one
`Measures:` line that may end in `tokens -`. API-ready-judges-base-and-main and the ADRs it builds
on decide what `nuc branch ready` refuses, the sections and the lane among them.
API-reads-outside-measure-alone lets `nuc` read outside the repository in `nuc measure` alone, and
leaves the reads other ADRs decide out of its scope.

The maintainer decided on 2026-12-28:

- that a subcommand `nuc branch handoff <draft>` writes the commit;
- that it checks no budget line, since the gate's `budget/size` covers it;
- that `ready` refuses `tokens -` only where `nuc measure` can read the branch's transcripts, so
  CI, which has none, accepts it.

## Decision

We will have `nuc branch handoff <draft>` write the hand-off commit from a draft, its trailers and
its Measures line filled by `nuc`. `nuc branch ready` refuses `tokens -` where the branch's
transcripts can be read.

1. **The gate's record.** Each run of `nuc gate` without `--only`, `--changed`, or `--ci` that
   passes writes the tree it ran on and its seconds, rounded as its report rounds them. It writes
   them to the file `nuc/gate-last` under the working tree's git directory, replacing what stood
   there. A run that fails, or one with those options, writes nothing. One function of the shell
   writes the file, and the list of writers names it.
2. **The draft.** The draft is a file the session names. It holds the message of the hand-off
   without trailers: the subject `docs(handoff): …`, the sections the form names, and one line
   `- Measures: review rounds <n> | repeats <n>`. `branch/handoff:draft` refuses a draft that cannot
   be read, and one without that Measures line or with more than one. It refuses one that carries a
   line `Reviewed-tree:`, `Reviewed-base:`, or `Lane:` of its own too.
3. **The Measures line.** `handoff` writes the line in the form NUC-main-only-via-pr §8 gives:
   - `checks <n> s` from the gate's record. Where no record stands, or its tree is not the head's,
     `handoff` refuses with `branch/handoff:checks` and names `nuc gate`.
   - the rounds and the repeats from the draft.
   - `tokens <n> + <n> cached` as `nuc measure --branch <branch>` counts them for the current
     branch. Where the transcripts hold no request of the branch, `tokens -`.
4. **The trailers.** `handoff` writes `Reviewed-tree:` with the head's tree and `Reviewed-base:`
   with the merge base of the head and the target `ready` judges. Where `ready` reads a lane from
   the tree, it writes `Lane:` with the lowest lane the change's paths call for.
5. **Before the commit.** `handoff` judges the message it would write as `ready` judges a hand-off.
   The sections, the lane, the form of the Measures line, and its rounds and repeats are among what
   it judges. It judges no budget line. Where `ready` would refuse, `handoff` exits 2 with `ready`'s
   key and its message, and writes nothing. Where none refuses, it writes one empty commit on the
   head with that message, prints its identifier, and exits 0.
6. **The refusal of `tokens -`.** `nuc branch ready` refuses a Measures line that ends in `tokens -`
   with `branch/ready:tokens` where the transcripts hold a request of the current branch. Where
   they hold none, or the directory does not exist, it accepts the line as before.
7. **The transcripts.** `handoff` and `ready` read them as `nuc measure` reads them, read-only. They
   read its default directory or the one `--transcripts <dir>` names. They read it through the same
   two functions of the shell and the same adapter. A transcript that `nuc measure` would refuse,
   they refuse with exit 2 and `nuc measure`'s message. They print no figure of a transcript but the
   tokens of the Measures line.
8. **What stays.** `ready` judges a hand-off written by hand as before, but for `tokens -` where
   clause 6 refuses it. `handoff` pushes nothing, amends nothing, and runs no hook.

**Out of scope:**

- the budget line of a hand-off, which the gate's `budget/size` decides;
- the text of the sections, which the session writes;
- a change of the form in `review/handoff.md`, which is the template's.

## Latitude

The exact wording of the refusals' messages, as long as each names what to do next.

## Alternatives considered

- **The tokens left to the session, `ready` unchanged** — what stands. But sessions wrote `tokens -`
  where the figure could be read, and the sensors lost it.
- **`ready` refusing `tokens -` everywhere** — but CI has no transcripts, and every hand-off would
  fail there.
- **The gate's seconds from the session, by an option** — one more number copied by hand, which is
  what #266 wants gone.
- **The record in the working tree, or under the common git directory** — the first dirties the
  tree, and the second is shared by worktrees that run their gates on other trees.
- **A budget check in `handoff`** — the maintainer left it out, since the gate covers it.
- **The transcripts read through a call of `nuc measure` as a process** — `nuc` starts no process
  but git and a declared check (ARCH-rules-ported-or-declared).

## Sources / Prior art

- hivevm/nuc-tools#266, with the measures of hivevm/nuc#192.
- The maintainer's decisions of 2026-12-28.
- `review/handoff.md` and `nuc branch ready` as they stand on 2026-12-28.

## Consequences

- Positive: a hand-off is one command, with trailers the sensors read and tokens where they exist.
- Positive: a refusal of `ready` is met before the commit, so no amend follows.
- Negative: a session must run the full gate on the head before the hand-off, which it does today.
- Negative: two more commands read outside the repository, through `nuc measure`'s functions.
- Follow-ups: the template's `review` skill naming the command.

## Enforcement

`tests/contract.rs` must cite this ADR with
`Verifies: API-branch-handoff-fills-measures`. Its tests read a transcript directory of their own,
as `tests/measure.rs` sets one up. They check:

- that a passing `nuc gate` writes its record, and a failing run or one with `--only` does not;
- that `handoff` on a draft and a recorded head writes one empty commit with both trailers and the
  Measures line `checks <n> s | review rounds <n> | repeats <n> | tokens <n> + <n> cached`, which
  `ready` accepts;
- that a draft without a section, without its Measures line, or with a trailer exits 2 and writes
  no commit;
- that a head without a record exits 2 with `branch/handoff:checks`;
- that `ready` refuses `tokens -` with `branch/ready:tokens` where the directory holds a request of
  the branch, and accepts it where it holds none.

`tests/functional_core.rs` names the writer of the record. Its list of the functions that read
outside the repository names no new function.
