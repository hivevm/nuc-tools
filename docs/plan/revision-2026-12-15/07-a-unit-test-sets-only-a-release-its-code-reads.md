# Ticket: A unit test sets only a release its code reads

## What to build

A test of `tests/releases.rs` fails where a unit test of a rule, a sensor, or the hooks sets a
template release that its code does not read. The test names the module, the line, the release,
and the row, or that the module has none.

A release is allowed only in these cases:

- In the unit tests of a rule or a sensor, the release is one at which its row of
  `tests/parity/releases.tsv` says the check changed. A release that the row's reason covers does
  not count, since the rule or sensor checks it alike, such as v0.12.0 on every row under
  `devcontainer/` but `devcontainer/nuc`, and v0.12.1 on every row under `sense/`.
- The release is v0.11.0, and the row names a release at which the check changed and no reason
  covers it. A rule that
  reads the release checks a tree of v0.11.0 as the bash of v0.11.0 does
  (API-releases-decided-new-hooks-off §6), so a test may pin the behaviour before the first change.

No other release is allowed, the one before a change included. A row `sense/<name>` stands for
the sensor `<name>`.

The ticket includes the hooks. The ten rules that port a bash hook read no release since the
floor, and no row names them. `hook/push-fixups`, which ports no bash hook, reads one:
`hook::FIXUPS_SINCE`, v0.13.0, from which it refuses
(API-hook-refuses-fixups-for-main), and `hook::decided_as` places a tree before the floor at
v0.11.0. Its unit tests set v0.12.3, v0.13.0, releases before the floor, and one past every
release. The session settles with the human which of them a test of `src/hook.rs` may set. A rule
of `nuc`'s own has no row, and it is held to no release.

API-releases-decided-new-hooks-off §6 decides that a rule whose bash check never changed
from v0.11.0
on does not read the release. `tests/releases.rs` already holds each rule and sensor to its row.
The new test holds their unit tests, and those of the hooks, to what the code reads. A release the
code never reads cannot pin anything, and the next floor raise or new release would otherwise
restate the test.

What the check does not decide:

- a test that sets a release its code reads, but pins a branch every release shares;
- a helper that sets, for every case, a release its code still reads.

No convention covers either.

Evidence: #146, the release floor. Measured by this ticket's rule on the tree before #146, the
check would have failed most of it when those tests were written:

- Ticket 06 of #146, the sensors: the ticket counted 10 of the 13 tests of `binding-adrs` and 7 of
  the 11 of `review-binding` as going. None went whole: each also held behaviour v0.11.0 shares,
  and was restated without a release. The tests of both sensors set v0.12.0, their `NEWEST`, on 15
  lines of `binding-adrs` and 26 of `review-binding`, while neither row named v0.12.0. The tests of
  `binding-adrs` also set v0.9.1, which a reason of its row covered. The check fails both.
- Ticket 07 of #146, the hooks: the ticket counted 7 of 22 core tests as going. 3 went, and the
  rest were restated. Its `state` and `push` helpers in `src/hook.rs` had carried v0.8.1 for every
  case, while the hook core branched at v0.7.0, v0.9.0, and v0.11.0. Had the hooks then been held
  to the releases they branched at, as this ticket holds them to none today, the check would have
  failed v0.8.1.

What the check does not prevent: the restating of tests at a floor raise. A test may still set an
allowed release that the raise drops. The check then names every such test, the list each ticket
of #146 counted by hand, but each still has to be restated or removed.

The second design revision of 2026-12-15 first wrote this as a convention entry. The review of that
revision, in its pull request, found that the entry misread the count, and that a check decides
most of it.
[`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) asks that a mistake a check
would have caught becomes a check, and this check would have caught most of the evidence above, so
the entry was dropped for this ticket.

## Acceptance criteria

- [ ] Given a unit test of a rule whose row names no release, which sets v0.12.0, when
  `cargo test --test releases` runs, then it fails and names the module, the line, the release,
  and the row.
- [ ] Given a unit test of a rule that sets a release at which its row says the check changed, or
  v0.11.0 for such a rule, when the test runs, then it passes.
- [ ] Given a unit test that sets v0.11.0 on a row whose every change a reason covers, such as
  `devcontainer/lock`, when the test runs, then it fails.
- [ ] Given a unit test that sets the release before a change, or a release the row's reason
  covers, when the test runs, then it fails.
- [ ] Given the same cases for a sensor and its `sense/<name>` row, when the test runs, then it
  fails and passes alike.
- [ ] Given a unit test of `src/hook.rs` that sets a release the human did not allow for the
  hooks, when the test runs, then it fails and names the module as one without a row.
- [ ] Given a unit test of a rule of `nuc`'s own that sets any release, when the test runs, then it
  fails and names the module as one without a row.
- [ ] Given this repository's tree, when the test runs, then it passes, or the hand-off lists each
  test it names and how the session restated it.
- [ ] Given the change, when `nuc gate` runs, then it passes.

## Read first

- Touches: `tests/releases.rs`, `tests/parity/releases.tsv` (its header, where it says what reads
  the table), the unit tests under `src/rules/`, `src/sense/`, and in `src/hook.rs` that the test
  names
- API-releases-decided-new-hooks-off §6, API-sensors-ported-while-git-only,
  TEST-parity-corpus-from-v0-11
- `docs/ARCHITECTURE.md`, *Rules*: what `tests/releases.rs` holds the rules to

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and what counts as a release
in a test is the human's to decide. The stop comes in two places:

- The tests name versions that are no template release, such as the `minimum` of `nuc.toml` or a
  version of `nuc`. The session cannot tell such a version from a release by its form. It names
  the forms it finds and asks the human how the test tells them apart.
- A unit test pins the refusal of a release before the floor. The session asks whether the test
  allows it.
