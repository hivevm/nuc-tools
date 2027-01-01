# Ticket: One list of the setup parts, which nuc upgrade and nuc setup share

## What to build

Two cores name what exists in a tree only for the template setup:

- `upgrade::is_setup_part` (`src/upgrade.rs`) writes `TEMPLATE-SETUP.md` as `TEMPLATE_SETUP`,
  and the setup skill, its pointer, the adapter's script and its self-test, and the issue form of a
  finding as literals, to leave them out of a take-up into a tree without the setup file
  (`API-upgrade-merges-rules-and-setup`, now `API-upgrade-deletes-the-budget-list`,
  now `API-upgrade-drops-unchanged-template-tables`, now `API-upgrade-names-what-it-leaves`,
  now API-upgrade-leaves-clean-merges);
- `src/setup.rs`, `src/setup/close.rs`, and `src/setup/github.rs` name the same file, skill,
  pointer, and scripts as `SETUP_FILE`, `SKILL`, and `SCRIPT`, to refuse a tree that ships a
  script and to remove the rest on `--close`
  (API-setup-close-names-side-effects §2, §6, §7, now API-setup-close-removes-budget-list).
  `shell::budget` and `shell::checked_in` write `"TEMPLATE-SETUP.md"` a third and fourth time.

Round 1 of the review of tickets 08 and 09 of port-template-bash found the adapter's issue form
written a second time in `src/setup/github.rs`. It now takes `identity::FINDING_FORM`, the one
constant the rules read (hand-off 7167ca06, #299). The other paths stayed twice. A template release
that moves the setup skill or a script must then change both cores, and no test ties them.

Name each setup part once, in the core of `nuc setup`, and have `upgrade::is_setup_part`,
`shell::budget`, and `shell::checked_in` read those names. What each command does with them stays
as its ADR decides: no output, refusal, or plan changes.

## Acceptance criteria

- [ ] Given the source, when `tests/functional_core.rs` or a unit test runs, then each path of
      the setup parts is written once in the code of `upgrade`, `setup`, `shell::budget`, and
      `shell::checked_in`, and `upgrade::is_setup_part` holds every
      path `nuc setup --close` removes or refuses, the issue form included.
- [ ] Given the existing tests of `nuc upgrade`, `nuc budget`, `nuc check`, and `nuc setup`, when
      they run, then they pass unchanged.

## Read first

- Touches: `src/upgrade.rs`, `src/setup.rs`, `src/setup/close.rs`, `src/setup/github.rs`,
  `src/identity.rs`, `src/shell/budget.rs`, `src/shell/mod.rs`
- ADRs: `API-upgrade-merges-rules-and-setup` (now `API-upgrade-deletes-the-budget-list`,
  now `API-upgrade-drops-unchanged-template-tables`, now `API-upgrade-names-what-it-leaves`,
  now API-upgrade-leaves-clean-merges),
  API-setup-close-names-side-effects (now API-setup-close-removes-budget-list),
  ARCH-rules-hooks-plans-with-findings.
- Conventions: *Prose names the constant, not its value*.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work.
