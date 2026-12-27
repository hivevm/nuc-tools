# API-tree-without-adapter-reports-nothing: From template release v0.16.0, on a tree without `.github/`, `checks/declared` and the `github/` rules have no CI file to read and report nothing, and `nuc` notes that it reads none

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rules `checks/declared`, `github/check-lists`, `github/opens-no-issue`, and `github/template-identity` on a tree without `.github/`, the same reading in `nuc gate`, the note `nuc check` and `nuc gate` give there, their `nuc explain` texts, and the cases of `tests/tables.cases` this ADR moves

## Context

`NUC-host-is-an-adapter §6` of the template lets a project on another host delete the GitHub
adapter, `.github/`, and write one CI file of its own that runs `nuc gate --ci`. It says the project
needs no ADR of its own for that. `NUC-checks-run-by-nuc §1` has `nuc.toml` turn on every rule of
the list `nuc` carries.

On such a tree `nuc` 0.13.0 to 0.15.0 fail the gate (nuc-tools#229, point 8):

- `checks/declared` fails every declared check with `[checks/declared:unmatched]`, since it looks
  for each one as a step of `.github/workflows/checks.yml`;
- `github/check-lists` fails with `[github/check-lists:absent]`.

API-gate-runs-runner-lists §13 had such a project leave the rules of the adapter off in
`nuc.toml`, which `NUC-checks-run-by-nuc §1` does not allow. API-gate-runs-the-carried-list §1
carries that sentence changed, naming this ADR. The template records the defect in its backlog,
`docs/backlog/another-host-fails-the-gate.md`, and asks `nuc` to fix it. A run on a copy of the
template's tree with `.github/` deleted confirmed it.

The other two `github/` rules already pass there. `github/opens-no-issue` reads the text files under
`.github/`, and `github/template-identity` has nothing to check in a file that does not exist. The
adapter's sensor, `nuc sense action-refs`, reports that it finds no workflow.

From template release v0.15.0 on, a change of what a check decides is this repository's to make
(DEV-checks-change-here-against-copies §2). The maintainer decided on 2026-12-26 that the rules
report nothing on such a tree.

## Decision

We will have `checks/declared` and the `github/` rules report nothing on a tree without `.github/`.

1. **The rules and the first release.** The rules are `checks/declared`, `github/check-lists`,
   `github/opens-no-issue`, and `github/template-identity`. The change decides from template
   release v0.16.0 on, on every tree `nuc` decides.
2. **The tree.** A tree without `.github/` is one whose work tree has no file and no directory
   `.github`. A tree with `.github/` and without `.github/workflows/checks.yml` is decided as
   today.
3. **What they report.** On such a tree, each rule of clause 1 reports no finding.
   - `checks/declared` holds no declared check to a step, and `nuc gate` runs each declared check,
     as SEC-gate-jobs-split-declared-checks §8 says of such a tree.
   - The rules of the adapter stay on there, and pass, as API-gate-runs-the-carried-list §1 and
     API-rules-read-the-carried-list §3 say of such a tree.
4. **The note.** Where `nuc check` or `nuc gate` runs one of these rules on such a tree, it writes
   one line on the standard error. It writes it once per run, however many of the rules it runs.
   The line says that the tree has no `.github/`. So no CI file is read, and the declared checks
   are held to no job of CI.
   - The note is no finding and carries no key.
   - It changes no exit code.
5. **The text.** The `nuc explain` text of each rule of clause 1 says that the rule reports nothing
   on a tree without `.github/`.
6. **The copied tables.** Two cases of `check-docs-record` delete `.github/`, for `docs/check-lists`
   and `docs/opens-no-issue`. Their rules are not those of clause 1, so neither moves. The case of
   `check-github` that deletes `checks.yml` alone keeps `[github/check-lists:absent]`. Each case
   the change moves after all is listed in `tests/tables.cases` as decided by this ADR, with its
   cause.

**Out of scope:**

- the CI file of another host, which no rule of `nuc` reads;
- a second adapter, which the template leaves out;
- the release notes, which name this ADR and the rules (DEV-checks-change-here-against-copies §4).

## Latitude

None.

## Alternatives considered

- **`nuc.toml` names the CI file of another host, and the rules read it** — `checks/declared` would
  still hold each declared check to a step. But `nuc` would read a CI syntax per host, or guess one,
  and a key of `nuc.toml` that names a host's file is an adapter in the core. The template keeps a
  second adapter out of scope.
- **The project turns the rules off**, as API-gate-runs-runner-lists §13 had it — no change of
  `nuc`. But `NUC-checks-run-by-nuc §1` asks every rule of the list on, so the project needs an ADR
  of its own, which `NUC-host-is-an-adapter §6` says it does not.
- **Report nothing, and say nothing** — the simplest form. But a project that deleted `.github/` by
  mistake would see a green gate with no hint that CI holds its checks nowhere.
- **A finding of its own that fails** — the gate would say it plainly. But such a project is red
  again, which is the defect.
- **Narrow API-gate-runs-runner-lists §13 and SEC-gate-jobs-split-declared-checks §8 from here** —
  the first draft of this ADR. But NUC-decisions-are-proposed-then-accepted §6 has a project change
  an ADR in force only by superseding it, and the sibling is better read whole. The maintainer chose
  on 2026-12-27 that each ADR that holds the rule names the exception itself.
- **Read a missing `checks.yml` the same way** — one case less. But a tree that keeps the adapter
  and lacks its CI file is a broken adapter, not another host, and `absent` says so.

## Sources / Prior art

- nuc-tools#229, point 8, and the run on a copy of the template's tree with `.github/` deleted.
- `NUC-host-is-an-adapter §6`, `NUC-checks-run-by-nuc §1`, and
  `docs/backlog/another-host-fails-the-gate.md` of template release v0.17.0, read at its tag.
- `src/rules/checks_declared.rs`, `src/rules/github_check_lists.rs`,
  `src/rules/github_opens_no_issue.rs`, and `src/rules/github_template_identity.rs` as they stand on
  2026-12-26.

## Consequences

- Positive: a project on another host gets a green gate with every rule of the list on, and needs no
  ADR of its own (G-11).
- Negative: on such a tree, no rule holds a declared check to the CI that runs it. The note says so,
  and the other host's CI runs `nuc gate --ci`, which runs every declared check.
- Negative: a tree of v0.16.0 without `.github/` that is red today turns green. No green tree turns
  red.

## Enforcement

The unit tests of the rules cite this ADR with `Verifies: API-tree-without-adapter-reports-nothing`:

- a tree without `.github/` that declares a check: `checks/declared` reports nothing;
- the same tree: `github/check-lists`, `github/opens-no-issue`, and `github/template-identity`
  report nothing;
- a tree with `.github/` and without `checks.yml`: `checks/declared` fails each declared check, and
  `github/check-lists` fails with `absent`, as before.

A contract test runs `nuc gate` on a tree without `.github/` with every rule of the list on. It
checks that the gate exits 0, that each declared check runs, and that the note stands on the
standard error once. It cites this ADR.
