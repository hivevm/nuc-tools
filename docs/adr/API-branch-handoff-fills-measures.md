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

1. **The gate's record.** A run of `nuc gate` records itself where it passes and runs without
   `--only`, `--changed`, and `--ci`. It must find the working tree clean before and after, with
   no tracked change and no untracked file git does not ignore.
   - The record is the tree of `HEAD` and the run's seconds, as its report rounds them. It replaces
     the file `nuc/gate-last` under the working tree's own git directory, the one
     `git rev-parse --absolute-git-dir` names.
   - Any other run writes nothing, and so does a run inside a check of another gate, one that
     finds `NUC_GATE_LOCK_HOLDER` set.
   - One function of the shell writes the file, and the list of writers names it.
2. **The draft.** The draft is a file the session names. It holds the message of the hand-off
   without the trailers `nuc` writes: the subject `docs(handoff): …`, the sections, and one line
   `- Measures: review rounds <n> | repeats <n>`. It may end in one trailer `Lane:` that a review
   raised. `branch/handoff:draft` refuses a draft that cannot be read, and one without that
   Measures line or with more than one. It refuses one that carries a trailer `Reviewed-tree:` or
   `Reviewed-base:` too.
3. **The Measures line.** `handoff` writes the line in the form NUC-main-only-via-pr §8 gives:
   - `checks <n> s` from the gate's record. Where no record stands, or its tree is not the head's,
     `handoff` refuses with `branch/handoff:checks` and names `nuc gate`.
   - the rounds and the repeats from the draft.
   - `tokens <n> + <n> cached` as `nuc measure --branch <branch>` counts them for the current
     branch. Where the transcripts hold no request of the branch, `tokens -`.
4. **The trailers.** `handoff` writes `Reviewed-tree:` with the head's tree, and `Reviewed-base:`
   with `git merge-base HEAD origin/main`, the base `ready` judges at. A branch bound for a `feat/`
   branch is judged against `origin/main` too. Where `ready` reads the lanes, as
   API-ready-judges-base-and-main decides, `handoff` writes `Lane:`. It writes the draft's lane
   where the draft names one, else the lane the paths call for as `ready` computes it.
5. **Before the commit.** `handoff` judges the message it would write as `ready` judges the
   message of a hand-off, and nothing else of the branch:
   - one Measures line in the form, with fewer repeats than rounds or none;
   - the sections, where `ready` reads them;
   - the lane, where `ready` reads it, a lane of the draft below the one the paths call for among
     what it refuses;
   - `tokens -`, as clause 6 decides.

   It judges no budget line, and neither the fixups, the merges, nor the paths of a rebase. Where
   `ready` would refuse, `handoff` exits 2 with `ready`'s key and its message, and writes nothing.
   Where none refuses, it writes one empty commit on the head with that message, prints its
   identifier, and exits 0.
6. **The refusal of `tokens -`.** `nuc branch ready` reads the transcripts only where the Measures
   line ends in `tokens -`. It refuses that line with `branch/ready:tokens` where they hold a
   request of the current branch. It accepts the line as before where they cannot be read: no
   directory, no default directory, or a transcript `nuc measure` would refuse.
7. **The transcripts.** `handoff` and `ready` read them as `nuc measure` reads them, read-only.
   - They read its default directory or the one `--transcripts <dir>` names. They read it through
     the same two functions of the shell and the same adapter.
   - The cores of `nuc branch` ask for the tokens through their `Repo`, as
     ARCH-branch-cores-act-through-shell decides.
   - Where `handoff` cannot read them, it exits 2 with `nuc measure`'s message.
   - Neither prints a figure of a transcript but the tokens of the Measures line.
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
  API-reads-outside-measure-alone leaves such reads to other ADRs, but its sentence of one place
  alone now misleads; the next normalization folds this ADR's reads in.
- Follow-ups: the template's `review` skill naming the command.

## Enforcement

`tests/contract.rs` must cite this ADR with
`Verifies: API-branch-handoff-fills-measures`. Its tests read a transcript directory of their own,
as `tests/measure.rs` sets one up. They check:

- that a passing `nuc gate` on a clean tree writes its record;
- that a failing run, one with `--only`, and one on a tree with a change write none;
- that `handoff` on a draft and a recorded head writes one empty commit with both trailers and the
  Measures line `checks <n> s | review rounds <n> | repeats <n> | tokens <n> + <n> cached`;
- that `ready` accepts that commit;
- that a draft without a section, without its Measures line, or with a trailer `Reviewed-tree:`
  exits 2 and writes no commit;
- that a head without a record exits 2 with `branch/handoff:checks`;
- that a draft's lane below the one the paths call for exits 2 with `ready`'s key. The fixture's
  base holds the template's ADRs of the sections and the lanes accepted.
- that `ready` accepts `tokens -` where a transcript cannot be parsed;
- that `ready` refuses `tokens -` with `branch/ready:tokens` where the directory holds a request of
  the branch, and accepts it where it holds none.

`tests/functional_core.rs` names the writer of the record. Its list of the functions that read
outside the repository names no new function. `nuc explain branch/ready` and
`nuc explain branch/handoff` name the new keys, as every key is named.
