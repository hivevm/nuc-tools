# API-gate-findings-shows-sensor-findings: `nuc gate --findings` prints the failed and skipped checks, the sensors that report findings, and the end of the report

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the option `--findings` of `nuc gate`, what the report of the gate shows under it, its combination with the other options, and its tests

## Context

Issue #267 measures what the gate's output costs a session. A green tree gave 120 lines under
`nuc gate --verbose`, almost all of them checks that passed. The review handed that file to a fresh
reviewer. Each line was read once fresh and then from the cache on every later turn. nuc 0.16.2
answers with `--findings`, which prints the failed checks, the checks that skipped something, and
the end of the report.

API-gate-runs-lists-per-release decides the gate's report. A check that passed shows its last line,
`ok: <label> (<n> s) — <line>`, and each other line of it that says it skipped something. A sensor
shows its first line and how many more it has. A failed check shows all it printed under
`==> <label>`. `--verbose` shows every check that way. The report ends with the slowest check and
`All checks passed.`, or `FAILED:` and the failed labels. The hooks, the CI jobs, and the
template's skills read this output, so its default and `--verbose` stay.

API-gate-runs-lists-per-release §2 names the gate's options, and other ADRs add to them, as
API-pre-push-names-uncommitted-paths adds `--only`. `--findings` is added the same way, with one
more usage error to the list of API-gate-runs-lists-per-release §4, and the usage line of
`nuc gate` names it.

The maintainer decided on 2026-12-28 that the short form is an option of `nuc gate` alone.
`nuc sense <name>` is unchanged. A first form showed nothing of a sensor that did not fail. The
template's release branch of v0.18.0 tried it on 2026-12-28, as #270 reports. On a branch that
deletes a test file, the tests-kept sensor printed "1 finding(s) for the reviewer — deleted test
file: …". `--verbose` showed it, and `--findings` showed nothing of it. The template's review
skill then ran `nuc sense tests-kept` beside the gate, one more call for what the gate had found.

A sensor that reports findings words them as `<n> finding(s) for the reviewer` in its first line.
The tests-kept and action-refs sensors do so. A sensor's report is the bash's, byte for byte
(API-sensors-ported-or-own), so the gate can read that line without a notion of a finding per
sensor. The maintainer decided on 2026-12-28 that such a sensor shows its report in full.

## Decision

We will have `nuc gate --findings` print the failed checks, the skipped ones, the sensors that
report findings, and the end of the report.

1. **The option.** `--findings` is an option of `nuc gate`, taken at most once. It combines with
   `--changed`, `--only`, and `--ci` as the default does. With `--verbose` it is a usage error, exit
   2, as every other usage error of the gate.
2. **A failed check.** A check that failed shows what it shows by default: all it printed under
   `==> <label>`. A sensor whose run failed shows the same.
3. **A check that skipped something.** A check that did not fail shows its default lines where it
   skipped something. That is where the run skipped it, as an entry of a list all of whose rules
   `nuc.toml` leaves off. It is also where one of the lines it printed, its last among them,
   contains `skip` once ASCII letters are lowered.
4. **A sensor that reports findings.** A sensor that did not fail shows all it printed under
   `==> <label>`, as `--verbose` shows it, where its first line contains `finding(s) for the
   reviewer` after a number other than 0.
5. **Everything else.** A check that passed and skipped nothing shows nothing. Any other sensor that
   did not fail shows nothing.
6. **The end.** The end of the report stands as the default prints it. That is the slowest check
   with the seconds of the run, then `All checks passed.` or `FAILED:` with the failed labels. A
   green run without a skipped check or a sensor's finding prints the end alone.
7. **What stays.** The checks that run, their order, the job control, the lock, and the exit codes
   are those of the same run without `--findings`. Only the lines on the standard error differ. The
   findings of the checks run in-process stand on the standard output as before. The default and
   `--verbose` print as before, byte for byte.

**Out of scope:**

- a short form of `nuc sense <name>`, which stays the bash's;
- whether a later release makes the short form the default, which the template decides once its
  skills name it;
- what other sensors report, such as a design revision that is due, which shows no finding in this
  form.

## Latitude

None.

## Alternatives considered

- **Nothing of a sensor that did not fail** — what an earlier ADR decided. But the reviewer then
  calls the sensor again for what the gate found, as the template's review skill had to.
- **The sensor's first line alone** — one line in place of the report. But the line names how many
  findings there are, not which, so the session still runs the sensor.
- **A notion of a finding per sensor**, such as a due design revision. But each sensor would need
  its own rule, and the bash's reports name their findings in one form already.
- **A short form of every sensor, `nuc sense <name> --findings`** — the other half of #267. But a
  sensor's report is the bash's, byte for byte, and each sensor would need its own notion of a
  finding. The maintainer left it out.
- **The short form as the default where nothing fails** — what #267 suggests. But the hooks and
  the CI logs print the default today, and a project reading them would lose the lines it reads.
  The template can make it the default later.
- **`--findings` combined with `--verbose`** — one more form. But that is what `--findings` already
  prints for a failed check.

## Sources / Prior art

- hivevm/nuc-tools#267, and the template's report on hivevm/nuc-tools#270 of 2026-12-28.
- The maintainer's decisions of 2026-12-28.
- The reports of the sensors tests-kept and action-refs, `src/sense/`.
- `src/gate.rs` as it stands on 2026-12-28: how the report shows each check.
- The quiet modes of test runners, such as `cargo test -q`, which print the failures and the
  summary.

## Consequences

- Positive: a reviewer reads a sensor's findings in the gate's report, without a second call.
- Positive: nothing a hook, a CI job, or a skill reads today changes.
- Negative: a sensor that words a finding otherwise stays hidden under `--findings`.
- Follow-ups: the template's review skill dropping its separate call of the tests-kept sensor.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-gate-findings-shows-sensor-findings`. Its
tests check:

- that on a green tree without a skipped check, `nuc gate --findings` prints the end of the report
  alone and exits 0;
- that a run with a failed check, a skipped check, a check that passed, and a sensor exits 1;
- that it prints the failed check in full, the skipped check's line, and the end, and nothing of
  the other two;
- that a check that passed with a line holding `Skipped` shows its default lines;
- that a sensor reporting a finding shows its report in full, and one reporting none shows nothing;
- that `--findings` with `--verbose` exits 2, and with `--only` runs the checks `--only` names;
- that the default and `--verbose` print as before.

`tests/isolation.rs` runs the option on the bait as the default runs.
