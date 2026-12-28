# Ticket: The specification after the floor at v0.16.0, and a test for Q-3

## What to build

A drafted change of `docs/SPECIFICATION.md`, which the human lands or drops
(NUC-documents-are-fixed §2). Since `nuc` 0.16.0 decides template releases from v0.16.0 on and no
such release ships bash or a runner (API-floor-at-v0-16-0), these passages describe a state no
supported tree has:

- **G-11**, first half: "it runs the list of the runner the tree carries, and passes or fails on it
  as that runner does on the same tree, a self-test it leaves to CI aside". A tree with
  `scripts/check-all.sh` is refused below the floor (`placement::below_floor`). Draft: "When a
  user, a shim, or a CI job runs `nuc gate`, it runs the list `nuc` carries for the release the
  tree is read as, the latest at or before its own, and for `unreleased` the newest; …" with the
  rest as it reads.
- **Strategy**, last sentence, and **Constraints → Migration**: "The hooks switch check by check,
  through `nuc gate`, as each reaches parity" and "the rest as bash, or not at all where the
  release ships no runner". Draft: the hooks run `nuc` for every check of a release from the floor
  on; the migration is done.
- **Constraints → Runtime dependency**: "`nuc gate` also spawns bash for the scripts it does not
  run in-process". `src/shell/gate.rs` starts only the programs of declared checks. Draft: "`nuc
  gate` also spawns the programs the checks a project declares name." This moves clause 6 of the
  accepted ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared), so it waits for the
  successor of docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md, or lands with it.
- **Assumptions**: "The template switches its hooks over to `nuc` check by check, as each reaches
  parity". Draft: drop the first half; keep "keeps its rules in `AGENTS.md`, the ADRs, and the
  skills".

Q-3 has no test: `nuc check` notes "1 criteria without a test: Q-3" on every release since
v0.14.0, and no `Verifies:` marker ever cited it (hand-off of #253, b8412544, *Could not confirm*).
CI's release, release-test, and deny jobs decide it. The human chooses one:

- a test that holds `release.yml` to an attestation and a checksum step per target and
  `checks.yml` to `cargo deny` and `cargo audit`, with `Verifies: Q-3`;
- or a sentence in Q-3 that names the workflows as its measure, and an exception the coverage rule
  reads.

## Acceptance criteria

- [ ] Given the drafted commit, when the human reads it, then each passage above is restated or
      kept, by the human's choice.
- [ ] Given the human's choice for Q-3, when `nuc check` runs, then it notes no criterion without a
      test, or the specification says why Q-3 has none.

## Read first

- Touches: `docs/SPECIFICATION.md`, `.github/workflows/release.yml`, `tests/`
- ADRs: API-floor-at-v0-16-0, ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared),
  NUC-documents-are-fixed §2.

## Blocked by

- None (can start immediately); the runtime dependency waits for
  docs/plan/nuc-0-16-1/01-the-adrs-of-0-16-1.md.

## Mode

with the human: the specification is the human's.
