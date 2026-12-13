# Ticket: The other rules keep one behaviour below v0.12.0, and the release constants before v0.11.0 go

## What to build

The rules outside the ADR record branch on v0.6.0, v0.6.1, v0.7.0, v0.8.0, v0.9.0, and v0.10.0:
the check lists, the Project Layout and its guide, the template's identity and release line, the
Dev Container, the traceability, and the mode of a script. From v0.11.0 on each checks as the bash
of v0.10.0 does, up to v0.12.0. This ticket removes their branches for earlier releases, then the
release constants nothing reads any more.

The branches to remove, counted on `main` at d6e86fc as lines outside the tests that read a release
before v0.11.0:

| Module | Lines | What goes |
|---|---|---|
| `src/devcontainer.rs` | 7 | the mount path before v0.7.0, the pipe before v0.8.0, the binding before v0.9.0 |
| `src/rules/docs_template_identity.rs` | 4 | the badge before v0.6.1, the findings before v0.10.0, the numbered citations |
| `src/rules/devcontainer_git_settings.rs` | 3 | the citations before v0.9.0 and v0.7.0 |
| `src/rules/docs_check_lists.rs` | 2 | the check lists before v0.6.0 and the guide before v0.7.0 |
| `src/rules/docs_opens_no_issue.rs` | 2 | the release before v0.10.0 |
| `src/rules/devcontainer_definition.rs`, `devcontainer_mount_path.rs` | 2 each | the binding before v0.9.0, the mount path before v0.7.0 |
| `src/rules/traceability_coverage.rs`, `traceability_sensor_tests.rs` | 2 each | the numbered record |
| `src/rules/shell_mode.rs` | 2 | the release before v0.10.0 |
| `src/rules/traceability_citations.rs`, `docs_template_release.rs` | 1 each | the numbered record, the findings before v0.10.0 |
| `src/rules/docs_project_layout.rs` | — | the README as the guide before v0.7.0 |
| `src/rules/mod.rs` | 11 | the constants of v0.7.0, v0.9.0, and v0.10.0 and the test of the guide, once unread |

The unit tests that set a release before v0.11.0 go with each branch: about 30 tests across the
modules above. `tests/parity/releases.tsv` and `tests/releases.rs` keep the rows and the checks of
these rules for v0.12.0 alone where a rule changed there. The ticket also judges the citation of
ADR-0005 by `docs/template-release` on a record with that numbered file, which reads the files,
not the release: it stays where the bash of v0.11.0 still writes it.

## Acceptance criteria

- [ ] Given the change, when `scripts/check-parity.sh` runs, then it passes with the same
  comparisons as before the change.
- [ ] Given the change, when `tests/tables.rs` runs, then every case agrees or is listed as before.
- [ ] Given the change, when `tests/releases.rs` runs, then each rule that reads the release reads
  it for a release from v0.11.0 on, and no rule names an earlier one.
- [ ] Given the change, when `grep` looks for a release constant before v0.11.0 under `src/rules/`
  and in the Dev Container module, then it finds none.

## Read first

- Touches: `src/rules/mod.rs`, `src/devcontainer.rs`, `src/rules/docs_check_lists.rs`,
  `src/rules/docs_project_layout.rs`, `src/rules/docs_template_identity.rs`,
  `src/rules/docs_template_release.rs`, `src/rules/docs_opens_no_issue.rs`,
  `src/rules/devcontainer_*.rs`, `src/rules/traceability_*.rs`, `src/rules/shell_mode.rs`,
  `tests/releases.rs`, `tests/parity/releases.tsv`
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, clauses 5 and 6
- `docs/adr/ARCH-rules-need-only-git.md`: *Decision*, for `shell/mode`
- `docs/ARCHITECTURE.md`: the paragraphs on the rules and the Dev Container
- The golden path: ticket 04 of this plan
- The seam: the unit tests of each rule, the fixture tables, the parity harness

## Blocked by

- docs/plan/release-floor/04-record-rules-forget-the-numbered-record.md

## Mode

with the human: it removes code and tests of the rules, a protected part, and
DEV-one-agent-one-ticket allows no unattended work. The stop: when removing a branch changes a
finding, an exit, or a comparison on a tree of v0.11.0 or later, the session restores the branch,
writes here which one, and hands off.
