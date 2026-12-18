# This repository takes up template v0.13.2 once nuc 0.4.0 is released

Observed: on 2026-12-17, the design revision that closed the spec `nuc-v0-13`. The spec taught
`nuc` the template releases v0.13.0 to v0.13.2 and left the rest to a later spec, its Part B,
under *Out of scope*. With the spec's file gone, this entry keeps what it left:

- the release of `nuc` 0.4.0, a minor (OPS-nuc-version-by-change §2), after the `feat/` branch of
  the spec merges, as 0.3.1 was released; `Cargo.toml` still names 0.3.1;
- the take-up of v0.13.2 in this repository: its CI of one job, its `nuc.toml`, and the move of its
  gate to `nuc` 0.4.0, `release/gate/` and the Dev Container's Feature with it;
- the row of `hook/push-fixups` in this repository's guide, `CONTRIBUTING.md`, once its `nuc.toml`
  lists the rule;
- what waits on the take-up: the backlog entry `github-table-copy-waits-for-the-take-up`, and
  `MARKS` of `tests/support/gate.rs`;
- two findings `nuc check` reports once the README names v0.13.0 or later, on copies that keep
  another file's text, which the take-up must exempt from `docs/adr-refs`. Each cites the shim ADR
  that API-hook-contract-runs-gate superseded, without the successor, `[docs/adr-refs:inactive]`:
  - `tests/adr_citations.template:8`, the entry that lets the shim cite it;
  - `tests/shims/pre-commit.v0-2-2:3`, the shim of `nuc` v0.2.2, held to its blob by
    `tests/hooks.rs`.

The spec also named as out of scope, with no plan for them: `--ci` for `nuc gate` and running
`nuc gate` in CI; the sensors red commits and repository settings, the shell lint, and the
readiness and drop scripts beyond the message; `nuc upgrade` flagging removed clauses, and issue
#148; the template's listing of the new rules in its `nuc.toml`.

The fix: a spec of its own through the `plan-feature` skill, once the maintainer releases 0.4.0.

Where: `README.md`, `nuc.toml`, `.github/workflows/`, `release/gate/`, `.devcontainer/`,
`CONTRIBUTING.md`, `tests/support/gate.rs`, `tests/tables/`, `tests/adr_citations.template`,
`tests/shims/`.
