# Ticket: One reading of the jobs and steps of `checks.yml`

## What to build

Two pieces of code read the jobs and steps of `.github/workflows/checks.yml` by its lines, each
with its own idea of where a job, its keys, and a step stand:

- `step_runs` of `src/rules/checks_declared.rs`, for the rule `checks/declared`
  (SEC-gate-runs-declared-commands §8). It reads by columns: a job's keys at the column of its
  first line, a step at the column of the first item under `steps:`. It drops a BOM and a `\r`,
  and it holds a step unmatched where a `shell:`, a `working-directory:`, a `defaults:`, or a
  Windows `runs-on:` would run it otherwise.
- `read` of `tests/declared_steps.rs`, for OPS-rust-behind-scripts-or-declared. It takes a job as
  a key two columns in, reads `str::lines`, and looks for `working-directory:` and
  `RUSTUP_TOOLCHAIN:` on the step, its job, and the workflow.

The reviews found one more YAML shape in each round, in each reader:

- #142, ticket 07, rounds 1 to 4: a `run:` in a block scalar or a matrix, `defaults: run:`, a
  `runs-on:` that names Windows, and one in block form (792a155, 833df30, 37c2e61, b30bdb8).
- #149, ticket 10, reviews 1 and 2: the test accepted a step in any job, then missed a `defaults:`
  after `steps:` and a `needs:` list before `defaults:`.

The two readers now agree on the forms they were shown, but nothing holds them to each other. A
shape that the next review finds in one stays open in the other.

The rule's module keeps the one reading: the workflow's own keys, its jobs by name with their own
keys, and each job's steps with their keys and their one-line `run`. `unmatched` decides on that
reading as it does today. `tests/declared_steps.rs` asks that reading for the job `build`, its
steps, and the keys that move a step off the root or the pinned toolchain, and keeps no parser of
its own. Its parser test becomes cases of the shared reading, beside the unit tests of the rule.

The reading becomes public: today `step_runs` and its `Step` are private to
`src/rules/checks_declared.rs`, and an integration test can call only what `nuc::rules` exports.
The ticket adds one public item to the library, a function of `nuc::rules::checks_declared` that
takes the bytes of the workflow and returns its reading, with the types of that reading. Its one
caller outside the module is `tests/declared_steps.rs`. The session names the item, its type, and
what it leaves out in the hand-off, so that the review weighs the wider interface.

Behaviour does not change: the unit tests of `checks/declared`, the contract tests of
`nuc gate` on declared checks, and `tests/declared_steps.rs` pass unchanged in what they decide,
and the six mutations of `checks.yml` that review 2 of ticket 10 ran still fail the test.

## Acceptance criteria

- [ ] Given the tree, when `grep -nE 'fn read|lines\(\)' tests/declared_steps.rs` runs, then it
  finds no reader of YAML, and the test calls the public reading of
  `nuc::rules::checks_declared`.
- [ ] Given each case of the parser test of `tests/declared_steps.rs` and each unit test of
  `checks/declared`, when the suite runs, then each passes against the shared reading.
- [ ] Given each of the six mutations of `checks.yml` that review 2 of ticket 10 ran (a
  `defaults:` after the build job's steps, a `needs:` list before `defaults:`,
  `RUSTUP_TOOLCHAIN` on the step, on the job, and on the workflow, and a renamed job), when
  `cargo test --test declared_steps` runs, then it fails, as it does today.
- [ ] Given the change, when `nuc gate` runs, then it passes, and the parity harness's gate
  scenarios agree.

## Read first

- Touches: `src/rules/checks_declared.rs`, `tests/declared_steps.rs`
- SEC-gate-runs-declared-commands §8, OPS-rust-behind-scripts-or-declared,
  ARCH-rules-hooks-plans-with-findings
- `docs/CONVENTIONS.md`: *The shell reads, the rules decide*
- The mutations: the six of the third acceptance criterion, as review 2 of ticket 10 in #149
  listed them

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the two
readers decide a shape differently and the test's reading is the stricter, the session names the
shape and asks the human which reading the rule takes, rather than widening or narrowing
`checks/declared` on its own.
