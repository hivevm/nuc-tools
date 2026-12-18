# Ticket: Variants for the keys of v0.13.x, and the gate's parity with the runner of v0.13.2

## What to build

The pins of ticket 11 compare the template's trees as they are, on which the new keys never fire.
This ticket adds what makes them fire, and holds `nuc gate` to the runner of v0.13.2:

- **Variants** in `tests/parity/variants.tsv`, each for the trees of v0.13.x it applies to:
  - `docs/adr-refs:inactive`, a citation of a superseded ADR outside `docs/adr/`;
  - `docs/check-tables:absent`, `untested`, and `unread`, with the rule's rows of
    `tests/parity/normalize.tsv`, which ticket 03 left out: the harness fails a ported rule
    without a variant (TEST-parity-corpus-from-v0-11 §2), and no tree of the corpus carried
    v0.13.x before ticket 11;
  - `docs/check-lists:orphan`, a host script the loop does not find;
  - `traceability/citations:split`;
  - `traceability/sensor-tests` and `shell/mode` on a script under `scripts/host/github/`.
- **Gate scenarios** in `tests/parity/gates.tsv` on the tree of v0.13.2, as
  API-gate-reads-closed-runner-forms clause 11 asks:
  - a full run and a run with `--changed`, with the range arrays and the host loop;
  - a host self-test whose inputs the branch left alone;
  - a host sensor whose header says it runs on instruction.

  `nuc` carries no blob of v0.13.x yet, so every check runs as bash in these scenarios. Ticket 21
  runs them again once the blobs turn the ported scripts in-process.

## Acceptance criteria

- [ ] Given each variant, when `scripts/check-parity.sh` runs, then the bash reports the variant's
  rule and `nuc` agrees, on each tree it is for.
- [ ] Given the gate scenarios on the tree of v0.13.2, when the harness runs them, then `nuc gate`
  and `scripts/check-all.sh` agree on the exit and on each check's result, the host scripts' among
  them.
- [ ] Given a scenario that breaks a host check, when the harness runs, then both fail on it.

## Read first

- Touches: `tests/parity/variants.tsv`, `tests/parity/normalize.tsv`, `tests/parity/gates.tsv`,
  `tests/parity/gate-scenarios.sh`, `scripts/lib/gate-parity.sh`, `scripts/check-parity.sh`
- `docs/adr/TEST-parity-corpus-from-v0-11.md`: *Decision*, clause 2;
  `docs/adr/API-gate-reads-closed-runner-forms.md`: clauses 3, 6, and 11
- The golden path: the variants and gate scenarios of v0.12.0
- The seam: the parity harness

## Blocked by

- docs/plan/nuc-v0-13/01-tracer-gate-reads-v0-13-runner.md
- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where a variant
shows a difference between `nuc` and the bash, the session writes it here as a defect of the port
that owns the rule and hands off; it does not fix the rule in this ticket.
