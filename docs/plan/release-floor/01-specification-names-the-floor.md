# Ticket: The specification names v0.11.0 as the earliest release `nuc` decides (draft for the human)

## What to build

The maintainer decided on 2026-12-13 that `nuc` decides template releases from v0.11.0 on (the spec
of docs/plan/release-floor). The specification still assumes a parity corpus "on template release
v0.5.0 or later", and G-1, G-2, and G-9 hold `nuc` to the bash of every release a project carries.
The specification is the human's (NUC-documents-are-fixed §2). This ticket carries the drafts, for
the human to land, change, or decline.

Under *Assumptions*, in place of the bullet on the corpus:

> - The repositories of the parity corpus stay readable to the harness, each on template release
>   v0.11.0 or later.
> - Projects run the checks, sensors, and hooks of `nuc` from template release v0.12.0 on. A
>   project on an earlier release runs the template's own bash scripts; its one use of `nuc` is
>   `nuc upgrade`, which takes up v0.12.0 from v0.9.0 to v0.11.1. `nuc check`, `nuc sense`, and
>   `nuc branch` decide a tree of v0.11.0 or later and refuse an earlier one (Q-1).

G-1, with the floor:

> 1. **G-1** — When a derived project runs `nuc check`, it reports the same findings as the bash
>    checks of the template release the project carries report on the same tree, from v0.11.0 on,
>    or refuses a tree the bash would read otherwise than by its bytes, or of an earlier release
>    (Q-1).

G-2, with the hook's reading of an earlier release:

> 2. **G-2** — When git runs a hook, the shim in `.githooks/` hands over to `nuc hook <name>`,
>    which refuses or passes exactly as the bash hook of that release does, and as that of v0.11.0
>    on a tree of an earlier release.

G-9, with the floor: after "the release the project carries", add "from v0.11.0 on", and after
"where it cannot decide", add "or the release is earlier".

The *Problem* names the ten steps of taking up v0.5.0 as history; it needs no change. Q-2 and Q-6
need none: the corpus holds the releases each repository carries, and no project runs the checks or
hooks of `nuc` on a release before v0.12.0. G-4 needs none: `nuc upgrade` keeps its bound.

The accepted ADRs whose basis the change moves:

- TEST-parity-harness (the corpus assumption, Q-2), superseded by the proposed
  TEST-parity-corpus-from-v0-11;
- API-version-coupling-hook-defaults (G-1, G-2), superseded by the proposed
  API-releases-decided-from-v0-11;
- TEST-template-table-cases (G-1, Q-2), superseded by the proposed TEST-template-tables-alone;
- API-hook-contract-keyed-shims (G-2), whose answer of `pre-commit` before v0.9.0 the floor leaves
  without a tree, as the spec's *ADR impact* says;
- API-sensor-cores-ask-the-shell (G-9) and API-branch-commands-keep-remote-hooks, which report and
  act "as the rules do" and follow the floor through that reference, as the maintainer decided;
- TEST-hook-scenarios-on-bash-hooks (Q-2), whose trees the corpus trims to v0.11.0 and v0.11.1;
  basis unmoved, its decision holds on those trees;
- ARCH-rules-hooks-and-command-plans (G-1, G-2): basis unmoved, the rules and the hooks keep their
  shape and lose branches only;
- TEST-copies-keep-old-identifiers (G-1): basis unmoved, fewer copies of old messages remain;
- SEC-repository-commands-neutralized-in-submodules (G-9): basis unmoved, the floor reads nothing
  it neutralizes;
- API-upgrade-by-blob-toml-optional (the new Assumption, G-4): basis unmoved, the Assumption names
  `nuc upgrade` and its range as that ADR decides them.

## Acceptance criteria

- [ ] Given the drafts, when the human decides them, then `docs/SPECIFICATION.md` carries each in
  the human's words, or this ticket records that the human declined it.
- [ ] Given the change landed, when the human reviews the ADRs it names, then each is accepted,
  superseded, or kept with the reason, in the same review.
- [ ] Given the change landed, when `scripts/check-traceability.sh` runs, then G-1, G-2, and G-9
  are still cited by a test.

## Read first

- Touches: `docs/SPECIFICATION.md`
- `docs/SPECIFICATION.md`: G-1, G-2, G-9, Q-2, Q-6, *Assumptions*
- The spec of this plan: *ADR impact*
- `docs/adr/TEST-parity-corpus-from-v0-11.md`, `docs/adr/API-releases-decided-from-v0-11.md`,
  `docs/adr/TEST-template-tables-alone.md`: header, *Decision*

## Blocked by

- None (can start immediately)

## Mode

with the human: the specification is the human's to change (NUC-documents-are-fixed §2). The stop:
the session drafts and hands off; it never lands the change itself.
