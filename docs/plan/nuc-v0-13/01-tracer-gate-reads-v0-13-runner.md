# Ticket: `nuc gate` reads the runner of v0.13.1 and v0.13.2 and runs its host scripts as bash

## What to build

The tracer bullet. `nuc gate` reads the runner of template releases v0.13.1 and v0.13.2 as
API-gate-reads-closed-runner-forms decides, clauses 1 to 3, 6, 7, and 9:

- the words `"${range_base[@]}"`, `"${range_review[@]}"`, and `"${range_fixups[@]}"`, each a
  whole word after the script, as no argument; every other word with `$`, a quote, a brace, or a
  backslash stays not decided;
- the words only where the runner holds the template's four lines of the arrays and its `ci=()`
  exactly, and the names `range_base`, `range_review`, `range_fixups`, and `ci` stand on no line
  of code but the template's lines and the `run` lines clause 1 reads: a closed rule, whatever
  the other line does; otherwise the runner is not decided (clause 2). The rule holds only for a
  runner with a range word or the loop. `nuc` carries the template's lines that name them;
- the host loop, recognised by its four lines exactly, replaced at its place by one check per
  host script: each file `scripts/host/<host>/<name>.sh` named `test-*.sh` or `check-*.sh`, or
  `sensor-*.sh` without a `# On instruction:` line in its header, read as `host_on_instruction`
  reads it (lines that start with `#` in the first column, up to the first other line), in the
  order of the bytes of their paths, labelled `<host>: <name>.sh`, without arguments. As
  `host_scripts` finds them: in the working tree, untracked and ignored files included; no name
  that starts with a `.`; a regular file or a link to one, never a directory; a linked
  `scripts/host/` or `scripts/host/<host>/` followed. A link, of a file or a directory, that leads
  outside the repository is not decided (Q-12);
- the loop only where the runner sources `scripts/lib/host.sh` by the template's `source` line and
  names `host_scripts`, `host_on_instruction`, and `host.sh` on no other line of code but the
  `run` lines clause 1 reads (clause 3);
- the loop only where `scripts/lib/host.sh` is the template's file of a release whose runner has
  the loop, by its blob (a581f1e… at v0.13.1 and v0.13.2). `nuc` carries that blob in a list of
  its own, `src/gate.host.blobs`, not in `src/gate.blobs`: a line there would move `newest()` to
  v0.13.x and fail the test that every ported script has a line at every listed release.
  `scripts/check-parity.sh` holds the list to the tags;
- the kind of a script by the name of its file: a self-test `test-*.sh` pairs with `<name>.sh` in
  its own directory, a sensor is `sensor-*.sh` without `--require`, and changed mode reads the
  `# Inputs:` line of any self-test it runs as bash;
- `--ci` refused as an unknown argument.

`nuc hook` reads the runner through the same reader, so a runner of v0.13.1 or later that carries
`Documentation consistency` answers the documentation check as on v0.12.x.

`nuc` carries no blob of v0.13.x yet, so every script of a tree of v0.13.x runs as bash. That is
the point of the tracer: the list is read and run as the runner runs it, before any port. The blob
lines land last, in ticket 21.

## Acceptance criteria

- [ ] Given a fixture whose runner carries the five `run` lines of v0.13.2 with range arrays, when
  `nuc gate` runs, then each script runs without an argument from an array, and the run passes or
  fails as the runner's does.
- [ ] Given the host loop and a directory `scripts/host/github/` with a self-test, a check, a
  sensor, a sensor whose header says `# On instruction:`, a sensor whose `# On instruction:` line
  follows a blank line after its first line, a sensor whose `# On instruction:` line follows a
  line `  # x` with blanks before its `#`, a file `lib.sh`, and a script in a subdirectory, when
  `nuc gate` runs, then exactly the self-test, the check, the first sensor, and the two sensors
  whose header ended early run at the loop's place, in C order, labelled `github: <file>`, as the
  runner runs them.
- [ ] Given a loop line changed by one byte, or a `run` line with a word `"${other[@]}"`, when
  `nuc gate` runs, then it exits 2, names the line, and runs nothing.
- [ ] Given a runner with the range words whose array lines differ from the template's by one byte,
  or one more line `range_fixups=(main origin/main HEAD)`, `range_base+=(x)`, `ci=(main a b)`,
  `printf -v range_fixups %s main`, `eval 'range_fixups=(x)'`, `: "${ci[0]:=main}"`, or the
  template's `ci=("$2" "$3" "$4")` without its six blanks at the top level, when `nuc gate` runs,
  then it exits 2, names the line, and runs nothing. The last case holds that a line is compared
  with its indentation.
- [ ] Given a comment line that names `ci`, the template's `--ci` lines, and a line
  `run "Lint the ci config" scripts/check-ci-config.sh ci`, when `nuc gate` runs, then none makes
  the runner not decided, and the `run` line runs with its argument `ci`.
- [ ] Given a runner of v0.12.3 with a project's line that names `ci`, when `nuc gate` runs, then
  it reads the list as before, since the runner has no range word and no loop.
- [ ] Given a runner with the range words but without the template's `ci=()`, when `nuc gate`
  runs, then it exits 2.
- [ ] Given a runner that defines `host_scripts()` after its `source` lines, or sources another
  file for it, when `nuc gate` runs, then it exits 2 and names the line.
- [ ] Given a runner with the loop and a line `run "Lint lib/host.sh" scripts/check-host-lib.sh`,
  when `nuc gate` runs, then it reads the line and runs the check.
- [ ] Given an untracked `scripts/host/github/check-u.sh`, a gitignored `check-i.sh` beside it, a
  `scripts/host/.x/check-h.sh`, a directory `scripts/host/github/check-d.sh`, a link `check-l.sh` to
  a check in the tree, and a `scripts/host/gl` that links to a directory in the tree, when
  `nuc gate` runs, then the untracked, the ignored, the linked check, and the checks of `gl` run,
  and the hidden one and the directory do not, as the runner's `host_scripts` decides.
- [ ] Given a host script, or a `scripts/host/<host>` directory, that links outside the repository,
  when `nuc gate` runs, then it exits 2 and names the link.
- [ ] Given a `scripts/lib/host.sh` that differs from the template's blob, when `nuc gate` runs a
  runner with the loop, then it exits 2 and names the library.
- [ ] Given `--changed` and a host self-test whose `# Inputs:` the branch left alone, when
  `nuc gate` runs, then the self-test is skipped as the runner skips it; a host sensor shows its
  first line as a sensor.
- [ ] Given `nuc gate --ci main a b`, when it runs, then it exits 2 as on an unknown argument.
- [ ] Given a runner of v0.13.2 with `Documentation consistency`, when `nuc hook pre-commit` runs
  off `main`, then it answers 4, and `nuc gate --only "Documentation consistency"` runs the check.
- [ ] Given the runner and host scripts of the template's tree at v0.13.2 in a fixture, when
  `nuc gate` runs, then every check runs as bash, and the exit agrees with `scripts/check-all.sh`.
- [ ] Given a blob of `scripts/lib/host.sh` that its tag does not bear out, when
  `scripts/check-parity.sh` runs, then it fails and names it.
- [ ] Given a runner of v0.11.0 to v0.12.3, when `nuc gate` runs, then it plans and runs as
  before: the existing gate tests pass unchanged.

## Read first

- Touches: `src/gate.rs`, `src/gate.host.blobs` (new), `src/shell/gate.rs`, `src/hook.rs`,
  `tests/contract.rs`, `tests/support/gate.rs`, `tests/hooks.rs`, `scripts/check-parity.sh`,
  `scripts/test-check-parity.sh`, `docs/ARCHITECTURE.md`
- `docs/adr/API-gate-reads-closed-runner-forms.md`: *Decision*, clauses 1 to 3, 6, 7, 9, and
  *Enforcement*; `docs/adr/API-hook-contract-runs-gate.md`: what `nuc hook` decides for the label
- The template's `scripts/check-all.sh` and `scripts/lib/host.sh` at v0.13.1 and v0.13.2, from its
  repository in the parity cache, `.scratch/parity/nuc`
- The golden path: `read_list`, `plan`, `is_self_test`, and `needs_run` of the gate's core, and
  the gate tests of `tests/contract.rs`
- The seam: the process seam of the contract tests, and the unit tests of the gate's core

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the reader of the runner
is a parser of repository content on the fail-closed path. The stop: where a line of the
template's runner of v0.13.1 or v0.13.2 needs a form the ADR does not name, the session writes
the line here and hands off, without widening the set. API-gate-reads-closed-runner-forms is not
accepted after this ticket: tickets 13, 18, and 21 implement the rest of its clause 4, and the
maintainer decides it after ticket 21.
