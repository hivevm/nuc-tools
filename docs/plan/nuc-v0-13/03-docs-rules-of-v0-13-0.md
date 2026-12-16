# Ticket: The documentation rules check v0.13.0: a citation out of force, and a table for every keyed check

## What to build

`nuc check` checks a tree of v0.13.0 and later as the documentation check of that release does:

- **`docs/adr-refs`, reason `inactive`.** Outside `docs/adr/`, a citation of a superseded or
  rejected ADR fails, unless the same line, outside a code span, names its successor. A rejected
  ADR has no successor. `docs/SPECIFICATION.md` is no exception, and its message says that only a
  human lands its change. A file `.gitattributes` marks `linguist-generated` is exempt.
- **`docs/check-tables`, a new rule.** Every check `<dir>/check-<name>.sh` but the runner, whose
  text holds a rule key, has a table `<dir>/fixtures/check-<name>.txt` or
  `check-<name>-*.txt`. Its self-test `<dir>/test-check-<name>.sh` names one on a line that is no
  comment. A longer-named check owns its tables. Reasons `absent`, `untested`, and `unread`.
  - At v0.13.0, `<dir>` is `scripts/`.
  - From v0.13.1 on, it is also each subdirectory of `scripts/host/`.
- **`docs/prose-width`** changes only inside its function at v0.13.0. Its row gives the reason.

Each rule reads the release where its check changed: `rules::RELEASES` gains v0.13.0, and v0.13.1
for `docs/check-tables`. `tests/parity/releases.tsv` gains the rows, the new one for
`check_check_tables`. The releases stand ahead of the corpus until ticket 11 pins them. The new
rule gets its rule ID, its keys, its explanation, and the map from its bash messages in
`tests/parity/normalize.tsv`. The pending cases of `check-docs-record.txt` on this ticket agree.

The gate's table names `docs/check-tables` in ticket 21, not here.

This is the first ticket that adds a release of v0.13.x to `rules::RELEASES`. Tickets 04 to 08
wait for it. The unit test of the gate's blob list,
`the_blob_list_names_each_ported_script_at_each_release_nuc_decides`, asserts that `newest()`, the
newest release of `src/gate.blobs`, is no older than the last of `RELEASES`. The blob lines of
v0.13.x land only in ticket 21, since a line before the ports fails open. So this ticket relaxes
the assertion, as the maintainer decided on 2026-12-16:

- the test names the releases ahead of the blob list in a list of its own: v0.13.0, v0.13.1, and
  v0.13.2;
- it compares `newest()` with the last release of `RELEASES` outside that list, which is v0.12.3
  until ticket 21, and fails where `newest()` is older;
- the test names the reason and ticket 21, which empties the list;
- no release of `nuc` ships between the two tickets, since they land on one `feat/` branch.

Until ticket 21, a tree without a release line places a sensor at v0.12.3 for its blobs, while
`nuc sense` reports as the newest release of `RELEASES`. The relaxed test accepts that gap on the
branch alone.

## Acceptance criteria

- [ ] Given a tree of v0.13.0 whose CONTRIBUTING cites a superseded ADR without its successor,
  when `nuc check` runs, then it reports `[docs/adr-refs:inactive]` at that line; given v0.12.3,
  then it reports nothing for it.
- [ ] Given the same citation with the successor on the line, or inside a code span only, or in a
  file marked `linguist-generated`, when `nuc check` runs, then it reports as the bash of v0.13.0.
- [ ] Given a keyed check without a table, with a table its self-test names only in a comment, and
  with none its self-test names, when `nuc check` runs on v0.13.0, then it reports `absent`,
  `unread`, and `untested` as the bash does.
- [ ] Given a keyed check under `scripts/host/github/` without a table, when `nuc check` runs, then
  it reports `absent` on v0.13.1 and nothing on v0.13.0.
- [ ] Given `tests/parity/releases.tsv`, when `tests/releases.rs` runs, then each new row's rule
  reads the release, or its reason covers it.
- [ ] Given `nuc explain docs/check-tables`, when it runs, then it prints the first sentence of the
  rule's explanation; `tests/contract.rule-ids` and `tests/contract.rule-keys` name the rule and
  its keys.
- [ ] Given the copies of v0.13.2, when `tests/tables.rs` runs, then no case of these rules stays
  pending on this ticket.
- [ ] Given `Version(0, 13, 0)` in `rules::RELEASES` and no blob line of v0.13.x, when the unit
  tests of the gate run, then the blob-list test passes, and it names v0.13.0 to v0.13.2 as ahead
  of the blob list and ticket 21 as the one that empties that list.
- [ ] Given a blob list that lacks the lines of a release of `RELEASES` outside that list, such as
  one without the lines of v0.12.3, when the relaxed test runs, then it fails.

## Read first

- Touches: `src/gate.rs`, `src/rules/docs_adr_refs.rs`, `src/rules/docs_check_tables.rs` (new),
  `src/rules/docs_prose_width.rs`, `src/rules/mod.rs`, `src/shell/mod.rs`,
  `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`, `tests/releases.rs`,
  `tests/contract.rule-ids`, `tests/contract.rule-keys`, `tests/tables.cases`
- `docs/adr/API-releases-decided-from-v0-11.md`: *Decision*, clauses 6 and 7;
  `docs/adr/ARCH-rules-git-gate-runs-bash.md`: *Decision*;
  `docs/adr/API-command-line-declares-checks.md`: the key
- The template's `scripts/check-docs.sh` at v0.13.0 and v0.13.1, its header and the functions
  `check_adr_refs`, `check_check_tables`, and `check_prose_width`
- `docs/CONVENTIONS.md`: *A port copies the bash, quirks included*, *The shell reads, the rules
  decide*
- The golden path: a rule that reads the release, such as `hooks/pin` from v0.12.0
- The seam: the rules' unit tests, `tests/tables.rs`, `tests/releases.rs`

## Blocked by

- docs/plan/nuc-v0-13/02-tables-of-v0-13-2.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the rules parse Markdown
and ADR files. The stop: where a case of the table and the bash of v0.13.0 disagree with the
header's description, the session lists the case here and hands off.
