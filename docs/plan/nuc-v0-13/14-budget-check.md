# Ticket: `nuc check` ports the budget check of v0.13.1

## What to build

The template's budget check of v0.13.1 compares the words of each item of the rule text with its
line in `scripts/budget.txt`. `nuc check` ports it as two rules, each from v0.13.1 on, each with
the bash's keys:

- **`budget/list`**: `absent` where the list is missing, `malformed` for a line that is no
  `<count> <item>`, and, in the template where `TEMPLATE-SETUP.md` exists, `gone` for a line that
  names no item and `missing` for an item without a line;
- **`budget/size`**: `over` and `under` where a count differs from its line.

The items are `AGENTS.md`, each skill under `.agents/skills/` with all its Markdown files
together, and the *Decision* and *Enforcement* of each `NUC-` ADR without their headings, read as
`adr_section` of `scripts/lib/adr.sh` reads a section. A word is what `wc -w` counts in the C
locale the harness runs. A derived project compares only the items it has with their lines.

The port brings:

- the copy of `check-budget.txt` at v0.13.2 with its steps in `tests/tables.rs`;
- the row `budget/list` and `budget/size` in `tests/parity/releases.tsv`, at v0.13.1;
- a variant on the trees of v0.13.1 and v0.13.2 that raises an item over its line;
- the budget check in the bash checks the harness runs, where the tree has it;
- the rule IDs, the keys, and `nuc explain`.

The gate's table names the rules in ticket 21.

## Acceptance criteria

- [ ] Given the template's trees of v0.13.1 and v0.13.2 with both rules on, when `nuc check` runs,
  then it reports nothing, as the bash does.
- [ ] Given an item over its line, and one under, when `nuc check` runs on v0.13.1, then it reports
  `[budget/size:over]` and `[budget/size:under]` with the counts the bash names.
- [ ] Given a tree of v0.13.0 with a list that disagrees, when `nuc check` runs, then the rules
  report nothing, since that release has no such check.
- [ ] Given a derived tree without `TEMPLATE-SETUP.md` and a line that names no item, when
  `nuc check` runs, then it reports nothing for that line; in the template it reports `gone`.
- [ ] Given a text whose whitespace `wc -w` counts otherwise than Rust's `split_whitespace`, such as
  a no-break space, when the rule counts it, then it counts as the bash in the harness counts, or
  refuses as `docs/CONVENTIONS.md` asks where the bash's count depends on more than the bytes.
- [ ] Given the copy of `check-budget.txt`, when `tests/tables.rs` runs, then every case agrees or
  is listed with its reason.
- [ ] Given the variant, when `scripts/check-parity.sh` runs, then the bash and `nuc` agree.

## Read first

- Touches: `src/rules/budget_list.rs` (new), `src/rules/budget_size.rs` (new), `src/rules/mod.rs`,
  `src/adr.rs`, `src/shell/mod.rs`, `tests/tables/`, `tests/tables.blobs`, `tests/tables.rs`,
  `tests/tables.cases`, `tests/parity/releases.tsv`, `tests/parity/normalize.tsv`,
  `tests/parity/variants.tsv`, `scripts/check-parity.sh`, `tests/contract.rule-ids`,
  `tests/contract.rule-keys`
- `docs/adr/ARCH-rules-git-gate-runs-bash.md`: *Decision*;
  `docs/adr/API-releases-decided-from-v0-11.md`: clauses 2 and 6;
  `docs/adr/TEST-template-tables-alone.md`: clause 1
- `docs/CONVENTIONS.md`: *A port copies the bash, quirks included*
- The template's `scripts/check-budget.sh`, `scripts/budget.txt`, and the table at v0.13.1
- The golden path: a rule from a later release, such as `hooks/pin`
- The seam: the rules' unit tests, `tests/tables.rs`, the parity harness

## Blocked by

- docs/plan/nuc-v0-13/11-corpus-pins-v0-13.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the rules parse Markdown
and ADR files. The stop: where `wc -w` counts a byte sequence of the template's text otherwise
than the port can tell from the bytes, the session writes the sequence here and hands off.
