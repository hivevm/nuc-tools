# Ticket: Drop the pin of the gate's nuc from the risky lane

## What to build

`[lanes]` of `nuc.toml` names `release/` risky, as the maintainer chose on 2026-12-28. The prefix
holds the release tooling (`release/*.sh`) and the pin of the gate's `nuc`,
`release/gate/SHA256SUMS` and `release/gate/VERSION`. Since the lanes arrived with the take-up of
v0.18.0, two branches took the risky lane: #283 and #285. Each took it only for a move of
`release/gate/` to a released `nuc`, byte for byte the files of its release commit, and each skipped
the design note of NUC-changes-take-three-lanes §3 by the maintainer's exception, the second citing
the first. The note prevented nothing there. A move of the pin is decided by checks:

- `.github/scripts/check-gates.sh` rule 6 holds the `minimum` of `nuc.toml` to
  `release/gate/VERSION`;
- `release/install-nuc.sh` verifies the binary against the committed `SHA256SUMS` in CI;
- `hooks/pin`, `hooks/toml`, and `devcontainer/nuc` hold the shims, the minimum, and the lock.

Proposal for the maintainer: narrow the risky entry `release/` to the tooling, for example
`release/*.sh`, so that a move of `release/gate/` alone takes the normal lane with its full
review. Against it: NUC-changes-take-three-lanes §2 raises a change of security to risky, and the
pin chooses what CI runs; no check holds `SHA256SUMS` to the release's tag, only the review does,
as the review of #285 did. If the maintainer keeps the path risky, the exception is the rule, and a
note on the pin's move kept beside the release steps would serve each move instead.

The maintainer decides. Nothing in the template moves: the risky paths are this repository's own,
and a project may change its own list without an ADR (NUC-changes-take-three-lanes, *Latitude*).

## Acceptance criteria

- [ ] Given the maintainer's choice, when `[lanes]` and its comment in `nuc.toml` are changed, then
      `nuc branch ready` on a branch that moves only `release/gate/` calls for the normal lane, and
      one that changes `release/pin.sh` still calls for risky.
- [ ] Given the maintainer keeps the path risky, when this ticket closes, then it is dropped with
      that reason in its commit, and nothing changes.

## Read first

- Touches: `nuc.toml` (`[lanes]` and its comment)
- ADRs: NUC-changes-take-three-lanes §1, §2, and §3, and its *Latitude*,
  SEC-gates-run-a-released-nuc
- Hand-offs: ad65cd21 (#283) and b42ee197 (#285), *Doubts* and *Review*.

## Blocked by

- None (can start immediately)

## Mode

with the human: the maintainer chose the risky paths, and only the maintainer moves them.
