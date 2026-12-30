# Ticket: The Release test skips a pull request that moves only the gate's pin

## What to build

The drop this revision proposes (NUC-design-is-revised §7). `.github/workflows/release-test.yml`
runs on every pull request that changes `release/**`. The pin of the gate's `nuc`,
`release/gate/SHA256SUMS` and `release/gate/VERSION`, lies under that path, and the workflow reads
neither file. It builds each target with `release/build.sh`, writes the sums with
`release/sums.sh`, and runs `release/install-nuc.sh` on what it built, with a `VERSION` of its own.
OPS-release-tag-on-pinned-commit says it runs "on every pull request that changes the release
tooling"; the pin is no tooling.

On the two pins of this spec it prevented nothing and cost a macOS runner:

- #298 (pin of 0.16.7): the macOS job waited 15 minutes for a runner and was cancelled, twice
  (run 52763997507, attempts 1 and 2). The pull request merged with the run red, since it is no
  required check.
- #302 (pin of 0.16.8): the run passed, and tested nothing the pin changed.

The pull request that moves the version still runs it, through `Cargo.toml`, so the maintainer sees
macOS before the tag (OPS-toolchain-checks-held-without-parity §7).

Proposal for the maintainer: leave `release/gate/**` out of the workflow's `paths`, for example by
`!release/gate/**` after `release/**`. What it loses: `release/install-nuc.sh` is what CI runs to
install the pinned `nuc`, and a pin with the wrong sums would fail only in `checks`. That job runs
on every pull request and is required, so it shows the same failure.

## Acceptance criteria

- [ ] Given the maintainer's choice, when a pull request changes only `release/gate/`, then the
      workflow *Release test* does not run, and one that changes `release/install-nuc.sh` or
      `Cargo.toml` still runs it.
- [ ] Given the maintainer keeps the trigger, when this ticket closes, then it is dropped with that
      reason in its commit, and nothing changes.

## Read first

- Touches: `.github/workflows/release-test.yml` (its `paths` and the comment above them)
- ADRs: OPS-release-tag-on-pinned-commit (*Enforcement*),
  OPS-toolchain-checks-held-without-parity §7, SEC-gates-run-a-released-nuc.

## Blocked by

- None (can start immediately)

## Mode

with the human: a drop is the maintainer's to decide (NUC-design-is-revised §7), and the workflows
are a part the maintainer reviews (DEV-one-agent-one-ticket).
