# SEC-gates-never-run-their-build: This repository's gates never run the `nuc` being built: the hooks and CI run `nuc gate` of a released `nuc`, which CI installs from checksums committed here, and it runs the template's checks in-process and the project's own as `nuc.toml` declares them

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the `[[check]]` tables of `nuc.toml`, the hooks under `.githooks/`, the jobs of `.github/workflows/checks.yml` and `.github/workflows/parity-and-platforms.yml`, the checksums and the version under `release/gate/`, `release/install-nuc.sh` as a gate runs it, `.devcontainer/devcontainer.json` and `.devcontainer/devcontainer-lock.json` where they install `nuc`, the `minimum` of `nuc.toml`, the checks `nuc gate` runs in-process, and every place they name the tool that runs a check
- **Supersedes:** [SEC-gates-run-a-released-nuc](SEC-gates-run-a-released-nuc.md)

## Context

This repository builds the tool that derived projects run as their gates, and it has gates of its
own. They stay off the `nuc` built from the change under review. A broken or tampered build would
pass itself, the silent pass Q-1 forbids. A compromised change would reach `main` through a gate
it wrote (*Threats*). Compiler bootstrapping solves the same problem: a compiler is built by its
previous release, not by itself.

No template release from v0.16.0 on ships `scripts/` or a runner. `nuc` carries the list of each
release it knows and runs every check, sensor, and self-test of it as its own port
([API-gate-runs-lists-per-release](API-gate-runs-lists-per-release.md)). The copies of the fixture
tables of the last runner hold each port to the record of the bash
([TEST-copied-tables-record-the-bash](TEST-copied-tables-record-the-bash.md)). A project's own
checks are the tables `[[check]]` of `nuc.toml`, which `nuc gate` spawns as argument vectors. The
job of CI runs `nuc gate --ci`
([SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md)). So CI has nothing
left to run but `nuc`.

CI is the gate a change cannot pass with a build of itself. It still holds that rule while it runs
`nuc`. The `nuc` of CI comes from the checksums under `release/gate/`, which a pull request moves.
It is a release that was reviewed before the change, not a build of the change.

The five git hooks are the shims of a `nuc-tools` release, pinned by their blobs
([NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md)). Each hands its decision to
`nuc hook`.
NUC-hooks-and-index-run-nuc §4 asks each job of CI that runs a hook to install `nuc` from a release,
verified against its checksums. The template's workflow does it by this repository's Action.
[SEC-action-shas-declared-in-toml](SEC-action-shas-declared-in-toml.md) pins every action by
commit SHA, kept current by Dependabot. Dependabot would move the pin of the Action to the source
commit of a release. That commit carries no checksums and installs nothing
([OPS-release-tag-on-pinned-commit](OPS-release-tag-on-pinned-commit.md)). The latitude of
NUC-hooks-and-index-run-nuc names the installer of a release, with its checksums committed, for a
project
that pins by SHA. This repository keeps that installer in its tree, `release/install-nuc.sh`. Every
release commit carries that script, and the tree's copy is the installer the latitude means.

A released `nuc` reaches a machine in three ways
([OPS-release-tag-on-pinned-commit](OPS-release-tag-on-pinned-commit.md)). The release commit
carries `SHA256SUMS` and `VERSION`, and `release/install-nuc.sh` installs the binary they name
after verifying its checksum. The Action `hivevm/nuc-tools@vN` runs that installer. The Feature
`ghcr.io/hivevm/features/nuc` comes from `hivevm/features`.

A hook resolves `nuc` through the `PATH`. In the Dev Container that is the Feature's release,
pinned by the lock. A contributor who ran `cargo install --path .` may have a build first on the
`PATH`, and the shims, which stay unchanged, cannot tell.

SEC-gates-run-a-released-nuc decided all this from 2026-12-25 on. Its clause 5 named
`scripts/check-build.sh` as the test of the build, and the check of the gates skipped that script by
its name. On 2027-01-01 the maintainer chose to delete the script (#331). `nuc.toml` declares the
lint, the build, and the tests as tables beside the table of the format
(OPS-toolchain-checks-held-as-tables). This ADR restates that ADR and changes its clause 5 and its
*Enforcement* alone (DEV-own-clauses-change-by-supersession). The tables name no path under
`target/`, `cargo run`, or `cargo install --path`, so the check of the gates reads them as it reads
every other table.

## Decision

We will run this repository's hooks and CI on a released `nuc`, installed in CI from checksums
under `release/gate/`, never on the `nuc` being built.

1. **Checks.** `nuc gate` runs the checks of the template release in-process, as
   API-gate-runs-lists-per-release decides. It runs the project's own checks as the tables
   `[[check]]` of `nuc.toml` declare them. The hooks and CI run the same list: `nuc gate` in the
   hooks, `nuc gate --ci` in the job `checks`.
2. **Where a gate runs `nuc`.** The hooks are the pinned shims of NUC-hooks-and-index-run-nuc, which
   run
   the `nuc` on the `PATH`. Beyond them, a gate runs `nuc` in three places alone:
   - the step of a job that runs `nuc gate`;
   - a declared check that runs `nuc sense <name>` for a sensor the template no longer ships as a
     script, such as `nuc sense action-refs`;
   - `nuc` itself, as `nuc gate` runs a check in-process.
3. **CI.** Each job that runs a hook or `nuc gate` installs `nuc` before it, by
   `release/install-nuc.sh release/gate/SHA256SUMS release/gate/VERSION <directory>`. It puts that
   directory on the `PATH`. `release/gate/` holds the two files of one release, copied from its
   release commit and moved by a pull request. Its version is no older than the `minimum` of
   `nuc.toml`. No job installs `nuc` by this repository's Action, for the reason in the Context.
4. **Dev Container.** The Dev Container installs `nuc` by the Feature `ghcr.io/hivevm/features/nuc`,
   pinned by the lock ([NUC-container-hides-host-daemon](NUC-container-hides-host-daemon.md)).
5. **Never a build.** No gate runs `cargo run`, a binary under `target/`, `cargo install --path`, or
   any other build of the working tree. That holds in CI and in a script a gate runs, the installer
   of clause 3 included. The tables `[[check]]` of the lint, the build, and the tests in
   `nuc.toml` are the test of the build. They run the build, and none is the gate's judge of it.
6. **Local gate.** A hook trusts the `nuc` on the contributor's `PATH`, as it trusts every
   `--no-verify`. CI is the gate a change cannot pass with a build of itself.

**Out of scope:**

- the gates of derived projects;
- how a contributor outside the Dev Container installs a release;
- which own checks `nuc.toml` declares, beyond what a gate runs them with.

## Latitude

None.

## Alternatives considered

- **Switch the hooks check by check, and keep CI on the bash runner** — what
  an earlier ADR decided. A check `nuc` held at parity left bash in the
  hooks first, and CI ran every check as bash through the runner. Template release v0.15.0 dropped
  the runner, so CI had no bash left to run.
- **Keep the bash runner of v0.14.5 for CI** — CI would stay off `nuc`. But the project would
  keep the 76 scripts the template dropped, and they would drift from the ports the hooks run. The
  hooks and CI would judge one change with two implementations.
- **Run `nuc gate --ci` of the `nuc` being built** — one fewer file to move per release. But the
  change judges itself: a broken build passes, and a malicious one waves itself through.
- **Wait for parity on every check, and switch the hooks and CI at once** — a check whose port
  waited for every other one kept a contributor on bash for no reason of its own. The template
  release without scripts made that switch for both.
- **No `nuc` in any gate, and stay on template v0.11.1** — what this repository decided first. The
  gates stay bash, and this repository never takes up the hooks it ships to every project. Its own
  gate would no longer be the one derived projects run.
- **The switch as a supersession of NUC-checks-run-by-nuc §6** — no project ADR supersedes a `NUC-`
  clause; it narrows one ([NUC-base-is-fixed §1](NUC-base-is-fixed.md)).
- **Install `nuc` in CI by the Action, pinned by the SHA of its release commit and exempted from
  Dependabot.** One step and no committed files. But it is an exception to
  SEC-action-shas-declared-in-toml that moves only by hand. A reviewer cannot tell that pin from a
  moved one.
- **Fetch the release commit `pinned/vX.Y.Z` in CI and run its installer with its checksums.** The
  installer and the checksums would come from the release rather than from the change. Each job
  would pay a fetch of a tag. The change under review can alter the local installer and the
  committed checksums. Both stand in the diff a reviewer reads, as every gate script does.
- **Allow `nuc` as a command in every script of a gate.** Simpler for the check. But any script of
  this repository could then hand a gate's decision to a `nuc` the job may not have installed from
  a release.
- **Have a check compare the version of the `nuc` on the local `PATH` with `release/gate/VERSION`.**
  A build carries the version of its `Cargo.toml`, so a build of the same version passes. The
  check would run only after the hook.
- **Rewrite the shims to refuse a `nuc` that is no release.** NUC-hooks-and-index-run-nuc §1 and §2
  keep the
  shims unchanged, and a shim cannot tell a release from a build either.

## Sources / Prior art

- [`docs/SPECIFICATION.md`](../SPECIFICATION.md): G-11, and *Constraints*, on the migration.
- [NUC-checks-run-by-nuc](NUC-checks-run-by-nuc.md): the checks, the hooks, the local gate, and the
  binary in place of the scripts.
- [NUC-hooks-and-index-run-nuc](NUC-hooks-and-index-run-nuc.md): the hooks as pinned shims, clause
  4, and its latitude
  for a project that pins actions by SHA.
- The release notes of template release v0.15.0, on the runner that is gone and on
  `nuc gate --ci` in the job `checks`.
- #331, on the bash this repository keeps, and `docs/plan/nuc-0-16-15/spec.md`.
- Compiler bootstrapping, in which a compiler is built by its previous release rather than by
  itself.

## Consequences

- Positive: this repository runs the hooks it ships, so a fault in a shim or in `nuc hook` meets
  this repository's gate too, once `release/gate/` names the release (Q-1).
- Positive: CI judges a change by a `nuc` that was released and reviewed before it, installed by
  the installer and checksums the change carries (Q-1, Q-3).
- Positive: the hooks and CI run one implementation of each check. A fault in a port shows in both,
  not first in CI.
- Negative: a fault in a released port reaches this repository's CI as well. The copied tables
  find it before the release (Q-2), and the next release fixes it.
- Negative: a release of `nuc` protects this repository only after a pull request moves
  `release/gate/` and the Feature's lock, two places for one release. The hooks and
  `.githooks/nuc.blobs` move as well when the shims change.
- Negative: the local gate runs whatever `nuc` comes first on the `PATH`. A contributor who
  installs a build of the working tree has hooks that judge with it until CI runs.
- Negative: the change under review carries the installer and the checksums CI installs from. A
  reviewer reads a change to `release/install-nuc.sh` or to `release/gate/` as a change to a gate.
- Negative: the project's own scripts and their dependency on bash 4.4 stay. The checks read every
  text file, the tests included, so a test assembles the references it writes, as
  `src/testing.rs` and `tests/support/` do.
- Follow-ups: the release flow moving `release/gate/` in the pull request that bumps the lock.

## Enforcement

- `.github/scripts/check-gates.sh` is a check that `nuc.toml` declares, and `nuc gate` runs it,
  locally and in the job `checks`. It reads the hooks under `.githooks/` and the two workflows. It
  reads the `run` of each table `[[check]]` of `nuc.toml`, every script under `scripts/` and
  `.github/scripts/`, and `release/install-nuc.sh`.
  - It does not read itself and its self-test. It skips no other script by its name.
  - It fails on `cargo run`, on `cargo install --path`, and on a path under `target/` (clause 5).
  - It fails on `nuc` run as a command outside the places of clause 2. It skips the hooks
    `.githooks/nuc.blobs` pins, through `.agents/lib/pin.sh`.
  - It fails on a job of either workflow that runs `nuc gate` without a step before it that
    installs `nuc` from `release/gate/` (clause 3).
  - It fails where `release/gate/VERSION` is older than the `minimum` of `nuc.toml` (clause 3).
  - Where `.devcontainer/devcontainer.json` names the Feature `ghcr.io/hivevm/features/nuc`, it
    fails unless `.devcontainer/devcontainer-lock.json` locks it at a plain version no older than
    that `minimum` (clause 4).
- Its self-test `.github/scripts/test-check-gates.sh` cites this ADR with
  `Verifies: SEC-gates-never-run-their-build`.

**Not mechanically decidable:** the review holds these judgements:

- whether the copied tables hold each check `nuc gate` runs in-process to the record of the bash
  (clause 1);
- whether `release/gate/` holds the files of the release its version names (clause 3);
- whether a job that runs a hook in another way than through `nuc gate` installs `nuc` first
  (clause 3);
- whether a job puts the installed directory on the `PATH` (clause 3);
- a command assembled from variables, which the check, reading line by line, does not see
  (clause 5).
