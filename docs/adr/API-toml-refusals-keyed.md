# API-toml-refusals-keyed: Every refusal any command of `nuc` reports while it reads `nuc.toml` ends in a key `[config/toml:<reason>]`

- **Status:** 🟡 proposed
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the refusals of `src/config.rs` and of a `nuc.toml` that cannot be read at all, their message on the standard error of every command that reads the file, `nuc check`, `nuc hook`, `nuc gate`, `nuc sense`, `nuc branch`, and `nuc upgrade`, the keys `config/toml:<reason>` in the list of keys kept beside the contract's test, and the tests that assert them
- **Supersedes:** [API-config-refusals-keyed](API-config-refusals-keyed.md)

## Context

G-5 asks that every hook and check fail closed, naming how to install `nuc`, where `nuc` is older
than the project's `nuc.toml` requires. `nuc` does: it reads `minimum` first and refuses as too
old, and it refuses a `nuc.toml` that is unreadable or turns on a rule it does not know. `nuc
check`, `nuc sense`, and `nuc branch` refuse a tree without one as well. Each refusal writes one
line on the standard error.

Every command that reads `nuc.toml` writes the same refusal: `nuc check` and `nuc hook`, and
`nuc gate`, `nuc sense`, `nuc branch`, and `nuc upgrade`, which came later. The tests assert the
key in each of them. `nuc gate` mostly writes the refusal as the failure of a check that cannot
run for it, and it exits as [API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) decides.
[API-config-refusals-keyed](API-config-refusals-keyed.md), which this one supersedes, named `nuc
check` and `nuc hook` alone, and it had the run exit 2 for both. The code holds the key in every
command, and the exit is the command's.

[API-command-line-and-exits](API-command-line-and-exits.md) gives every finding a key and says
nothing of a key for a refusal. The shims end each refusal of their own in a key
([API-hook-checks-without-runner](API-hook-checks-without-runner.md)). Of the refusals a template
release can cause in a hook, those of `nuc.toml` are the only ones without one.

The template's hooks are the shims from v0.12.0 on, and its self-test of the hooks asserts each
refusal by its exit code and its key, never by its wording. A hook with a `nuc` older than the
minimum is one of the cases it asserts, and without a key it could assert only the wording, which a
release of `nuc` may change.

## Decision

We will end every refusal any command of `nuc` reports while it reads `nuc.toml` in a space and a
key `[config/toml:<reason>]`, with the reasons `missing`, `unreadable`, `old`, and `unknown`.

- **The reasons:**
  - `missing`: `nuc check`, `nuc sense`, or `nuc branch` finds no `nuc.toml` at the root of the
    repository;
  - `unreadable`: the file cannot be read as text, or it is not the subset of TOML that
    [API-command-line-and-exits](API-command-line-and-exits.md) decides;
  - `old`: its `minimum` is above the running version;
  - `unknown`: it turns on a rule this `nuc` does not know.
- **Every command:** the key ends the refusal in each command that reads `nuc.toml`, `nuc check`,
  `nuc hook`, `nuc gate`, `nuc sense`, `nuc branch`, and `nuc upgrade`.
- **The same line:** the refusal stays one line on the standard error, its message unchanged
  before the key. The run exits as
  [API-command-line-and-exits](API-command-line-and-exits.md) decides for the command, and `nuc
  gate` as [API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) decides.
- **The area:** `config/toml` is no rule. No `nuc.toml` can turn it off, `nuc explain` does not
  take it, and no JSON or SARIF output carries it, since a run that refuses writes none.
- **Stable:** the four keys stand in the list of keys beside the contract's test and stay there,
  as a key of a finding does. A reason is added with the cause it names.

**Out of scope:**

- other refusals with exit 2, such as an unreadable file of the tree other than `nuc.toml`, a
  repository git cannot read, or an unknown command;
- the wording of the messages before the key;
- the `nuc.toml` of the release `nuc upgrade` takes up, which it refuses in a key of its own
  ([API-upgrade-from-v0-14-2](API-upgrade-from-v0-14-2.md)).

## Alternatives considered

- **No key; the template asserts the wording.** The template's self-test would break on every
  rewording of a message of `nuc`, and its normalization's map would have to spare these lines.
- **One key per key of the file, such as `config/minimum:old` and `config/rules:unknown`.** It
  names the line at fault, but the reasons already say which, and the shims' keys show one ID per
  source with several reasons.
- **Every refusal of `nuc` keyed.** It would key the refusals of I/O and git as well, whose
  causes have no fixed list yet. The refusals of `nuc.toml` are those a template release causes
  and a test asserts.
- **A clause for the key in the contract of the command line, API-command-line-and-exits.** It
  would restate a large ADR for one clause that contradicts none of it.
- **The key in `nuc check` and `nuc hook` alone, as API-config-refusals-keyed decided.** The
  commands that came later write the same refusal. A key in some of them would make a sensor's or
  a branch script's caller assert the wording again.
- **Exit 2 for every command, the gate's included.** `nuc gate` reports a check that cannot run as
  a failure of that check and runs the others. Exit 2 would stop the run at the first such check.

## Sources / Prior art

- [API-hook-checks-without-runner](API-hook-checks-without-runner.md): the keys of the shims' own
  refusals, `[shim/<hook>:<reason>]`, the form this one follows.
- The template's plan of its hooks' switch, `docs/plan/hooks-run-nuc/` in `hivevm/nuc`, whose
  self-test asserts a hook with a `nuc` too old by its key.

## Consequences

- Positive: every refusal a template release can cause in a hook, of the shim and of `nuc.toml`,
  ends in a key, so a test of the hooks asserts none of them by its wording.
- Negative: the refusals of I/O and of git, in a hook and in a check, stay without a key.
- Positive: a reader of a refusal tells a too old `nuc` from an unreadable file without parsing
  the message.
- Negative: four more keys that stay once listed.
- Follow-ups: keys for the other refusals with exit 2, once a test needs them.

## Enforcement

- `tests/contract.rs` holds that each of the four refusals exits 2 and ends in its key on the
  standard error. A `nuc.toml` that is no UTF-8 text or no file refuses as unreadable. The keys
  stand in `tests/contract.rule-keys`. It cites this ADR.
- `tests/contract.rs` holds that a `[[check]]` table no `nuc` reads refuses as unreadable in
  `nuc check`, `nuc hook`, `nuc sense`, `nuc upgrade`, and `nuc gate`, and that `nuc gate` fails
  each check on a `nuc.toml` that turns on an unknown rule. Both cite this ADR. It holds too that
  `nuc sense` and `nuc branch` end each of the four refusals in its key, in a test that cites this
  ADR.
- `tests/hooks.rs` holds that a hook with a `nuc` older than the minimum refuses in
  `[config/toml:old]`. It cites this ADR.
