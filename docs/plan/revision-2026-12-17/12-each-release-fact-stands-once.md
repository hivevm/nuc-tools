# Ticket: Each release fact stands once

## What to build

Three facts about the template's releases each stand twice in the source, and nothing but a reader
keeps the copies in step:

- the release that brought `scripts/check-fixups.sh` stands as the `Version(0, 13, 0)` of its
  `Port::Pass` entry in `gate::PORTED` (`src/gate.rs`) and as `hook::FIXUPS_SINCE`
  (`src/hook.rs`);
- the last release at which `scripts/sensor-action-refs.sh` stands at its path is the literal
  `Version(0, 13, 0)` of its `Port::Sensor` entry in `gate::PORTED`, the release before
  `rules::HOST_ADAPTERS`, which moved it into the GitHub adapter;
- the blob of `scripts/lib/host.sh` stands in `src/gate.host.blobs` and again in the lines of
  `lib/host.sh` of `src/gate.blobs`, which two parsers read, `host_blobs` and `lines_of`.

Each fact stands in one place after the change, and the other reader takes it from there:

- `PORTED` names `hook::FIXUPS_SINCE`, or the hook names a constant of the gate's;
- the entry of the action references sensor names its last release by the constant it derives
  from, `rules::HOST_ADAPTERS`, with no literal;
- the gate reads the blob of `lib/host.sh` from one list by one parser, and the list it drops goes,
  with `scripts/check-parity.sh`'s check of it.

Ticket 02 removes the copies of each port's first release, and ticket 03 moves the catalogue of
the blobs into a module of its own; this ticket takes what both left.

Evidence: the review of the whole branch `feat/nuc-v0-13` after its rebuild, finding 7. The design
revision filed none of the three; a search of tickets 02 and 03 finds none of them.

## Acceptance criteria

- [ ] Given the source after the change, when a reader searches `src/gate.rs` for
  `Version(0, 13, 0)`, then no entry of `PORTED` names it as a literal.
- [ ] Given a tree of v0.13.0, when `nuc gate` plans the fixups check and `nuc hook pre-push`
  decides `hook/push-fixups`, then both read one constant, and a unit test shows it.
- [ ] Given the blob list of `lib/host.sh`, when the change lands, then it stands in one file, read
  by one parser, and `scripts/check-parity.sh` holds it to the template's tags.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/gate.rs`, `src/gate.blobs`, `src/gate.host.blobs`, `src/hook.rs`,
  `src/rules/mod.rs`, `scripts/check-parity.sh`, `docs/ARCHITECTURE.md` (*Gate*)
- API-gate-reads-closed-runner-forms, API-hook-refuses-fixups-for-main,
  API-releases-decided-new-hooks-off, TEST-parity-corpus-from-v0-11

## Blocked by

- docs/plan/revision-2026-12-17/02-a-port-names-its-first-release-once.md
- docs/plan/revision-2026-12-17/03-the-gate-module-splits-by-concept.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: a copy whose two
values differ, or a list the parity check holds that the change would drop. The session names it
and asks the human which holds before it removes either.
