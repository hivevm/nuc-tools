# Ticket: A hook without a runner takes one path

## What to build

On a tree without a runner, `pre-commit` and `pre-merge-commit` decide twice, the second time on
`state.with_every_check()`, and turn only a pass into a check. `pre-push` instead sets
`check_script` to `runnerless.is_some()` before it decides. Both then call `without_runner`.
Two shapes of one rule let one hook drift from the others.

One function of the core answers, for any hook, what a pass becomes on a tree without a runner;
the shell calls it the same way for all three. No behaviour changes.

Evidence: the first version of ticket 06 of gate-without-runner let a hook pass unchecked where the
runner was a link to a directory outside the tree, found in that ticket's review; the fix narrowed
the second decision to a pass, in one of the two shapes, and
`a_runner_that_leads_outside_to_a_directory_still_has_the_check_answered` was written for it.

## Acceptance criteria

- [ ] Given `src/shell/hook.rs`, when a reader follows the three hooks on a tree without a runner,
  then each reaches the same function of `src/hook.rs`, and none sets `check_script` from it.
- [ ] Given the tests of `tests/hooks.rs` on trees without a runner, when the change lands, then
  each passes unchanged.

## Read first

- Touches: `src/hook.rs`, `src/shell/hook.rs`, `tests/hooks.rs`
- API-hook-checks-without-runner, ARCH-rules-hooks-plans-with-findings

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a change that would
alter an answer of a hook.
