# Ticket: One reader of the gate steps of `checks.yml`

## What to build

Three readers of the jobs and steps of `.github/workflows/checks.yml` stand side by side, and two of
them decide what a gate step is, each its own way:

- `checks_declared::read` reads the steps by their columns, and `checks_declared::gate_steps`
  decides a gate step by `if:`, `continue-on-error:`, and `needs:` (`src/rules/checks_declared.rs`);
- `github/check-lists` walks the workflow again in `read_from_v0_15_0` and decides a gate step in
  `block_gate` (`src/rules/github_check_lists.rs`);
- `check_lists::walk` and `check_lists::run_line` (`src/check_lists.rs`) are called by no rule,
  only by their own tests; `pub` hides them from the compiler's dead-code lint.

The path of the workflow is written four times (`src/check_lists.rs`, `src/gate.rs`,
`src/rules/checks_declared.rs`, `src/shell/tree.rs`).

Evidence, a rework: ticket 04 of nuc-0-16-0 changed both readers for `--only` (fbba4fce:
`checks_declared.rs` +199/−50, `github_check_lists.rs` +143), and two fixes followed in the same
plan because the readers disagreed on a step's `run:` (1b7db541, "by one reader", and 15d087bc, "a
comment line in a block run is content"). Each new form of a gate step costs the change twice.

Build one reading of the gate steps of a workflow, which both rules and `gate::held` take as a
value, and delete the dead walk. The module doc of `src/check_lists.rs` still calls `walk` "the
one walk" and says `nuc gate` reads the runner's list through `run_line`, and the doc of the
`Job` enum in `src/shell/gate.rs` still names "a script as bash": both read as the code does after
the change. Every verdict stays: this is a refactor, and the copied tables and
the rule tests of both rules hold it.

## Acceptance criteria

- [ ] Given the suite as it stands, when the readers are folded into one, then every test of
      `checks/declared`, `github/check-lists`, `tests/declared_steps.rs`, and the copied tables
      passes unchanged.
- [ ] Given `src/`, when a reader asks whether a step is a gate step, then one function decides it,
      and `check_lists::walk` and `check_lists::run_line` are gone or have a caller outside tests.
- [ ] Given `src/`, when the path of the checks workflow is needed, then one constant names it.

## Read first

- Touches: `src/check_lists.rs`, `src/rules/checks_declared.rs`, `src/rules/github_check_lists.rs`,
  `src/gate.rs`, `src/shell/tree.rs`, `src/shell/gate.rs`, `docs/ARCHITECTURE.md`
- ADRs: SEC-gate-jobs-split-declared-checks, API-rules-read-the-carried-list,
  API-tree-without-adapter-reports-nothing (by `nuc sense binding-adrs --sections`).
- The seam: the rule tests of both rules, and `tests/declared_steps.rs`.

## Blocked by

- None (can start immediately)

## Mode

with the human: a wide mechanical refactor that the human may schedule; it changes no behaviour.
