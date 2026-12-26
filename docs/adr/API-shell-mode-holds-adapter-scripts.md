# API-shell-mode-holds-adapter-scripts: From template release v0.15.0, `shell/mode` holds the scripts `.github/scripts/*.sh` of the adapter too

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rule `shell/mode` on a tree held to the list `nuc` carries, the paths it holds, its `nuc explain` text and message, and the cases of `tests/tables.cases` it moves

## Context

`shell/mode` holds a tracked script `scripts/*.sh`, `scripts/host/<host>/*.sh`, or
`.agents/skills/<name>/*.sh` to the mode 100755 in git's index, as the bash of the template did.
From template release v0.15.0, the GitHub adapter keeps its scripts under `.github/scripts/`, and
`scripts/` holds a project's own scripts alone.

`NUC-checks-run-by-nuc §6` of template release v0.16.0 binds every script
`.agents/skills/<name>/*.sh` and `.github/scripts/*.sh`: "Git must track it with the mode 100755."
Its Enforcement names `shell/mode` for it. The rule does not read `.github/scripts/`, so a script
there at 100644 passes (nuc-tools#229, point 4). From v0.15.0, the template ships no bash, and a
change of what a check decides there is this repository's to make
(DEV-checks-change-here-after-bash §2).

## Decision

We will have `shell/mode` hold the scripts of the adapter as it holds the others.

1. **The rule and the first release.** The rule is `shell/mode`. The change decides from template
   release v0.15.0 on, on every tree `nuc` decides.
2. **The paths.** The rule holds each tracked file `.github/scripts/*.sh` beside the paths it
   holds today, `scripts/*.sh`, `scripts/host/<host>/*.sh`, and `.agents/skills/<name>/*.sh`. A
   file deeper below `.github/scripts/` is not held.
3. **The text.** The rule's `nuc explain` text and its message name the adapter's directory.
4. **Parity.** The tree of the last runner of v0.15.0 tracks each script under `.github/scripts/`
   with 100755, so no row moves. Each case of `tests/tables.cases` that the change moves is listed
   as decided by this ADR, with its cause.

**Out of scope:**

- the other duties of `NUC-checks-run-by-nuc §6`, which ShellCheck and the review hold;
- the library `.agents/lib/*.sh`, which is sourced and not run.

## Latitude

None.

## Alternatives considered

- **Hold only what `NUC-checks-run-by-nuc §6` binds**, the skills and the adapter, and drop
  `scripts/`. It matches the template's clause, but a project's own scripts under `scripts/` would
  lose a hold they have today, against Q-6.
- **Every `*.sh` file of the tree.** Wider, but a sourced library or a fixture script needs no mode,
  and a project would have to exempt them.

## Sources / Prior art

- nuc-tools#229, point 4.
- `NUC-checks-run-by-nuc §6` and its Enforcement, of template release v0.16.0, read at its tag.
- `src/rules/shell_mode.rs` as it stands on 2026-12-26.

## Consequences

- Positive: the clause that binds the adapter's scripts has its check (Q-1).
- Negative: a tree with a script under `.github/scripts/` at 100644 turns red under 0.15.0. The
  release notes of 0.15.0 name this ADR and the rule (DEV-checks-change-here-after-bash §4).

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-shell-mode-holds-adapter-scripts`:

- `.github/scripts/x.sh` at 100644: the rule fails it;
- the same file at 100755: the rule passes;
- `.github/scripts/lib/x.sh` at 100644: the rule does not hold it;
- the paths held before are decided as before.
