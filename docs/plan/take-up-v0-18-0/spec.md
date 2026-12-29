# Spec: take up template release v0.18.0

## Problem

This repository carries template release v0.17.0, and `nuc` knows no release later than v0.17.0.
Template release v0.18.0 came out on 2026-12-28 with nuc 0.16.2 as its minimum. A derived project
that takes it up gets a tree that `nuc` reads as v0.17.0, and a tree that cites the successor of
NUC-hooks-run-nuc, which `nuc`'s own messages name only by a spelling in two parts. This repository
also still runs `nuc` 0.16.2 in its hooks, its gate, and its Dev Container, though 0.16.4 is
released.

## Solution

`nuc` knows v0.18.0 and cites its ADRs as the tree holds them. This repository carries v0.18.0: its
hooks, rules, lanes, and record as the release ships them, its own risky paths in the lanes, and its
own files merged with the template's where both changed. It runs `nuc` 0.16.4. A patch release,
0.16.5, brings the knowledge of v0.18.0 to the derived projects.

## Existing behaviour

- `nuc` places a tree of v0.18.0 at v0.17.0, the newest release it knows (API-floor-at-v0-16-0);
  `tests/releases.rs` holds the list of known releases to one.
- `nuc`'s messages cite NUC-hooks-run-nuc, and move the citation to the successor of
  NUC-hooks-run-nuc where the tree holds that file (API-own-citations-follow-the-successor); the
  unit tests of `explain` pin the table of successors.
- `nuc upgrade v0.18.0` on this tree, tried on 2026-12-28, wrote 27 files, deleted 2, and listed 27
  for a merge by hand. A script of the adapter sources the deleted `.agents/lib/pin.sh`, and the
  copies under `tests/` cite the template's deleted bash ADR, which they keep
  (TEST-copies-keep-foreign-identifiers).
- The *Last design revision* line counts to 50 changes.

## Goals served

- G-1, G-2, G-4: a tree of v0.18.0 is checked, hooked, and taken up as its release decides.
- G-6: the citations in `nuc`'s messages name the ADR the tree holds.
- Q-6: no green project turns red; the new rules ship as the template's list turns them on.

## User stories

1. As a maintainer of a derived project, I want `nuc` to know v0.18.0, so that a check reads my tree
   as the release it carries.
2. As a maintainer of a derived project, I want `nuc`'s messages to cite the successor of
   NUC-hooks-run-nuc where my tree holds it, so that the citation leads to the ADR in force.
3. As the maintainer of nuc-tools, I want this repository on v0.18.0, so that it tests `nuc` against
   the release the projects take up.
4. As the maintainer, I want the risky paths of this repository in `[lanes]`, so that a change to
   the release, the git transport, or the Action gets the full review.
5. As the maintainer, I want this repository to run `nuc` 0.16.4, so that its gate has the fix of
   the identity and of the citations.
6. As a maintainer of a derived project, I want a release of `nuc` that knows v0.18.0, so that a
   Dependabot update brings it.

## Implementation decisions

- `nuc` adds v0.18.0 to the releases it knows. No check changed at v0.18.0, so the lists per release
  carry v0.17.0's for it. The successor is spelt whole once the tree holds its file.
- The take-up follows the template's notes: `nuc upgrade v0.18.0`, the map line of the notes, from
  NUC-hooks-run-nuc to its successor, through `nuc remap` outside `docs/adr/`, the driver
  configuration, the merge by hand of what `nuc upgrade` lists, the lines the longer identifier
  pushes past the width, the findings of the new rules, and the README line. Project ADRs that cite
  NUC-hooks-run-nuc move by hand (NUC-decisions-are-proposed-then-accepted §6).
- `[lanes]` names the risky paths: the release tooling and its workflow, the git transport of the
  shell, and the Action with the reference shims. The human chose them on 2026-12-28.
- The *Last design revision* line counts to 150 changes, as the template's notes advise; the human
  chose it on 2026-12-29.
- This repository's `nuc` moves to 0.16.4: the minimum of `nuc.toml`, the pinned gate, and the lock
  of the Dev Container.
- After the work merges: patch 0.16.5 through the release chain (OPS-nuc-minor-names-its-floor: the
  floor stays v0.16.0).

## Testing decisions

- The list of known releases is held by the existing test of `tests/releases.rs`; the row of v0.18.0
  joins `tests/releases.tsv`.
- The successor table keeps its unit tests in `explain`; a tree with the successor's file shows the
  citation moved, as the contract test of the citations does today.
- The take-up is proved by `nuc gate` on the tree and by CI; it adds no test of its own.

## Out of scope

- A port of a further script of the template (the template's ADR that moves its bash into `nuc`):
  each is its own piece of work.
- A change of the specification: Q-12 and the transcript reads of `nuc branch handoff` stay for the
  human.
- Any change of a decision of a project ADR beyond moving its citation.

## ADR impact

- Binding: API-floor-at-v0-16-0 (the releases `nuc` knows), API-own-citations-follow-the-successor
  (the table of successors), API-upgrade-merges-rules-and-setup (the take-up), the `NUC-` ADRs the
  release brings, the ADR of the three lanes among them, and NUC-releases-are-semver-tags §6.
- No new ADR: each change follows an ADR in force. Should the take-up find a rule of v0.18.0 that a
  project ADR contradicts, that ADR goes to the human for a supersession.
