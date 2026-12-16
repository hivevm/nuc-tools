# Ticket: The documentation rules of v0.13.1 leave what moved into the GitHub adapter

## What to build

At v0.13.1 the documentation check stops reading what the GitHub adapter now reads. `nuc check`
follows it for a tree of v0.13.1 and later:

- **`docs/check-lists`.** The comparisons with the workflows and the required checks leave. The
  keys `extra`, `gate`, `inline`, `jobless`, `matrix`, `nomatrix`, `nonworkflow`, `ungated`,
  `unnamed`, `unreported`, and `unrun` are gone from v0.13.1 on. What stays:
  - every `scripts/*.sh` runs in the runner or is named on an `# On instruction:` line;
  - the host scripts are found as `host_scripts` finds them, and a host script not found is an
    `orphan` unless its header says `# On instruction:`;
  - `absent` and `runless`.

  The rule reads the `run` lines of v0.13.1 with their range arrays and the host loop as the bash
  rule does. The gate's reader of ticket 01 stays its own.
- **`docs/template-identity`.** The cases of `.github/CODEOWNERS` and of the issue template of
  template findings leave; they move to `github/template-identity` (ticket 16).
- **`docs/opens-no-issue`.** No file under `.github/` is read any more; that moves to
  `github/opens-no-issue`. The fixtures under `scripts/host/*/fixtures/` are left out.

Each rule reads v0.13.1 from `rules::RELEASES`, with its row in `tests/parity/releases.tsv`, ahead
of the corpus until ticket 11. The pending cases of `check-docs-record.txt` on this ticket agree.

Today `nuc check` reports 47 findings on the template's tree of v0.13.1 and 49 on v0.13.2 where
the bash reports none: the check lists against a CI of one job, and the issue-opener forms of the
GitHub adapter's table.

## Acceptance criteria

- [ ] Given the template's trees of v0.13.1 and v0.13.2 with every rule of the documentation check
  turned on, when `nuc check` runs, then it reports nothing and exits 0, as the bash does.
- [ ] Given a tree of v0.13.1 whose workflow runs a script the runner does not run, when `nuc check`
  runs, then `docs/check-lists` reports nothing for it; on v0.12.3 it reports `extra`.
- [ ] Given a host script that `host_scripts` does not find, without `# On instruction:` in its
  header, when `nuc check` runs on v0.13.1, then it reports
  `[docs/check-lists:orphan]`; with that header line, it reports nothing.
- [ ] Given a tree of v0.13.1 that still carries the template-finding issue template after setup,
  when `nuc check` runs, then `docs/template-identity` reports nothing for it.
- [ ] Given an issue-opener form in a file under `.github/` and in a host fixture, when `nuc check`
  runs on v0.13.1, then `docs/opens-no-issue` reports neither.
- [ ] Given `tests/parity/releases.tsv`, when `tests/releases.rs` runs, then each changed row's rule
  reads v0.13.1.
- [ ] Given the copies of v0.13.2, when `tests/tables.rs` runs, then no case of these rules stays
  pending on this ticket.

## Read first

- Touches: `src/rules/docs_check_lists.rs`, `src/rules/docs_template_identity.rs`,
  `src/rules/docs_opens_no_issue.rs`, `src/rules/mod.rs`, `src/shell/mod.rs`,
  `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`, `tests/contract.rule-keys`,
  `tests/tables.cases`
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, clause 6;
  `docs/adr/API-command-line-declares-checks.md`: the key, on a reason a release no longer has
- The template's `scripts/check-docs.sh` and `scripts/lib/host.sh` at v0.13.1, the functions
  `check_check_lists`, `check_template_identity`, and `check_opens_no_issue`
- The golden path: the rule `docs/check-lists` and its branches per release
- The seam: the rules' unit tests, `tests/tables.rs`, `tests/releases.rs`

## Blocked by

- docs/plan/nuc-v0-13/02-tables-of-v0-13-2.md
- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the rules parse workflows
and Markdown. The stop: where the change of `docs/check-lists` would change how the gate reads
the runner, the session leaves the gate's reader alone, writes the conflict here, and hands off.
