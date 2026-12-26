# Ticket: The ADRs of nuc 0.14.0

## What to build

Proposed ADRs, written through `propose-adr`, one decision each:

1. A successor of API-command-line-and-exits. It adds three optional keys to a `[[check]]` table:
   `files`, a pathspec (backlog a-declared-check-takes-no-glob), `sensor = true` (backlog
   the-gate-shows-a-declared-check-never-as-a-sensor), and `alone = true` (#221).
   Every other clause of API-command-line-and-exits is carried word for word. The *Applies to*
   keeps each path the old one names.
2. An ADR for the rule `comments/width` (#225). It states the scope as the issue asks, and that
   the width is the width of `docs/prose-width`. It also decides whether the carried list holds
   the rule from v0.15.0 on, or a project names it in `rules`. The question goes to the human in
   the interrogation.
3. Under DEV-checks-change-here-after-bash §2, three ADRs:
   - `traceability/citations` fails a marker that names one identifier twice (#224).
   - The `rs` marker of `tests-kept` takes `#[ignore = "…"]` and `ignore` inside `cfg_attr`
     (#219).
   - `github/check-lists` holds each script that a workflow under `not_gates` runs (#220).

   Each names its rule ID or sensor name and its first release, v0.15.0. It names each row of the
   parity harness that moves, with the cause, or says that none does.

The ticket also confirms that the two fixes of `nuc upgrade` need no ADR. API-upgrade-across-the-
cut names the raise of `minimum` as a follow-up, and the comment it writes keeps its content.

## Acceptance criteria

- [ ] Given the five ADRs, when `nuc check` and `nuc sense plain-rules` run, then the check passes
      and the sensor names no long sentence in them. Each ADR's index row mirrors its status and
      *Applies to*.
- [ ] Given the successor of API-command-line-and-exits, when the grep of `propose-adr` section 4
      runs, then no hit cites the old ADR as binding.
- [ ] Given each ADR under DEV-checks-change-here-after-bash, when it is read, then it names the
      rule ID, v0.15.0, and the parity rows that move, or that none does.
- [ ] Given the human's "<ID> ist angenommen" for each, when the session flips them, then the
      successor's acceptance moves the citations of API-command-line-and-exits, as `propose-adr`
      section 5 says.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: API-command-line-and-exits, DEV-checks-change-here-after-bash,
  API-toml-names-no-gate-workflows, OPS-toolchain-checks-declared-for-gate,
  API-upgrade-across-the-cut, SEC-gate-judges-in-ci §8
- The issues #219, #220, #221, #224, #225, and the backlog entries a-declared-check-takes-no-glob,
  the-gate-shows-a-declared-check-never-as-a-sensor, nothing-holds-the-scripts-of-not-gates,
  tests-kept-misses-forms-of-ignore
- The skill `propose-adr`, sections 2 to 5

## Blocked by

- None (can start immediately)

## Mode

with the human: the human accepts each ADR, and the session stops after the proposal until the human
says "<ID> ist angenommen".
