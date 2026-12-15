# No check compares the locked Feature `nuc` with the minimum of `nuc.toml`

Observed: on 2026-12-15, the switch of ticket 10 of `docs/plan/nuc-gate` raised the `minimum` of
`nuc.toml` to 0.3.0. In a commit of its branch, `.devcontainer/devcontainer-lock.json` still
locked the Feature `ghcr.io/hivevm/features/nuc` at 0.2.2. A Dev Container rebuilt from that commit
installs a `nuc` the shims refuse as older than the minimum, so every hook refuses. Every check
passed on that commit. Review 1 of the branch found it, and the branch was rebuilt so that the lock
moves in the same commit.

- The rule `devcontainer/nuc` of `scripts/check-devcontainer.sh` checks only that the definition
  names the Feature.
- `scripts/check-gates.sh` already fails where `release/gate/VERSION` is older than the `minimum`.
  That is the same comparison for CI's installation.

The fix: a check that fails where the `version` of the Feature `nuc` in
`.devcontainer/devcontainer-lock.json` is older than the `minimum` of `nuc.toml`. Two places can
hold it:

- `scripts/check-gates.sh`, this project's own, beside its comparison of `release/gate/VERSION`;
- the template's `scripts/check-devcontainer.sh`, through a finding about the template. Every
  project that locks the Feature meets the same gap.

Where: `scripts/check-gates.sh` or `scripts/check-devcontainer.sh`,
`.devcontainer/devcontainer-lock.json`, `nuc.toml`.
