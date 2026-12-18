# Ticket: `nuc gate` runs the scripts of v0.13.x in-process, and the documents name v0.13.2

## What to build

The last ticket, since it turns the ports on in the gate. A blob line of v0.13.x before a port would
run the rules of v0.12.x in-process on a tree of v0.13.x, which fails open.

- **The blob lines.** `src/gate.blobs` gains the lines of v0.13.0, v0.13.1, and v0.13.2 for every
  script the gate's table names and each library it sources or runs. The candidates stand in the
  analysis of 2026-12-15, made from the `source` lines, and `scripts/check-parity.sh` holds each
  to its tag. The host scripts sit under `host/github/`, and the rule-load sensor names
  `sensor-binding-adrs.sh` and its libraries.
- **The gate's table.** It names, each from its release:
  - `docs/check-tables` among the rules of the documentation check;
  - the budget, boundary, and GitHub adapter checks with their rules;
  - the fixups check's pass, which ticket 13 named from v0.13.0 already, so its lines come with
    the others;
  - the sensors rule-load, work-measures, and release-notes;
  - the action references sensor at `scripts/host/github/sensor-action-refs.sh` from v0.13.1 on.

  A sensor's entry gets a first release, and a last one where the template moved its file:
  - rule-load from v0.13.2;
  - work-measures and release-notes from v0.13.1, since their bash before asks the host;
  - action-refs at `scripts/sensor-action-refs.sh` up to v0.13.0, and at
    `scripts/host/github/sensor-action-refs.sh` from v0.13.1.

  The blob-list unit test asks a blob of each entry exactly between its first and last release,
  as ticket 13 began it for the fixups kind: it fails on a missing blob in the range and on a
  blob outside it. Its `library` predicate admits the binding ADRs sensor
  as a script the rule-load sensor runs. This ticket names both changes of the existing test,
  with their reason. Without the first release, the obvious fix would add blob lines of earlier
  releases for work-measures, and the gate would run `nuc sense work-measures` in-process on trees
  where it refuses with `[sense/work-measures:release]`.
- **The blob-list test, tightened.** Ticket 03 relaxed
  `the_blob_list_names_each_ported_script_at_each_release_nuc_decides`: it names v0.13.0 to
  v0.13.2 as ahead of the blob list and compares `newest()` with the last release of
  `rules::RELEASES` outside that list. With the lines of v0.13.x in place, this ticket empties the
  list, so the test compares with the last of `RELEASES` again, as before ticket 03. The gate's
  newest release is v0.13.2. The ports added their releases to `RELEASES` already, v0.13.2 by
  ticket 15; this ticket adds none.
- **The rule-load sensor in the harness.** With the lines of v0.13.2, `nuc sense rule-load` reports
  on the template's tree. The parity harness compares it from here on, as ticket 18 deferred.
- **The test seam of ticket 18.** `nuc::shell::rule_load_with`, `pub` and `#[doc(hidden)]`, lets
  the contract tests give the blobs of v0.13.2, which `src/gate.blobs` lacks until here. This ticket
  decides whether to keep it or drop it, and says why. Keeping it holds the refusals of rule-load
  (`:blob`, `:binding`, `:name`, `:file`) on hand-made trees whose stand-in scripts no list
  carries. Dropping it needs another way to give those trees blobs. The three tests that expect
  `[sense/rule-load:blob]` on fixtures without the template's scripts hold either way.
- **The gate scenarios** of ticket 12 run again, now with the ported scripts in-process. Ticket 12
  left seven rows of `tests/parity/gates.tsv` on the trees before v0.13.0, as none can reach its
  state on v0.13.x while `nuc` carries no blob of it: `as-is`, `as-is-changed`, and `bash-red` need
  a self-test left to CI; `ported-red`, `ported-red-changed`, `rule-off-red`, and `library-changed`
  need the real `check-docs.sh` and its libraries, which the fixture stubs until then. This
  ticket adds nuc-v0-13-0, nuc-v0-13-1, and nuc-v0-13-2 to each of the seven. It rewrites the
  table's comment that says why they name the trees before, and drops `as-is-bash` and
  `as-is-bash-changed` where `as-is` and `as-is-changed` then cover them.
- **The skip of changed mode.** `nuc gate` words a self-test it skips in changed mode as the
  runner of the tree's release does. The runner of v0.13.2 prints "skipped — neither it nor its
  inputs changed against main", without "; CI runs it", since CI's run of a pull request skips
  such a self-test too; `nuc gate` still prints the words of v0.13.1 on every tree. The doc
  comment of `UNCHANGED` in `src/gate.rs`, "as the runner's `echo` writes it", is corrected with
  it. Then `gate_results` of `scripts/lib/gate-parity.sh` reads as that skip only the wording of the
  tree's release, where ticket 12 accepts both on every tree.
- **The README** names the releases `nuc` decides, v0.11.0 to v0.13.2, the new rules, the new
  sensors, the hook rule, and the new option of `nuc measure`.
- **The overview** names the host scripts, the closed forms of the runner, the new rule modules,
  and the new sensors. Ticket 13 named the pass, the third kind of the gate's table, already.
- **The specification**, in a commit of its own, changes only the supported release range and the
  names of newly ported checks, as the maintainer granted on 2026-12-16. Where it names neither,
  it stays as it is, and the hand-off says so.

## Acceptance criteria

- [ ] Given the template's tree of v0.13.2 with every rule of the table on, when `nuc gate` runs,
  then every ported script runs in-process, its self-test shows as skipped with CI named, and the
  run passes as the runner does.
- [ ] Given a tree of v0.13.1 whose budget check differs from the template's blob, when `nuc gate`
  runs, then that check runs as bash with its self-test.
- [ ] Given the template's `scripts/check-fixups.sh` of v0.13.x, copied under `tests/gate/`, on a
  tree of each of v0.13.0 to v0.13.2, when `nuc gate` runs the fixups line without arguments, then
  the check passes in-process and its self-test shows as skipped with CI named, as the
  *Enforcement* of API-gate-reads-closed-runner-forms asks of a contract test. With the same
  script and the argument `main`, the line runs as bash with its self-test, the argument its only
  reason. Ticket 13 held both at the unit seam alone, over a blob list its test gives. Its contract
  test `gate_runs_the_fixups_check_as_bash_with_its_self_test_where_it_does_not_pass_it` holds a
  stub as bash, with and without `main`, and names the reason "ahead of the blobs" until this
  ticket. This ticket words that reason as the stub's, that it is not the template's script.
- [ ] Given `src/gate.blobs`, when `scripts/check-parity.sh` runs, then every line is borne out by
  its tag, and every `source` line and every script run by bash of a listed file is listed.
- [ ] Given the test of the gate's table, when it runs, then each rule it names is one `nuc` knows
  at its release, and each sensor one `nuc sense` knows.
- [ ] Given the blob-list test, when it runs, then its list of releases ahead of the blob list is
  empty, and it fails on a blob list whose newest release is older than the last of `RELEASES`.
- [ ] Given a runner of v0.12.3 that lists the work-measures sensor, when `nuc gate` runs, then the
  sensor runs as bash, since its entry begins at v0.13.1.
- [ ] Given the blob-list test, when it runs on `src/gate.blobs`, then it asks each entry for a
  blob exactly between its first and last release. Given a list that lacks a blob in an entry's
  range, one with a work-measures line of v0.12.3, before its first release, or one with an
  action-refs line at `scripts/sensor-action-refs.sh` of v0.13.1, after its last, then it fails.
- [ ] Given the template's tree of v0.13.2, when the parity harness runs `nuc sense rule-load` and
  the bash, then they agree byte for byte.
- [ ] Given the gate scenarios of v0.13.2, when the parity harness runs them, then `nuc gate` and
  the runner agree with the scripts in-process.
- [ ] Given the rows `as-is`, `as-is-changed`, `bash-red`, `ported-red`, `ported-red-changed`,
  `rule-off-red`, and `library-changed` of `tests/parity/gates.tsv`, when the parity harness runs
  them, then each runs on nuc-v0-13-0, nuc-v0-13-1, and nuc-v0-13-2 as well, and reaches its
  state there: a self-test left to CI, or a ported check that fails in-process.
- [ ] Given a branch that leaves a self-test's inputs alone on the template's tree of v0.13.2, when
  `nuc gate --changed` runs, then it skips the self-test in the words of that tree's runner, and
  the gate harness reads no other wording of that tree as the skip of changed mode.
- [ ] Given the README and the overview, when `scripts/check-docs.sh` and the overview's test run,
  then they pass, and the README names v0.13.2 as the newest release `nuc` decides.
- [ ] Given the change of the specification, when it is reviewed, then it is a commit of its own
  that changes only the release range and the names of ported checks.

## Read first

- Touches: `src/gate.blobs`, `src/gate.rs`, `src/rules/mod.rs`, `tests/contract.rs`,
  `tests/parity/gates.tsv`, `scripts/lib/gate-parity.sh`, `scripts/test-check-parity.sh`,
  `scripts/check-parity.sh`, `README.md`, `docs/ARCHITECTURE.md`,
  `tests/overview.rs`, `tests/overview.unnamed`, `docs/SPECIFICATION.md`,
  `scripts/lib/sensor-parity.sh`, `tests/parity/sensors.tsv`,
  `docs/backlog/accepted-gate-adrs-carry-stale-text.md`
- `docs/adr/API-gate-reads-closed-runner-forms.md`: clause 4;
  `docs/adr/OPS-nuc-version-by-change.md`: clause 2; `docs/adr/NUC-documents-are-fixed.md`: clauses
  2 and 4
- The candidate lines in `.scratch/prep/v013/blobs-v012.3-v013.2.txt`, where it still exists, and
  the template's tags in the parity cache otherwise
- The golden path: the lines of v0.12.3 in `src/gate.blobs`
- The seam: the gate's table test, the contract tests, the gate scenarios

## Blocked by

- docs/plan/nuc-v0-13/12-variants-and-gate-scenarios-of-v0-13.md
- docs/plan/nuc-v0-13/13-gate-passes-the-fixups-check.md
- docs/plan/nuc-v0-13/14-budget-check.md
- docs/plan/nuc-v0-13/15-boundary-check.md
- docs/plan/nuc-v0-13/16-github-adapter-check.md
- docs/plan/nuc-v0-13/17-work-measures-and-release-notes.md
- docs/plan/nuc-v0-13/18-rule-load-sensor.md
- docs/plan/nuc-v0-13/19-hook-refuses-fixups.md
- docs/plan/nuc-v0-13/20-measure-by-message-branch.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, the blob list is on the
fail-closed path of the gate, and the specification is the maintainer's to land. The stop: where a
blob line has no port behind it, the session leaves the line out, names the script here, and hands
off.

After this ticket API-sensors-ported-while-git-only has its parity too, rule load's included, so
the maintainer may accept it as well. The change that accepts it moves the citations of
API-sensor-cores-ask-the-shell by the same map.

After this ticket every clause of API-gate-reads-closed-runner-forms has its code and its tests:
the reading of ticket 01, the fixups pass of ticket 13, the scripts run by bash of tickets 18 and
21. The maintainer may accept it then. The change that accepts it moves the citations of
API-gate-runs-check-all-list by the map of `propose-adr` section 5. It also trims the entry
`accepted-gate-adrs-carry-stale-text` of the point on that ADR's *Context*, which the successor
no longer carries; the points on SEC-gate-runs-declared-commands and API-hook-contract-runs-gate
stay.
