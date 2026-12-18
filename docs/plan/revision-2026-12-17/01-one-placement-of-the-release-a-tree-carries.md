# Ticket: One placement of the release a tree carries

## What to build

Each command of `nuc` places a tree at a release from its README, and five places decide it
apart today:

- `sense::release` (`src/sense.rs`) and `branch::release` (`src/branch.rs`) each map a README that
  names `unreleased`, or none, to the last of `rules::RELEASES`;
- `hook::decided_as` (`src/hook.rs`) maps the same to the same, and a release before the floor to
  `rules::EARLIEST`;
- `carried_release` and `refuse_before_earliest` of `src/shell/mod.rs` decide it for `nuc check`;
- `placed` of `src/shell/gate.rs` reads the README a second time and builds `gate::Placed`, whose
  doc says where `nuc check` and `nuc sense` place a tree, and `gate::compared_at` restates their
  answers. `gate::unreleased` takes the newer of the blob list and `rules::RELEASES`, where every
  other place takes `rules::RELEASES` alone. Only a unit test holds the two to one release.

One module of the core decides it, once, from the line `docs_template_release::carried` reads:
the release a tree is placed at for a check, a sensor, a hook, and a subcommand of `nuc branch`,
or why it is placed nowhere. Every place above asks it. The gate takes the placement of `nuc
check` and of `nuc sense` from it instead of restating it. No answer changes: the suite as it
stands is the contract.

`placed` of `src/shell/gate.rs` places a README it cannot read at the newest release. The session
pins what follows from that with a test before it moves the code, and names it in the hand-off.
The README is then read by `nuc check` or `nuc sense` again, which refuse it.

Evidence, from the reviews and hand-offs of `nuc-v0-13`:

- ticket 03, review 2, S1: a tree without a placeable release ran sensors in-process on the blobs
  of v0.12.3, through `gate::compared_at`, which placed it otherwise than `nuc sense` does;
- ticket 03, review 1, the must: the gate's table test exempted every release ahead of the blob
  list, so it no longer required two rules;
- ticket 19, review 1, S4: `release_of` of the hook swallowed an error reading the README, and a
  nit found the release gate of `hook/push-fixups` decided in both the shell and the core;
- the doubts of tickets 10 and 21: a tree without a release acts as v0.13.1 in `nuc branch
  ready`, and an unplaceable tag below v0.13.2 is a gap.

## Acceptance criteria

- [ ] Given each README form of `gate::Placed` (a release, before the floor, `unreleased`, no
  line, a tag past the range of a version, no README, one that cannot be read), when `nuc check`,
  `nuc sense`, `nuc hook pre-push`, `nuc branch ready`, and `nuc gate` run on it, then each
  decides as it does at the base of this ticket, and a test of the new module pins each form.
- [ ] Given the source after the change, when a reader searches `src/` for
  `Carried::Unreleased`, then it stands only in the new module, in `docs_template_release`, in
  tests, and where a command names the line rather than placing the tree: `src/upgrade.rs`, which
  refuses it, and `src/shell/measure.rs`, which prints it.
- [ ] Given `gate::unreleased`, when the change lands, then it is gone or asks the new module, and
  the unit test that held the blob list and `rules::RELEASES` to one release still holds them.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/sense.rs`, `src/branch.rs`, `src/hook.rs`, `src/shell/mod.rs`,
  `src/shell/gate.rs`, `src/gate.rs`, `src/rules/docs_template_release.rs`, a new module under
  `src/`, `tests/releases.rs`, `docs/ARCHITECTURE.md` (*Rules*, *Gate*), `tests/overview.unnamed`
  where needed
- API-releases-decided-new-hooks-off (clauses 5, 9, 11), API-gate-reads-closed-runner-forms,
  API-sensors-ported-while-git-only, ARCH-rules-hooks-plans-with-findings
- `docs/CONVENTIONS.md`: *The shell reads, the rules decide*, *Prose names the constant, not its
  value*
- `tests/releases.rs` holds the unit tests of rules, sensors, `src/hook.rs`, and `src/sense.rs`
  to the releases their code reads (ticket 07 of the revision of 2026-12-15, `test(releases)`),
  among them `hook::FIXUPS_SINCE`, `hook::decided_as`, and the sensors' first releases; the
  session takes it up.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a form of the
README that two commands place apart today, where one answer would change. The session names the
form and both answers and asks the human which stays, before it writes the module.
