# Ticket: The sensor reads the rulesets of main and secret scanning

## What to build

Points 1 and 2 of the script in `nuc sense repo-settings`: the rules in effect on `main` from every
ruleset that targets it, held to the list under *Repository settings* of `CONTRIBUTING.md` and the
names between its `required-checks` markers; and secret scanning with push protection, which the
report says it could not read where the token is no admin's. All 29 cases of the script's self-test
hold, each named by what it decides.

## Acceptance criteria

- [ ] Given each case of the script's self-test at template release v0.18.0, when the sensor runs on
      the lines its stand-in of `gh` answers, then it prints the line and exits with the code the
      case expects.
- [ ] Given a list of required checks longer than a pipe holds, when the sensor compares it, then it
      reports nothing that does not differ.
- [ ] Given a token that cannot read secret scanning, when the sensor runs, then the report says it
      could not read it.
- [ ] Given the ADR of the command, when a case differs from the script, then the ADR names the
      difference.

## Read first

- Touches: `src/sense/`, `src/shell/sense.rs`, `tests/contract.rs`
- The script and its self-test at template release v0.18.0; *Repository settings* of
  `CONTRIBUTING.md`.
- The seam and stand-in of ticket 03.

## Blocked by

- docs/plan/port-template-bash/03-the-sensor-reads-vulnerability-reporting.md

## Mode

with the human: what the `--jq` expressions make of GitHub's JSON is the part the script's self-test
could not run; the human reviews them against a real repository.
