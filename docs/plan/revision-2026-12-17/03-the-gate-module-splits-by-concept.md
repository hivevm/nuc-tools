# Ticket: The gate module splits by concept

## What to build

`src/gate.rs` has grown to 3308 lines, about 1470 of code and 1840 of unit tests inline. It holds
these concepts, each of which another module could own:

- the reading of the runner under its closed forms, `read_runner`, `read_list`, `with_hosts`, and
  their constants, about 500 lines, which `src/hook.rs` uses as well;
- the catalogue of the template's blobs, `BLOBS`, `template_files`, `template_blob`, the host
  blobs, `newest`, and `the_template_s`, which `nuc sense rule-load` reaches into from
  `src/shell/sense.rs`, together with `hashed` of `src/shell/gate.rs`;
- the plan, the table `PORTED`, and changed mode;
- the report and its summary.

A mechanical move, which changes no behaviour, splits it:

- the runner's reading into a module of its own, which `hook.rs` and `gate.rs` both call;
- the catalogue into a module of its own, which `nuc gate` and the rule-load sensor share,
  without `pub` reaches into the gate;
- the unit tests into `src/gate/tests.rs`, as the sensors keep theirs.

The parameter `carried: &'static str` of `plan_over`, `in_process`, the public `the_template_s`,
`files_of`, and `lines_of` exists for the tests alone: production passes `BLOBS`, and only the
tests of the fixups pass `FIXUPS_CARRIED`. The catalogue becomes a value the tests can build, and
the parameter goes.

The split follows the move order of
[`AGENTS.md` §4](../../../AGENTS.md#4-working-style): expand, migrate in batches, contract, each
commit green.

Evidence, from the reviews of `nuc-v0-13`:

- ticket 18, review 1, N3: `gate::files_of` and `gate::the_template_s` were made `pub` so that the
  rule-load sensor could read the catalogue;
- ticket 04, review 1, N3: a cycle between `rules` and `gate`;
- ticket 21, review 1, S6: two seams, the `MARKS` of the table copies and the carried list of the
  gate, built two ways for one purpose.

## Acceptance criteria

- [ ] Given the source after the change, when a reader lists the modules of `src/`, then the
  runner's reading and the catalogue each stand in a module of their own, and
  `docs/ARCHITECTURE.md` names both, as `tests/overview.rs` asks.
- [ ] Given `src/shell/sense.rs`, when it checks the blobs of the rule-load sensor, then it calls
  the catalogue's module and no function of `gate`.
- [ ] Given `plan_over`, `in_process`, `the_template_s`, `files_of`, and `lines_of`, when the
  change lands, then none takes the carried list as a parameter.
- [ ] Given the unit tests of `src/gate.rs` before the change, when the change lands, then each
  runs under its old name in its new place, and `cargo test` runs as many tests as before.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/gate.rs`, `src/gate/` (new), two new modules under `src/`, `src/hook.rs`,
  `src/shell/gate.rs`, `src/shell/sense.rs`, `src/lib.rs`, `docs/ARCHITECTURE.md` (*Gate*,
  *Sensors*), `tests/functional_core.rs` and its lists where a moved function is named
- API-gate-reads-closed-runner-forms, ARCH-rules-hooks-plans-with-findings,
  API-sensors-ported-while-git-only
- [`AGENTS.md` §4](../../../AGENTS.md#4-working-style), *Cut work into vertical slices*: the wide
  mechanical refactor

## Blocked by

- docs/plan/revision-2026-12-17/02-a-port-names-its-first-release-once.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a move that would
change what a test asserts, or a cycle between the new modules. The session names it and asks
before it changes a test.
