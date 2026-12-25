# Ticket: the successors of the own ADRs that name the runner

## What to build

Each accepted ADR of the project whose decision names the bash runner, a template script, or a
path the take-up moves gets a proposed successor. The successor says the same in the terms of
v0.15.0: `nuc gate`, the declared checks, the declaration of workflows that are no gate, and the
new places of the host checks. Where the decision itself changes, the successor says how and why.

The successor of OPS-macos-tests-before-a-release also restores what its review found missing:
the out-of-scope item on workflows that publish or measure, the `Verifies:` marker in its
enforcement, and the sentence on the matrices under *Not mechanically decidable*.

## Acceptance criteria

- [ ] Given the list in the spec's ADR impact, when the session reads each own ADR in force
      against the take-up, then each one whose decision names the runner, a template script, or a
      moved path has a proposed successor, and the hand-off names each that needs none, and why.
- [ ] Given a proposed successor, when the docs check and the plain-rules sensor run, then
      neither reports it.
- [ ] Given each successor, when its *Applies to* is set against its old ADR's, then the hand-off
      names each path it drops, and why.
- [ ] Given the human accepts a successor, when the acceptance lands, then its old ADR is
      superseded and each citation of the old ADR moves by a map, as the propose-adr skill says.

## Read first

- Touches: `docs/adr/SEC-gates-switch-per-check.md`,
  `docs/adr/OPS-macos-tests-before-a-release.md`, `docs/adr/OPS-coverage-names-unrun-lines.md`,
  `docs/adr/DEV-review-reads-surviving-mutants.md`,
  `docs/adr/OPS-dev-container-carries-and-reaches.md`,
  `docs/adr/OPS-crates-pass-deny-and-audit.md`, `docs/adr/SEC-actions-pinned-by-sha.md`,
  `docs/adr/README.md`
- The release notes of template v0.15.0, its steps 4 and 7 and *What a project acts on*.
- The propose-adr skill, sections 3 to 5.
- The spec of this directory, its implementation decisions.

## Blocked by

- None (can start immediately)

## Mode

with the human: every ADR waits for the human's acceptance, and DEV-one-agent-one-ticket allows no
unattended work. The stop: once every successor is proposed, the session hands off and waits.
