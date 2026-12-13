# Ticket: Tracer — `nuc` refuses a tree before v0.11.0, and the parity corpus starts there

## What to build

The floor end to end, before any branch of an old release is removed. `nuc check`, `nuc sense`, and
`nuc branch` refuse every tree whose README names a release before v0.11.0, exit 2, whichever rules
are turned on, with the refusal they give today naming v0.11.0 as the earliest. A tree of v0.11.0 is
decided as today. The parity harness refuses a corpus entry before v0.11.0, and the corpus, its
variants, and its tables hold only trees of v0.11.0 and later. The branches of the rules, sensors,
and hooks for earlier releases stay in the code, unreached, until tickets 03 to 07 remove them.

- **The floor:** the release table of the rules starts at v0.11.0, standing for the behaviour of
  v0.10.0, followed by v0.12.0. The earliest release of the shell's refusal is its first entry. A
  sensor or a branch command whose own start is earlier refuses below v0.11.0, and `nuc branch
  ready` keeps v0.11.0. A tree without a release line, with `docs/template-release` on, gets the
  findings each rule reports on every release from v0.11.0 on.
- **The hooks stay as they are:** `nuc hook` maps a release today by the first entry of that table.
  The hook's shell module gets a constant of its own, v0.5.0, and maps by it, so that the hooks keep
  deciding a release before v0.5.0 as v0.5.0 and every later one as itself. The hook contract in
  force still answers by v0.9.0. Ticket 07 moves the hooks to v0.11.0.
- **The corpus:** the entries `nuc` (v0.5.0), `nuc-v0-6-0`, `nuc-v0-6-1`, `nuc-v0-6-2`,
  `nuc-v0-7-0`, `nuc-v0-8-0`, `nuc-v0-8-1`, `nuc-v0-9-0`, `nuc-v0-9-1`, `nuc-v0-10-0`, and
  `nuc-tools` (v0.7.0) go. `nuc-v0-11-0`, `nuc-v0-11-1`, `nuc-v0-12-0`, `nuc-tools-v0-11-0`, and
  `nuc-tools-v0-12-0` stay. `nectar`, `ocelli`, and `opamp-fleet` stand at commits of v0.11.x
  already, moved by ticket 08.
- **The variants:** the rows that name only trees that go are deleted or rewritten. Those for the
  numbered record (`adr-*` on `docs/adr/0001-…`, `adr-numbering-*`, `inherited-adrs-undecided`,
  `no-draft-on-main-draft`, the `coverage-*` and `citations-*` rows on numbered files) go or are
  rewritten for a tree that stays where their rule has no other variant. `project-layout-missing`
  and `project-layout-missing-guide` name only trees that go, so `docs/project-layout` gets a
  variant on a tree that stays. Every other row loses the names of the trees that go.
- **The tables:** the rows of `normalize.tsv` for `docs/adr-numbering`, `docs/inherited-adrs`, and
  `docs/no-draft-on-main` go, so that the harness no longer counts them as ported rules it compares;
  the IDs stay known to `nuc`. The header of `take-ups.tsv` no longer says that the derived
  repositories of the corpus are on v0.6.1. The changed-release field of `releases.tsv` keeps the
  releases from v0.11.0 on and names v0.11.0 as the earliest pinned one; reasons for earlier
  releases go. The reasons of the decided cases of `tests/tables.cases` say that `nuc` refuses the
  tree.
- **The harness:** `FLOOR` becomes v0.11.0, and the earliest release of the claim and drop scripts
  in the branch parity becomes v0.11.0. The self-test's floor cases refuse v0.10.0 and compare
  v0.11.0; its fixtures that name v0.5.0 as a decided release name v0.11.0.
- **The record:** the human accepts TEST-parity-corpus-from-v0-11 in this change, or before it. The
  change moves the citations of TEST-parity-harness, by the steps of section 5 of the `propose-adr`
  skill. API-releases-decided-from-v0-11 stays proposed until ticket 07, when the hooks fulfil its
  clause 11; the work here implements it while proposed.
- **The overview:** `docs/ARCHITECTURE.md` names the new floor where it names v0.5.0 for the corpus.

## Acceptance criteria

- [ ] Given a fixture whose README names v0.10.0, when `nuc check` runs with a rule that reads the
  release turned on, and again with only rules that do not read it, then each run exits 2 naming
  v0.11.0 as the earliest release.
- [ ] Given the same fixture, when `nuc sense binding-adrs` and `nuc branch drop` run, then each
  exits 2 with its key `:release`.
- [ ] Given a fixture whose README names v0.11.0, when `nuc check` runs, then it decides the tree as
  before this change.
- [ ] Given a fixture whose README names v0.8.1, and one whose README names v0.4.0, when `nuc
  hook pre-commit` runs on a commit off `main` that concludes no merge, then it answers as before
  this change: 0 on both, with the draft notice in the wording of the release it decides as.
- [ ] Given a corpus entry whose tree names v0.10.0, when the parity self-test runs it, then the
  harness refuses it; one naming v0.11.0 is compared.
- [ ] Given the trimmed corpus, when `scripts/check-parity.sh` runs, then it passes, every ported
  rule has a variant on a tree that stays, and the hook scenarios still compare a tree.
- [ ] Given the parity time of the last green run before this change, when the hand-off is
  written, then it states the time of a run after it on the same machine.

## Read first

- Touches: `src/rules/mod.rs`, `src/shell/mod.rs`, `src/shell/hook.rs`, `src/sense.rs`,
  `src/branch.rs`, `tests/hooks.rs`, `tests/parity/take-ups.tsv`,
  `tests/check.rs`, `tests/contract.rs`, `tests/releases.rs`, `tests/parity/corpus.toml`,
  `tests/parity/variants.tsv`, `tests/parity/normalize.tsv`, `tests/parity/releases.tsv`,
  `tests/tables.cases`, `scripts/check-parity.sh`, `scripts/test-check-parity.sh`,
  `scripts/lib/branch-parity.sh`, `docs/ARCHITECTURE.md`
- `docs/adr/TEST-parity-corpus-from-v0-11.md`, `docs/adr/API-releases-decided-from-v0-11.md`:
  header, *Decision*, *Enforcement*
- `docs/ARCHITECTURE.md`: the paragraph on the parity harness
- The golden path: the move of the corpus to v0.12.0, which added `nuc-v0-12-0` and
  `nuc-tools-v0-12-0` with their variants
- The seams: the contract tests of the refusal in `tests/contract.rs` and `tests/check.rs`; the
  floor cases of `scripts/test-check-parity.sh`

## Blocked by

- docs/plan/release-floor/01-specification-names-the-floor.md
- docs/plan/release-floor/08-derived-pins-at-their-main.md

## Mode

with the human: the acceptance of an ADR and the gate's floor are the human's, and
DEV-one-agent-one-ticket allows no unattended work. The stop: when a ported rule keeps no variant
that makes it fire on a tree that stays, or the trimmed corpus shows a difference no edit of this
ticket explains, the session writes here what it found and hands off. It does not change a rule to
make a tree agree.
