# Ticket: this repository's hooks switch to `nuc gate`

## What to build

After a release of `nuc` that brings `nuc gate` and its shims, this repository's hooks move to
those shims, and `nuc.toml` raises its minimum and turns on every rule the mapping table needs.
`release/gate/` and the Dev Container's lock name the release. `nuc.toml` also declares the example
check ticket 07 chose with the maintainer, moved here because the released `nuc` 0.2.2 the hooks
run refuses a `[[check]]` table: a table with `label = "Rust formatting"` and
`run = ["cargo", "fmt", "--all", "--check"]`, under a `minimum` of 0.3.0 or later, with
`checks/declared` turned on. This ticket adds its step `run: cargo fmt --all --check` to the job
`build` of `checks.yml` together with the declaration. That step runs cargo outside
`scripts/check-build.sh`, which OPS-rust-stable-behind-scripts decides against. So the ticket
decides that conflict with the maintainer before the step lands: an ADR that narrows
OPS-rust-stable-behind-scripts, or another example. CI otherwise stays as it is, each script a step
of its own. The contributor-facing documents name `nuc gate` as what the hooks run, and the
overview names it.

## Acceptance criteria

- [ ] Given the switched tree, when the hooks pin check runs, then the hooks are the shims of the
  release and `nuc.toml` names its minimum.
- [ ] Given the switched tree, when its declared check is read against the record, then its step
  in `checks.yml` conflicts with no accepted ADR: an ADR narrows OPS-rust-stable-behind-scripts,
  or the example is another one.
- [ ] Given the switched tree, when `nuc gate` runs, then it holds the declared check
  `Rust formatting` to its step in `checks.yml` as `checks/declared` does and runs
  `cargo fmt --all --check` after the runner's list; given the step removed, it fails the check
  with the finding of `checks/declared` instead of running it.
- [ ] Given a push from the switched tree, when `pre-push` runs, then `nuc gate --changed` runs
  the ported checks in-process and their self-tests show as skipped with CI named.
- [ ] Given the gates check, when it runs, then it passes: no gate runs the `nuc` being built.
- [ ] Given CI on the pull request, when it runs, then every self-test runs as before.
- [ ] Given the switched hooks, when `tests/adr_citations.rs` runs, then it passes with the five
  entries for `.githooks/` gone from `tests/adr_citations.template`.

## Read first

- Touches: `.githooks/`, `nuc.toml`, `.github/workflows/checks.yml`, `release/gate/`,
  `.devcontainer/devcontainer-lock.json`, `CONTRIBUTING.md`, `docs/ARCHITECTURE.md`, `README.md`,
  `tests/adr_citations.template`
- SEC-gates-switch-per-check, NUC-hooks-run-nuc, API-gate-runs-check-all-list §9,
  OPS-feature-in-hivevm-features, OPS-nuc-version-by-change, OPS-rust-stable-behind-scripts
- The steps of a release in `CONTRIBUTING.md`

## Blocked by

- docs/plan/nuc-gate/07-declared-checks.md
- docs/plan/nuc-gate/09-shims-run-gate.md
- docs/plan/nuc-gate/04-superseding-adrs.md (SEC-gates-switch-per-check accepted)

## Mode

with the human: a release, the hooks, CI's installation of `nuc`, and the Dev Container's lock are
the maintainer's, and DEV-one-agent-one-ticket allows no unattended work. The stop: before the
release is cut, the session hands off.
