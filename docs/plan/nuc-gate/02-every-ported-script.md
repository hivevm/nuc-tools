# Ticket: `nuc gate` runs every ported script in-process and leaves its self-test to CI

## What to build

The rest of the mapping, by the table below, which this ticket carries for the spec. `nuc gate`
runs the traceability, Dev Container, and
hooks-pin checks as their `nuc check` rules, and the eight git-only sensors as `nuc sense`, with
the arguments the runner's line passes, `--require` included. A sensor shows its first line and
how many more lines it has, as the runner shows it. The self-tests of each ported script, of the
runner, and of the two branch scripts show as skipped with CI named. The shell lint never runs
in-process.

The table names the rules of each check per template release, as its bash script of that release has
them; `docs/inherited-adrs` and `docs/no-draft-on-main`, for one, are absent from some. Where `nuc
check` or `nuc sense` cannot place the release of the tree, such as one before v0.11.0, the script
is not run in-process; from ticket 05 on it runs as bash, and its self-test with it. Every other
refusal, such as an unreadable `nuc.toml`, a minimum above the running `nuc`, or an unknown rule,
fails the check and falls back to nothing. A self-test pairs with its script as `test-<name>.sh`
with `<name>.sh`.

| Script of the list | `nuc gate` runs | Its self-test, locally |
|---|---|---|
| `check-docs.sh` | the `docs/` rules of `nuc check` | CI only |
| `check-traceability.sh` | the `traceability/` rules | CI only |
| `check-devcontainer.sh` | the `devcontainer/` rules | CI only |
| `check-hooks.sh` | `hooks/pin` and `hooks/toml` | CI only |
| `check-shell.sh` | bash: ShellCheck, `shell/root`, and `shell/bash-floor` are not ported | runs |
| `sensor-tests-kept.sh` | `nuc sense tests-kept` | CI only |
| `sensor-binding-adrs.sh` | `nuc sense binding-adrs` | CI only |
| `sensor-plain-rules.sh --require` | `nuc sense plain-rules --require` | CI only |
| `sensor-revision-due.sh` | `nuc sense revision-due` | CI only |
| `sensor-plan-frontier.sh` | `nuc sense plan-frontier` | CI only |
| `sensor-backlog.sh` | `nuc sense backlog` | CI only |
| `sensor-action-refs.sh --require sha` | `nuc sense action-refs --require sha` | CI only |
| `sensor-review-binding.sh` | `nuc sense review-binding` | CI only |
| `ready-for-main.sh` (on instruction) | not run; `nuc branch ready` ports it | CI only |
| `drop-merged-branch.sh` (on instruction) | not run; `nuc branch drop` ports it | CI only |
| `check-all.sh`, the runner | `nuc gate` | CI only |
| the git hooks | the shims and `nuc hook`; the shims stay sh | runs: it tests the shims every commit runs |
| `remap.sh` of the skill `normalize` | not ported | runs |
| the four sensors that read GitHub or run the checks (on instruction) | not ported | runs |
| this repository's own: `check-build.sh`, `check-deps.sh`, `check-parity.sh`, `check-comment-width.sh`, `check-adr-text.sh`, `check-compose.sh`, `check-dashboards.sh`, `check-workflows.sh`, `check-macos-floor.sh`, `check-gates.sh`, `sensor-unrun-lines.sh` | bash; they stay in the runner's list | runs |
| this repository's self-tests without a check of their own: the gh wrapper, the two installers, the latency benchmark, the release tooling | bash | runs |

`check-comment-width.sh` counts as this repository's own: a feature commit of this repository added
it, and `scripts/template.blobs` names it only in its header, as the check that reads the list.
`nuc sense review-binding` reads a hand-off only with `--hand-off`. The runner's line passes none,
and the sensor's report without it is what the runner shows.

## Acceptance criteria

- [ ] Given a fixture whose runner lists each ported script and its self-test, with every mapped
  rule turned on, when `nuc gate` runs, then each runs in-process and each self-test shows as
  skipped with CI named.
- [ ] Given a sensor line with `--require sha`, when a reference is not a SHA, then the check fails
  as the runner's does; without `--require`, the sensor never fails and shows its headline.
- [ ] Given the runner's line of the review-binding sensor without a hand-off, when `nuc gate`
  runs, then it shows the report the bash shows without one.
- [ ] Given a tree of a release that lacks a rule the table names for a later one, when `nuc
  gate` runs, then it runs the check in-process without that rule turned on.
- [ ] Given a tree whose release `nuc check` cannot place, such as one before v0.11.0, when `nuc
  gate` runs, then the script is not run in-process and the run exits 2 naming the line.
- [ ] Given a script with one mapped rule turned off, when `nuc gate` runs, then that script is not
  run in-process and the run exits 2 naming the line.
- [ ] Given a `nuc.toml` that names an unknown rule, when `nuc gate` runs, then the check fails and
  the run exits non-zero; nothing is run as bash for it.
- [ ] Given the shell lint's line, when `nuc gate` runs, then it is never run in-process.
- [ ] A test holds the table: each mapped rule is a rule `nuc` knows, and each sensor a name
  `nuc sense` knows.

## Read first

- Touches: the gate's core and shell modules, `src/sense.rs`, `src/rules/mod.rs`,
  `tests/contract.rs`, `docs/ARCHITECTURE.md`
- API-gate-runs-check-all-list §2 and §4, API-sensor-cores-ask-the-shell, ARCH-rules-need-only-git
- The spec's mapping table
- The seam: the process seam of the contract tests

## Blocked by

- docs/plan/nuc-gate/01-tracer-docs-in-process.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: where a script's
rules and the table disagree, the session lists the difference here and hands off.
