# Ticket: `nuc gate` passes the fixups check without bash

## What to build

The fixups check of v0.13.0 and later judges only a pull request into `main`, which CI hands it. The
runner passes it `"${range_fixups[@]}"`, which `nuc gate` reads as no argument. Without arguments
the bash passes on every tree:
`Fixups check passed: no pull request into main to judge. [history/check:none]`.

As API-gate-reads-closed-runner-forms clause 4 decides, the gate's table maps the line of
`scripts/check-fixups.sh` without arguments to that pass:

- in-process, only where the script is the template's of the carried release by its blob;
- as bash where it is not, or where the line carries an argument;
- `nuc.toml` turns nothing on for it, as it turns nothing on for a sensor;
- its self-test is skipped with CI named, as for every script the gate runs in-process.

The mapping is a third kind in the gate's table beside rules and sensors, with its first
release, v0.13.0: before it the template has no fixups check. Its blob lines land in ticket 21
with the others; this ticket tests it with blobs a test gives.

The unit test `the_blob_list_names_each_ported_script_at_each_release_nuc_decides` asks a blob of
every entry at every release of the blob list, through its `Port::Sensor(_) => true` arm for a
sensor. The new kind has no file before v0.13.0. So this ticket changes the test: it asks a blob
of each entry exactly from its first release on, and fails both on a missing blob in that range
and on a blob before it. The reason stands in the test. The blob list holds no line of v0.13.x
until ticket 21, so the test checks the fixups entry over a blob list it gives.

`nuc check` gains no rule for it. Its table `check-fixups.txt` serves the hook rule of ticket 19.

## Acceptance criteria

- [ ] Given a fixture runner with the fixups line and the template's script by its blob, when
  `nuc gate` runs, then the check passes in-process and its self-test shows as skipped with CI
  named.
- [ ] Given a script that differs from the template's blob, when `nuc gate` runs, then the check
  runs as bash with its self-test.
- [ ] Given the line with a plain argument, such as `main`, when `nuc gate` runs, then the check
  runs as bash.
- [ ] Given a `nuc.toml` that turns no rule on, when `nuc gate` runs with the template's script,
  then the check still passes in-process.
- [ ] Given the test of the gate's table, when it runs, then it holds the new kind to a script
  whose bash passes without arguments, by the cases of `check-fixups.txt` without a pull request.
- [ ] Given the check of one entry of the blob-list test, run on the fixups entry over a blob list
  the test gives and a set of releases it gives, v0.12.3 to v0.13.2: where the list holds a
  fixups line at each of v0.13.0 to v0.13.2 and none before, then the check passes. Where it
  lacks the line of v0.13.1, or holds one of v0.12.3, then it fails, once for each direction.
  The test names this split of the check into one per entry as its change.

## Read first

- Touches: `src/gate.rs`, `src/shell/gate.rs`, `tests/contract.rs`, `tests/support/gate.rs`
- `docs/adr/API-gate-reads-closed-runner-forms.md`: clause 4 and *Enforcement*
- The template's `scripts/check-fixups.sh` and `scripts/fixtures/check-fixups.txt` at v0.13.0
- The golden path: `Port::Sensor` of the gate's table
- The seam: the gate's unit tests and the process seam of the contract tests

## Blocked by

- docs/plan/nuc-v0-13/01-tracer-gate-reads-v0-13-runner.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the mapping is on the
fail-closed path of the gate. The stop: where the template's fixups check of any release passes
other than by its key `history/check:none` without arguments, the session writes the release
here and hands off.
