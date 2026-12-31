# Ticket: A hand-off written in a clone names the host's base and finds its transcripts

## What to build

`nuc branch handoff` names the merge base of `HEAD` and `origin/main` as `Reviewed-base:`
(`src/branch/handoff.rs`). It reads the tokens from the transcripts of the harness's directory
for the working tree.

On 2026-12-31 two branches were worked in clones under `/tmp`, whose `origin` was the local
checkout, not the host:

- the first hand-off of `feat/nuc-0-16-12` (0ab0272e) named `Reviewed-base: c98ea65a`, the
  checkout's stale `main`, where the host's `main` stood at 63c06294. It was written again;
- the hand-offs of #315 and #318 read `tokens -`, since the sessions' transcripts stand under the
  checkout's directory. #312, worked in the checkout, carries its tokens.

Have `nuc branch handoff` say so where `origin` is a working tree on this machine that has an
`origin` of its own, as such a clone has. It names the URL it read and the base it would name, and
refuses, as it refuses a missing `origin/main`. A bare repository on disk, as the fixtures of
`tests/support/branch.rs` and `tests/support/bait.rs` use, stays accepted; the ADR decides the
test that tells the two apart. Its message names `--transcripts` where it finds no transcript for
the working tree.

An ADR of this repository decides the refusal first, since API-branch-handoff-fills-measures and
API-ready-judges-base-and-main decide what the command reads.

## Acceptance criteria

- [ ] Given a clone whose `origin` is a working tree with an `origin` of its own, when
      `nuc branch handoff <draft>` runs, then it refuses with exit 2, names the URL, and writes no
      commit.
- [ ] Given a clone whose `origin` is a bare repository or a host URL, when it runs, then it
      writes the hand-off as today, and the existing contract tests pass unchanged.
- [ ] Given no transcript for the working tree, when it runs, then its message names
      `--transcripts`.

## Read first

- Touches: `src/branch/handoff.rs`, `src/shell/branch.rs`, `tests/contract.rs`, `tests/isolation.rs`
- ADRs: API-branch-handoff-fills-measures, API-ready-judges-base-and-main,
  API-reads-outside-measure-alone, NUC-main-only-via-pr §8.
- Skill: `propose-adr` for the ADR.

## Blocked by

- None (can start immediately)

## Mode

with the human: the change needs an ADR, which only the human accepts.
