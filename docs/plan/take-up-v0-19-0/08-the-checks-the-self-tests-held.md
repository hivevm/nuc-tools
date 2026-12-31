# Ticket: The template-level cases the deleted self-tests held become tests of `nuc`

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

Each becomes a test of this repository on a fixture of v0.19.0, not a rule of `nuc check`. A rule
would change what the list of v0.19.0 runs, which the spec decides is v0.17.0's (decision 8), and a
tree of v0.16.0 to v0.18.0 keeps its findings byte for byte (Q-6). So the ticket adds no rule and
no ADR (spec, decision 11).

The fixture copies the template's files from the cut's `main`, read in the clone `/tmp/nuc-cut`, or
from the local tag v0.19.0 that ticket 05 makes. The copies keep their identifiers as the template
wrote them (TEST-copies-keep-foreign-identifiers), and the tests write them through the support of
the tests (TEST-copies-keep-foreign-identifiers §5). With tests only, the five fit one session.
Core case 5 has no test that walks the setup to a green `nuc gate` yet. It copies
`close_removes_what_the_core_s_script_removed_and_keeps_the_project_s_own` of the contract tests
of `nuc setup`, and runs the gate as the support of the gate tests does.

## Acceptance criteria

- [ ] Given a fixture of v0.19.0 that breaks one case, when its test runs, then the test fails and
      its message names the case; on the unbroken fixture it passes.
- [ ] Given the template's trees of v0.16.0 to v0.18.0, when `nuc check` runs, then its findings
      are byte for byte those of 0.16.10.
- [ ] Given the hand-off, when the maintainer reads it, then each of the five cases names the test
      that holds it.

## Read first

- Touches: `tests/contract/setup.rs`, `tests/support/` (the copies of v0.19.0, in a directory of
  their own there, and the code that writes them), `tests/support/gate.rs`
- The deleted self-tests, at `refs/template/v0.18.0`:
  `.agents/skills/setup-project/test-setup.sh` and `.github/scripts/test-setup.sh`.
- NUC-host-is-an-adapter §6, NUC-template-learns-from-projects §2, and
  API-setup-close-names-side-effects (now API-setup-close-removes-budget-list).
- TEST-copies-keep-foreign-identifiers.
- The golden path: `close_removes_what_the_core_s_script_removed_and_keeps_the_project_s_own`;
  the seam: the contract tests of `nuc setup`, `tests/contract/setup.rs`.

## Blocked by

- docs/plan/take-up-v0-19-0/05-nuc-knows-v0-19-0.md

## Mode

with the human: the maintainer judges whether each test holds its case as the self-test did, and
DEV-one-agent-one-ticket allows no unattended work. The stop: where a case cannot be shown on a
fixture of v0.19.0 after two attempts, the session writes the case and why into this file and hands
off.
