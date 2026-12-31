# Ticket: The template-level cases the deleted self-tests held become checks of `nuc`

## What to build

Template release v0.19.0 deletes the self-tests of `.agents/skills/setup-project/setup.sh` and
`.github/scripts/setup.sh` with the scripts (OPS-template-bash-moves-into-nuc §3). The tests of
`nuc setup` here carry only the cases a tree without the scripts can show. Five cases of those
self-tests are held by no check since. The maintainer decided on 2026-12-31 that `nuc` holds them:

- core case 3, its end: the opening paragraph of `TEMPLATE-SETUP.md` names `docs/plan/` and
  `docs/backlog/`;
- core case 4: each file with a placeholder token of the scaffold is read by a
  `<area>/template-identity` rule;
- core case 5: the setup walked by edits, `nuc setup --close`, and `nuc gate` green on the copy;
- adapter case 4: the fields of the issue template for findings equal those of the code block of
  the design revision's template-findings reference;
- adapter case 5: `TEMPLATE-SETUP.md` names each path of `.github/` (NUC-host-is-an-adapter §6).

Each becomes a rule of `nuc check` on the template's tree, or a test of this repository on a
fixture of v0.19.0, as the ADR of the rule decides. A rule that `nuc check` adds is an ADR, drafted
through `propose-adr` before the code; a test alone needs none.

## Acceptance criteria

- [ ] Given a fixture of the template at v0.19.0 that breaks one case, when the check runs, then it
      names the case and fails; the unbroken fixture passes.
- [ ] Given a derived tree, when `nuc check` runs, then no new rule reports on it.
- [ ] Given the hand-off, when the maintainer reads it, then each of the five cases names the rule
      or test that holds it.

## Read first

- Touches: `src/rules/`, `src/explain.rs`, `tests/contract/setup.rs`, `tests/check.rs`
- The deleted self-tests, at `refs/template/v0.18.0`:
  `.agents/skills/setup-project/test-setup.sh` and `.github/scripts/test-setup.sh`.
- NUC-host-is-an-adapter §6, NUC-template-learns-from-projects §2, and
  API-setup-close-names-side-effects.
- The golden path: the `<area>/template-identity` rules; the seam: the contract tests of
  `nuc check` and `nuc setup`.

## Blocked by

- docs/plan/take-up-v0-19-0/05-nuc-knows-v0-19-0.md

## Mode

with the human: a new rule of `nuc check` is an ADR the maintainer accepts.
