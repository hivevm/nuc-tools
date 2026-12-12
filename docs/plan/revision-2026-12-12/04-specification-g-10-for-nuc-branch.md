# Ticket: The specification names `nuc branch` as G-10 (draft for the human)

## What to build

`nuc branch drop` and `nuc branch ready` landed in #134 and #135. The spec
`docs/plan/nuc-branch/spec.md` names "G-10, once the maintainer lands it in the specification" as
the goal it serves. `docs/SPECIFICATION.md` has no G-10, so no `Verifies:` marker can cite the
goal the commands serve. The draft stood only in a session's scratch file. This ticket carries it,
for the human to land, change, or decline. The specification is the human's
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

Q-11 needs no change: these commands are not checks, hooks, or take-ups.

The accepted ADRs the change would move: API-branch-commands-change-the-repository and
SEC-git-cleared-branch-transport, whose basis would then cite G-10. The supersession of
API-command-line-with-sense is ticket 03 of this revision.

## Acceptance criteria

- [ ] Given the draft, when the human decides it, then `docs/SPECIFICATION.md` carries G-10 in the
  human's words, or this ticket records that the human declined it.
- [ ] Given G-10 landed, when `scripts/check-traceability.sh` runs, then a test of
  `tests/contract.rs` or the parity harness cites G-10 by a `Verifies:` marker.
- [ ] Given G-10 landed, when a reader reads `docs/plan/nuc-branch/spec.md`, then its *Goals
  served* names G-10 without the condition.

## Read first

- Touches: `docs/SPECIFICATION.md`, `docs/plan/nuc-branch/spec.md`, `tests/contract.rs`
- `docs/SPECIFICATION.md`: *Goals / Success Criteria*, *Non-Goals*
- API-branch-commands-change-the-repository, SEC-git-cleared-branch-transport

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's to change (NUC-documents-are-fixed §2).
