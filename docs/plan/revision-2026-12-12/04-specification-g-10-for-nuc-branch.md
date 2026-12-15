# Ticket: The specification names `nuc branch` as G-10 (draft for the human)

## What to build

`nuc branch drop` and `nuc branch ready` landed in #134 and #135, `nuc branch claim` in #137. The
spec `docs/plan/nuc-branch/spec.md` named "G-10, once the maintainer lands it in the
specification" as the goal it served; the revision of 2026-12-13 closed it, and this ticket now
carries what it said of the goal. `docs/SPECIFICATION.md` has no G-10, so no `Verifies:` marker
can cite the goal the commands serve. The draft stood only in a session's scratch file. This ticket
carries it, for the human to land, change, or decline. The specification is the human's
(NUC-documents-are-fixed §2).

The draft, under *Goals / Success Criteria*, after G-9:

> 10. **G-10** — When a maintainer runs `nuc branch ready`, `nuc branch drop`, or
>     `nuc branch claim <ticket> [<remote>]`, it leaves the refs, `HEAD`, the index, the working
>     tree, the remote's refs, and the standard output as the template's script of the release the
>     project carries leaves them on the same repository and remote, runs no hook, and stops with
>     exit 2 where it cannot decide.

The non-goal "No writes beyond the repository without a human's instruction" says `nuc` pushes
nothing. `nuc branch claim <ticket> <remote>` will push, the one push the bash makes. A draft of the
bullet, for the human to take or leave:

> `nuc` pushes nothing, writes nothing to GitHub, and applies no repository settings unless a
> human explicitly instructs it; the one push it makes is the claim of a ticket, which a harness
> ADR may grant as a standing instruction; sensors only read.

Added by the revision of 2026-12-13: since #137, `nuc branch claim` with a remote pushes, and
two criteria no longer say what the tests decide.

- Q-8 reads "across the test suite, no file outside the repository and its git directory is
  created or changed", and the specification says "The system shall never write outside the
  repository and its git directory (Q-8)". The claim's push writes the remote's refs and objects,
  and the contract tests of `tests/contract.rs` assert the branch on a local bare remote outside
  the fixture's repository. A draft, for the human to take or leave:

  > **Q-8** — Writes stay inside: across the test suite, no file outside the repository and its
  > git directory is created or changed, but for the refs and objects the push of
  > `nuc branch claim` hands the remote it names.

  Landed with the change of the specification for `nuc gate` (docs/plan/nuc-gate), which took this
  clause into Q-8 beside the lock of `nuc gate`; the Q-8 half of the criterion below is met.

- Q-7 reads "fixtures carrying content that would run if interpreted leave a canary file uncreated
  after every command". API-branch-commands-keep-remote-hooks decides that the hooks of a remote on
  the same machine run on the claim's push, as they run for the script's. No test shows them
  running, and none shows Q-7 broken; the draft of G-10 names "runs no hook" for the repository
  `nuc` runs in alone. The human decides whether Q-7 names the remote's repository as outside it.

Q-11 needs no change: these commands are not checks, hooks, or take-ups.

The accepted ADRs the change would move: API-branch-commands-keep-remote-hooks and
SEC-git-transport-on-users-route, whose basis would then cite G-10, and for Q-7 and Q-8
API-branch-commands-keep-remote-hooks again. The supersession of
API-command-line-declares-checks is ticket 03 of this revision.

## Acceptance criteria

- [ ] Given the draft, when the human decides it, then `docs/SPECIFICATION.md` carries G-10 in the
  human's words, or this ticket records that the human declined it.
- [ ] Given G-10 landed, when `scripts/check-traceability.sh` runs, then a test of
  `tests/contract.rs` or the parity harness cites G-10 by a `Verifies:` marker.
- [ ] Given the drafts of Q-7 and Q-8, when the human decides them, then
  `docs/SPECIFICATION.md` carries each in the human's words, or this ticket records that the human
  declined it.

## Read first

- Touches: `docs/SPECIFICATION.md`, `tests/contract.rs`
- `docs/SPECIFICATION.md`: *Goals / Success Criteria*, *Non-Goals*, Q-7, Q-8
- API-branch-commands-keep-remote-hooks, SEC-git-transport-on-users-route

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's to change (NUC-documents-are-fixed §2).
