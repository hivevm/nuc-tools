# Ticket: `nuc check` ports the boundary check of v0.13.1

## What to build

The template's boundary check of v0.13.1 holds the core scripts apart from the host. `nuc check`
ports it as the rule `boundary/core`, from v0.13.1 on, with the bash's reasons:

- `cli`: a code line calls `gh`, as the header of the check describes the forms: at the start of
  a line or after `;`, `&`, `|`, `(`, `$(`, or a backtick, past the words and assignments it
  names; as the default of a variable; or assigned to a variable;
- `adapter`: a code line names `.github/`.

It reads each `scripts/*.sh` but the self-tests, each file of `scripts/lib/` and `.githooks/`, and
each script `*.sh` under `.agents/skills/` but the self-tests. It reads no comment line and no
trailing comment, and it reads quotes as code, as the bash does, its two known gaps included.
The message of `cli` changes its wording at v0.13.2 alone; the row gives the reason.

The port brings the copy of `check-boundary.txt` at v0.13.2, the row in
`tests/parity/releases.tsv`, a variant on the trees of v0.13.1 and v0.13.2, the check in the bash
checks the harness runs where the tree has it, the rule ID, the keys, and `nuc explain`. The
gate's table names the rule in ticket 21.

## Acceptance criteria

- [ ] Given the template's trees of v0.13.1 and v0.13.2 with the rule on, when `nuc check` runs,
  then it reports nothing, as the bash does.
- [ ] Given each form of a call of `gh` that the table names, when `nuc check` runs on v0.13.1,
  then it reports `[boundary/core:cli]` at the file and line the bash names.
- [ ] Given `ghost`, `gh-pages`, a comment line, and a trailing comment that holds `gh`, when
  `nuc check` runs, then it reports none of them.
- [ ] Given `.github/` named in a core script and in a self-test, when `nuc check` runs, then it
  reports the core script alone with `[boundary/core:adapter]`.
- [ ] Given a tree of v0.13.0, when `nuc check` runs, then the rule reports nothing.
- [ ] Given the copy of `check-boundary.txt`, when `tests/tables.rs` runs, then every case agrees
  or is listed with its reason; given the variant, the parity harness agrees.

## Read first

- Touches: `src/rules/boundary_core.rs` (new), `src/rules/mod.rs`, `src/shell/mod.rs`,
  `tests/tables/`, `tests/tables.blobs`, `tests/tables.rs`, `tests/tables.cases`,
  `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`, `tests/parity/variants.tsv`,
  `scripts/check-parity.sh`, `tests/contract.rule-ids`, `tests/contract.rule-keys`
- `docs/adr/ARCH-rules-git-gate-runs-bash.md`: *Decision*, clause 3, on reading a script's text;
  `docs/adr/API-releases-decided-from-v0-11.md`: clause 6
- `docs/CONVENTIONS.md`: *A port copies the bash, quirks included*
- The template's `scripts/check-boundary.sh` and its table at v0.13.1 and v0.13.2, the regular
  expressions `cli_re`, `default_re`, and `assign_re`
- The seam: the rule's unit tests, `tests/tables.rs`, the parity harness

## Blocked by

- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the rule parses scripts
by regular expressions. The stop: where the extended regular expressions of the bash match a
line otherwise than the port, the session lists the line here and hands off.
