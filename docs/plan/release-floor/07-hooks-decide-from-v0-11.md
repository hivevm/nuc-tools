# Ticket: `nuc hook` decides every tree as v0.11.0 or later

## What to build

`nuc hook` decides a release before v0.5.0 as v0.5.0, and its core branches on two releases: from
v0.9.0, `pre-commit` asks for the documentation check on a commit off `main` that concludes no
merge, and words the draft notice by the release; from v0.11.0, a merge on a `feat/` branch is
decided. Under API-releases-decided-from-v0-11, clause 11, a hook decides a release before v0.11.0
as v0.11.0. This ticket makes it so and removes the branches no release reaches.

The branches to remove, counted on `main` at d6e86fc:

| Module | Lines | What goes |
|---|---|---|
| `src/hook.rs` | 7 | the constants of v0.9.0 and v0.11.0, the draft notice before v0.9.0, the guide before v0.7.0 in the hook's citations |
| `src/shell/hook.rs` | 1 | the mapping to the first entry of the release table, which becomes v0.11.0 |

The unit tests of the core that set v0.6.1, v0.8.1, v0.9.0, or v0.10.0 go or move to v0.11.0: 7 of
its 22 tests. In `tests/hooks.rs`, the test of a release before v0.5.0 becomes one before v0.11.0,
decided as v0.11.0.

This ticket cannot start on the hook contract in force alone. API-hook-contract-keyed-shims has
`pre-commit` answer 0 off `main` on a tree before v0.9.0, and its enforcement names that test. Its
proposed successor, which has the shims run `nuc gate`, restates the clause. The maintainer decided
on 2026-12-13 that the pull request of that successor, the ADRs of the plan of `nuc gate`, drops
the clause and its enforcement test after the pull request of this plan merges. This ticket waits
for that change. The change that accepts the successor moves the citations of the hook contract it
supersedes.

The human accepts API-releases-decided-from-v0-11 in this change, once the hooks fulfil its clause
11, so that no code contradicts an accepted ADR. The change moves the citations of
API-version-coupling-hook-defaults, by the steps of section 5 of the `propose-adr` skill. The hooks
map a release by the constant v0.5.0 the tracer gave their shell module; this ticket makes it
v0.11.0, the floor.

## Acceptance criteria

- [x] Given the proposed successor of the hook contract that has the shims run `nuc gate`, as its
  pull request revised it, when this ticket starts, then it names no answer of `pre-commit` by a
  release before v0.9.0, and no test of one.
- [x] Given a fixture whose README names v0.8.1, when `nuc hook pre-commit` runs on a commit off
  `main` that concludes no merge, then it answers 4, as on v0.11.0.
- [x] Given the same fixture, when `nuc hook pre-merge-commit` runs on a `feat/` branch, then it
  decides as on v0.11.0.
- [ ] Given the change, when the human accepts API-releases-decided-from-v0-11, then no
  `Verifies:` marker outside `docs/adr/` cites API-version-coupling-hook-defaults.
- [x] Given the change, when `scripts/check-parity.sh` runs the hook scenarios, then they pass on
  the template's trees of v0.11.0 and v0.11.1.

## Read first

- Touches: `src/hook.rs`, `src/shell/hook.rs`, `tests/hooks.rs`
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, clause 11
- `docs/adr/API-hook-contract-keyed-shims.md`, or its successor in force: *Decision*, the clause on
  what `nuc hook` decides, and *Enforcement*
- `docs/adr/TEST-hook-scenarios-on-bash-hooks.md`: *Decision*, clause 2
- The seam: the unit tests of the hook's core, `tests/hooks.rs`, the hook scenarios

## Blocked by

- docs/plan/release-floor/05-other-rules-keep-one-behaviour.md
- docs/plan/release-floor/06-sensors-keep-one-behaviour.md

## Mode

with the human. Besides the tickets above, which leave no rule or sensor with a behaviour of a
release before v0.11.0 when the ADR is accepted here, it waits for one blocker outside
`docs/plan/`. The section above cannot name it as a path, and the frontier sensor does not see it:
the change of the pull request of the ADRs of `nuc gate` that drops, from the proposed successor of
the hook contract that has the shims run `nuc gate`, the answer 0 of `pre-commit` before v0.9.0 and
its enforcement test. The session checks the successor's text before it starts. The ticket changes
what a hook answers, which every commit of every project runs, and the hook contract the human
decides; DEV-one-agent-one-ticket allows no unattended work. The stop: when the successor of the
hook contract still names the answer 0 before v0.9.0, the session writes that here and hands off
before any change to the code.

## Where it stands

The hooks decide every tree as v0.11.0 or later, and criteria 1, 2, 3, and 5 hold. The successor
of the hook contract at 3fd9dcf names no answer 0 before v0.9.0, so the stop did not trigger.
Criterion 4 waits for the human to accept API-releases-decided-from-v0-11. The ticket file stays
until then. The 11 cases of `tests/tables.cases` pending on this file are cases of
`docs/template-release` and `docs/base-blobs` on READMEs of releases before v0.11.0, which `nuc
check` refuses. The change that accepts the ADR flips them to `decided by
API-releases-decided-from-v0-11`, moves the citations of API-version-coupling-hook-defaults, and
deletes this file.
