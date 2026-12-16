# Ticket: `nuc sense` ports the rule-load sensor of v0.13.2

## What to build

The rule-load sensor of v0.13.2 counts the words a session starts from: `AGENTS.md`, and what the
binding ADRs sensor prints with `--sections` for a path no ADR names; then the words of each
skill's `SKILL.md`. `nuc sense rule-load` ports it, as API-sensors-ported-while-git-only decides:

- its core takes the binding ADRs report as a value, from `nuc`'s own port of that sensor for the
  release the tree carries, `--sections --path .rule-load-no-such-path`;
- it runs no script of the tree. Where the port refuses, the report says that the binding ADRs
  sensor failed, as the bash says when that sensor fails;
- a word is what `wc -w` counts, as in ticket 14;
- before v0.13.2 it exits 2 with `[sense/rule-load:release]`;
- it exits 2 with `[sense/rule-load:blob]` where the tree's `scripts/sensor-binding-adrs.sh`, or a
  library under `scripts/lib/` it sources, is not the template's file of the carried release by
  its blob, where `nuc` carries no blob of that release, or where git cannot hash a file, as the
  maintainer decided on 2026-12-16 (G-9). The blobs are those of `src/gate.blobs`.

In the gate, the template's rule-load sensor runs the binding ADRs sensor by bash. As
API-gate-reads-closed-runner-forms clause 4 decides, that script counts as a library of the
rule-load sensor. The blob list of ticket 21 names it so, and `scripts/check-parity.sh` holds a
script the file runs by bash beside its `source` lines.

The port brings the row `sense/rule-load` of `tests/parity/releases.tsv`, the sensor scenarios on
the tree of v0.13.2, and the name in `nuc sense`'s list.

`src/gate.blobs` carries no line of v0.13.2 until ticket 21. Until then `nuc sense rule-load`
exits 2 by blob on every tree of v0.13.2, the template's own included. So this ticket tests the
report with blobs a test gives, and leaves rule-load out of the sensors the parity harness
compares. Ticket 21 adds the comparison once the blob lines stand.

## Acceptance criteria

- [ ] Given the template's tree of v0.13.2 and its blobs given to the test, when
  `nuc sense rule-load` runs, then its report equals the bash's, byte for byte.
- [ ] Given a canary script in place of the tree's binding ADRs sensor, when `nuc sense rule-load`
  runs, then the canary stays unrun and the command exits 2 with `[sense/rule-load:blob]`.
- [ ] Given a `scripts/lib/adr.sh` that differs from the template's, when `nuc sense rule-load`
  runs on v0.13.2, then it exits 2 with `[sense/rule-load:blob]`.
- [ ] Given a tree without skills, and one whose binding ADRs port refuses, each with the
  template's binding ADRs sensor, when the sensor runs, then it reports as the bash does.
- [ ] Given a tree of v0.13.1, when `nuc sense rule-load` runs, then it exits 2 with
  `[sense/rule-load:release]`.
- [ ] Given a blob list whose rule-load line leaves out `sensor-binding-adrs.sh`, when
  `scripts/check-parity.sh` checks it against the tag of v0.13.2, then it fails and names it.

## Read first

- Touches: `src/sense/rule_load.rs` (new), `src/sense.rs`, `src/shell/sense.rs`,
  `src/gate.rs`, `tests/contract.rs`, `tests/parity/releases.tsv`, `tests/parity/sensors.tsv`,
  `scripts/check-parity.sh`, `scripts/test-check-parity.sh`
- `docs/adr/API-sensors-ported-while-git-only.md`: *The rule-load sensor* and *Enforcement*;
  `docs/adr/API-gate-reads-closed-runner-forms.md`: clause 4 and *Enforcement*
- The template's `scripts/sensor-rule-load.sh` and its self-test at v0.13.2
- The golden path: ticket 06's binding ADRs sensor of v0.13.1
- The seam: the sensor's unit tests, the contract tests, the sensor scenarios

## Blocked by

- docs/plan/nuc-v0-13/06-plain-rules-and-binding-adrs-of-v0-13.md
- docs/plan/nuc-v0-13/17-work-measures-and-release-notes.md
- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where the bash's
figure of the binding ADRs sensor and `nuc`'s differ on a tree whose sensor is the template's,
the session writes the tree here and hands off. API-sensors-ported-while-git-only is not
accepted after this ticket: the parity of rule load starts in ticket 21, which carries the
acceptance step.
