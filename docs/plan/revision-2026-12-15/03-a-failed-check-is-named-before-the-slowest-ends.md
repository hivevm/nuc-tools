# Ticket: A check that fails in seconds is named before the run waits on the slowest

## What to build

`nuc gate` runs the checks side by side, but it prints its report only after every check has
ended: `run` of `src/shell/gate.rs` collects what `Jobs::run` returns for the whole list, and only
then writes the findings and the report of `gate::report`. API-gate-runs-check-all-list §7 does
not ask for that wait. It asks only that each check's line stands on the standard error in the
order of the list, followed by the slowest check and the summary. In the list of
`scripts/check-all.sh`, `Documentation consistency` is the second `run` line and `Comment width`
the fourth. Parity is the 58th of 60, and the slowest: 700 s to 980 s of a full run. A width check
or the documentation check fails in 7 s or less, and the run says so only after Parity ends.

Evidence, from the logs of the full runs, local to the sessions that ran them:

- The `nuc gate` work (#142, #149): of 43 full runs, 13 failed. 11 of them failed only on
  `Comment width` or `Documentation consistency`: a line wider than 100 columns or a section
  reference that matched nothing. Each of those checks took 0 s to 7 s, and each run 717 s to
  859 s, about 8,500 s in all.
- The release floor (#146): of 17 full runs, 4 failed only on such a check, the width twice and the
  documentation check twice, after 716 s to 1022 s each, about 3,200 s in all. The design revisions
  of 2026-12-15 counted them.

42 of the 43 runs of the `nuc gate` work were of `scripts/check-all.sh`, the template's runner,
which [`AGENTS.md` §5](../../../AGENTS.md#5-quality-bar--definition-of-done) tells a session to run
before pushing. The runner collects every result before it prints a line, too, and `nuc gate`
copied that order. A change to `nuc gate` alone therefore helps only where `nuc gate` runs: in the
hooks, and in a session that runs it in place of the runner. The runner is the template's, so this
project does not change it; the design revision of 2026-12-15 drafted the same finding for the
template.

The human picks one of these, and the session builds it:

1. **Recommended.** `nuc gate` prints each check's line as soon as that check and every check
   before it in the list have ended, and the slowest check and the summary after the last. The
   findings of a check it runs in-process stand on the standard output at the same moment, in the
   same order. The bytes of the output and the exit code stay as they are; only the moment each
   line appears moves. This keeps API-gate-runs-check-all-list §7 as accepted, so no ADR comes
   first. With this list, the documentation check and the width check stand within seconds, since
   the checks before them are self-tests of seconds.
2. `nuc gate` writes a line on the standard error as soon as any check fails, such as
   `FAILED: <label> (<n> s)`, out of the order of the list, and keeps the ordered report at the end
   as it is. This changes the accepted API-gate-runs-check-all-list §7, so a superseding ADR comes
   first, through the `propose-adr` skill, in a commit of ADRs only. It helps where a check late
   in the list fails fast, which option 1 does not.
3. `--only` takes several labels, so that a session runs the checks of seconds first, as
   `nuc gate --only "Documentation consistency" --only "Comment width"`. This changes
   API-gate-runs-check-all-list §5, which names one label, and API-gate-runs-check-all-list §8,
   which exits 2 on `--only` given twice, so a superseding ADR comes first as well.
4. Nothing changes in `nuc gate`. A session runs `scripts/check-docs.sh` and
   `scripts/check-comment-width.sh` before a full run, and this ticket closes with that line in
   `CONTRIBUTING.md`, beside the hooks. That is a rule in prose for what a check could decide, so
   the session says so in the hand-off.

The parity harness compares results, not order, timing, or wording, so none of the options moves
its gate scenarios.

## Acceptance criteria

- [ ] Given the human's choice, when the session starts, then the ticket names it under *Mode*.
- [ ] For option 1: given a list whose first check fails at once and whose last waits until a file
  appears, when `nuc gate` runs, then the line of the failed check stands on the standard error
  while the last check still waits; once the test writes the file, the whole output and the exit
  code equal those of a run that printed at the end.
- [ ] For option 1: given a list whose first check waits until a file appears and whose second
  fails at once, when `nuc gate` runs, then nothing of the second check stands on the standard
  error before the test writes the file, and then both lines stand in the order of the list.
- [ ] For option 2: given a list whose second check fails at once and whose first waits until a
  file appears, when `nuc gate` runs, then the line of the failed check stands on the standard
  error before the first check ends, and the ordered report and the exit code are as before.
- [ ] For option 3: given two `--only` labels, when `nuc gate` runs, then it runs exactly those two
  checks, in the order of the list, and a label no check carries still exits 2.
- [ ] Given the change, when the parity harness's gate scenarios and `nuc gate` run, then both
  pass.

## Read first

- Touches: `src/shell/gate.rs` (`run`, `Jobs::run`), `src/gate.rs` (`report`, `only`),
  `tests/contract.rs` (the tests of `nuc gate`), `README.md` (*Commands*, the line of `nuc gate`),
  `CONTRIBUTING.md` for option 4
- API-gate-runs-check-all-list §5, API-gate-runs-check-all-list §7,
  API-gate-runs-check-all-list §8, API-hook-contract-runs-gate, NUC-checks-are-bash
- The `propose-adr` skill for options 2 and 3

## Blocked by

- None (can start immediately)

## Mode

The human chose option 1 on 2026-12-15: `nuc gate` prints each check's line as soon as that check
and every check before it in the list have ended, with the slowest check and the summary after the
last. The bytes of the output and the exit code stay the same, and no ADR comes first.

with the human: the choice among the options is the human's, and options 2 and 3 change an
accepted ADR. DEV-one-agent-one-ticket allows no unattended work. The stop: for options 2 and 3,
the session builds nothing before the superseding ADR is proposed and the human has reviewed it.
For option 1, where printing early would change a byte of the output, the exit code, or a line
that API-gate-runs-check-all-list §7 decides, the session names the case and asks the human before
it goes on.
