# API-gate-prints-findings-alone: `nuc gate --findings` prints the failed checks, the checks that skipped something, and the end of the report, and nothing of a check that passed

- **Status:** ⚪ superseded by API-gate-findings-shows-sensor-findings
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the option `--findings` of `nuc gate`, what the report of the gate shows under it, its combination with the other options, and its tests

## Context

Issue #267 measures what the gate's output costs a session. A green tree gave 120 lines under
`nuc gate --verbose`, almost all of them checks that passed. The review handed that file to a fresh
reviewer, and each line was read once fresh and then from the cache on every later turn. The issue
asks for a short form that prints only the findings, the skipped checks, and the summary.

API-gate-runs-lists-per-release decides the gate's report. A check that passed shows its last line,
`ok: <label> (<n> s) — <line>`, and each other line of it that says it skipped something. A sensor
shows its first line and how many more it has. A failed check shows all it printed under
`==> <label>`. `--verbose` shows every check that way. The report ends with the slowest check and
`All checks passed.`, or `FAILED:` and the failed labels. The hooks, the CI jobs, and the
template's skills read this output, so its default and `--verbose` stay.

API-gate-runs-lists-per-release §2 names the gate's options, and other ADRs add to them, as
API-pre-push-names-uncommitted-paths adds `--only`. This ADR adds one the same way, with one more
usage error to the list of its clause 4, and the usage line of `nuc gate` names it.

The maintainer decided on 2026-12-28 that the short form is an option of `nuc gate` alone. The
sensor lines the gate prints follow it, and `nuc sense <name>` is unchanged: a sensor's report is
the bash's, byte for byte (API-sensors-ported-or-own).

## Decision

We will have `nuc gate --findings` print the checks that failed or skipped something and the end
of the report, and nothing of a check that passed.

1. **The option.** `--findings` is an option of `nuc gate`, taken at most once. It combines with
   `--changed`, `--only`, and `--ci` as the default does. With `--verbose` it is a usage error, exit
   2, as every other usage error of the gate.
2. **A failed check.** A check that failed shows what it shows by default: all it printed under
   `==> <label>`. A sensor whose run failed shows the same.
3. **A check that skipped something.** A check that did not fail shows its default lines where it
   skipped something. That is where the run skipped it, as an entry of a list all of whose rules
   `nuc.toml` leaves off. It is also where one of the lines it printed, its last among them,
   contains `skip` once ASCII letters are lowered.
4. **Everything else.** A check that passed and skipped nothing shows nothing. A sensor that did not
   fail shows nothing.
5. **The end.** The end of the report stands as the default prints it. That is the slowest check
   with the seconds of the run, then `All checks passed.` or `FAILED:` with the failed labels. A
   green run without a skipped check prints the end alone.
6. **What stays.** The checks that run, their order, the job control, the lock, and the exit codes
   are those of the same run without `--findings`. Only the lines on the standard error differ. The
   findings of the checks run in-process stand on the standard output as before. The default and
   `--verbose` print as before, byte for byte.

**Out of scope:**

- a short form of `nuc sense <name>`, which stays the bash's;
- whether a later release makes the short form the default, which the template decides once its
  skills name it;
- the template's review skill, which names the option once it is released.

## Latitude

None.

## Alternatives considered

- **The short form as the default where nothing fails** — what #267 suggests. But the hooks and
  the CI logs print the default today, and a project reading them would lose the lines it reads.
  The template can make it the default later.
- **A short form of every sensor, `nuc sense <name> --findings`** — the other half of #267. But a
  sensor's report is the bash's, byte for byte, and each sensor would need its own notion of a
  finding. The maintainer left it out.
- **`--findings` combined with `--verbose`, the failed checks in full and nothing else** — one more
  form. But that is what `--findings` already prints for a failed check.

## Sources / Prior art

- hivevm/nuc-tools#267, with the measures of hivevm/nuc#192.
- The maintainer's decisions of 2026-12-28.
- `src/gate.rs` as it stands on 2026-12-28: how the report shows each check.
- The quiet modes of test runners, such as `cargo test -q`, which print the failures and the
  summary.

## Consequences

- Positive: a session or a reviewer reads a green gate in two lines, and a red one by its failures.
- Positive: nothing a hook, a CI job, or a skill reads today changes.
- Negative: a sensor's report is hidden under `--findings`; a session that needs it runs the sensor
  or the default.
- Follow-ups: the template's review skill naming the option.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-gate-prints-findings-alone`. Its tests
check:

- that on a green tree without a skipped check, `nuc gate --findings` prints the end of the report
  alone and exits 0;
- that a run with a failed check, a skipped check, a check that passed, and a sensor exits 1;
- that it prints the failed check in full, the skipped check's line, and the end, and nothing of
  the other two;
- that a check that passed with a line holding `Skipped` shows its default lines;
- that `--findings` with `--verbose` exits 2, and with `--only` runs the checks `--only` names;
- that the default and `--verbose` print as before.

`tests/isolation.rs` runs the option on the bait as the default runs.
