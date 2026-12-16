# Ticket: `nuc check` ports the check of the GitHub adapter of v0.13.1

## What to build

The template's `scripts/host/github/check-github.sh` of v0.13.1 holds the rules that read the
files GitHub reads under `.github/`. They stood in the documentation check, which ticket 04 makes
leave them. `nuc check` ports them as three rules, each from v0.13.1 on, each with the bash's keys:

- **`github/check-lists`**: every job of a workflow calls the runner on a one-line
  `run: bash scripts/check-all.sh` step and runs no other script itself. The required checks of
  `CONTRIBUTING.md` name the jobs of `checks.yml`. A workflow the runner names on `# Not a gate:` is
  exempt, while each script it runs must be one the runner runs. Reasons: `absent`, `direct`,
  `gate`, `inline`, `jobless`, `matrix`, `nomatrix`, `nonworkflow`, `ungated`, `unnamed`,
  `unreported`, and `unrun`.
- **`github/template-identity`**: once `TEMPLATE-SETUP.md` is gone, `.github/CODEOWNERS` has an
  active rule and no TODO, and the issue template of template findings is gone. Reasons:
  `codeowners`, `finding`, and `instruction`.
- **`github/opens-no-issue`**: while `TEMPLATE-SETUP.md` exists, no text file under `.github/`
  opens an issue on its own, in the forms of `scripts/lib/issue.sh`.

Much of the reading exists in the rules of the documentation check, for releases before v0.13.1.
The port moves or shares it, and each rule reads only the release from which it exists.

The port brings the copy of `check-github.txt` from `scripts/host/github/fixtures/`, with a line in
`tests/tables.blobs` that names its path under the host. It brings the rows of
`tests/parity/releases.tsv`, a variant per rule on the trees of v0.13.1 and v0.13.2, the check in
the bash checks the harness runs where the tree has it, the rule IDs, the keys, and `nuc explain`.
The gate's table names the rules in ticket 21.

## Acceptance criteria

- [ ] Given the template's trees of v0.13.1 and v0.13.2 with the three rules on, when `nuc check`
  runs, then it reports nothing, as the bash does.
- [ ] Given a job that runs a script beside the runner, a job that does not call it, and a matrix
  job named by its bare name in `CONTRIBUTING.md`, when `nuc check` runs on v0.13.1, then it
  reports `direct`, `inline`, and `matrix` as the bash does.
- [ ] Given a set-up tree with a TODO in `.github/CODEOWNERS`, when `nuc check` runs on v0.13.1,
  then it reports `[github/template-identity:codeowners]`.
- [ ] Given an issue-opener form in a workflow of the template, when `nuc check` runs on v0.13.1,
  then it reports it under `github/opens-no-issue`, and `docs/opens-no-issue` does not.
- [ ] Given a tree of v0.13.0, when `nuc check` runs, then the three rules report nothing.
- [ ] Given the copy of `check-github.txt`, when `tests/tables.rs` runs, then every case agrees or
  is listed with its reason; given each variant, the parity harness agrees.

## Read first

- Touches: `src/rules/github_check_lists.rs` (new), `src/rules/github_template_identity.rs` (new),
  `src/rules/github_opens_no_issue.rs` (new), `src/rules/docs_check_lists.rs`,
  `src/rules/docs_template_identity.rs`, `src/rules/docs_opens_no_issue.rs`, `src/rules/mod.rs`,
  `src/shell/mod.rs`, `tests/tables/`, `tests/tables.blobs`, `tests/tables.rs`,
  `tests/tables.cases`, `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`,
  `tests/parity/variants.tsv`, `scripts/check-parity.sh`, `tests/contract.rule-ids`,
  `tests/contract.rule-keys`
- `docs/adr/API-releases-decided-from-v0-11.md`: clauses 2 and 6;
  `docs/adr/TEST-template-tables-alone.md`: clauses 1 and 2
- The template's `scripts/host/github/check-github.sh`, `scripts/lib/issue.sh`, and the table at
  v0.13.1; its `scripts/check-docs.sh` at v0.12.3 for the reading that moved
- The golden path: ticket 04's change of the same rules
- The seam: the rules' unit tests, `tests/tables.rs`, the parity harness

## Blocked by

- docs/plan/nuc-v0-13/04-docs-rules-leave-the-host-adapter.md
- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the rules parse workflows
and Markdown. The stop: where the three rules do not fit one session, the session lands
`github/check-lists`, writes the other two as a ticket of their own under this spec, and hands
off.
