# Ticket: The rule `comments/width`

## What to build

A rule `comments/width` (#225). It fails a comment line of code longer than the width
`docs/prose-width` uses, in the scope its ADR decides:

- the files: those git lists, tracked or new and not ignored, with `linguist-generated` files and
  the pinned files of `nuc.blobs` exempt;
- the `//` family: `.rs`, `.ts`, `.js` and their kin, and JSON with comments. Lines starting
  with `//`, `///`, or `//!` after indentation count, and so do the lines of a `/* … */` block;
- the `#` family: `.sh`, `.yml`, `.yaml`, `.toml`, `Dockerfile`, `CODEOWNERS`, and the files
  under `.githooks/`. A line starting with `#` after indentation counts, but not a shebang;
- what passes: a line that cannot break, the `# Inputs:` line of a self-test, and a comment after
  code on its line;
- the measure: columns are characters.

`nuc explain comments/width` gives the reason. The rule is off until `nuc.toml` names it in
`rules`. The list of v0.15.0 gains the entry `Comment line width`, skipped where the rule is off.

## Acceptance criteria

- [ ] Given a `.rs` file with a `///` line of 101 characters, when `nuc check` runs, then it
      fails with `comments/width` at `file:line`.
- [ ] Given the same line of 100 characters with an em dash, when it runs, then it passes:
      characters, not bytes.
- [ ] Given a `#` line of 101 columns in each of the `#` family, a line in a `/* … */` block, a
      shebang, a line of one word, an `# Inputs:` line, a comment after code, a
      `linguist-generated` file, and a pinned file, when it runs, then each long comment line
      fails and each exempt line passes.
- [ ] Given `--format json` and `--format sarif`, when it runs, then the findings match the text
      (G-7).
- [ ] Given the rule, when `tests/contract.rs` runs, then its ID and its reason keys are listed
      in `tests/contract.rule-ids` and `tests/contract.rule-keys`.

## Read first

- Touches: `src/rules/` (a new module beside `docs_prose_width.rs`), `src/rules/mod.rs`,
  `src/catalogue.rs`, `src/gate/lists.rs` if the list holds it, `tests/contract.rule-ids`
- API-rule-comments-width; `scripts/check-comment-width.sh`, the reference of this repository
- The golden path: `docs/prose-width`, its exemptions of words that cannot break
- The seam: the rule's unit tests, and `tests/contract.rs`

## Blocked by

- docs/plan/nuc-0-14-0/01-the-adrs-of-0-14-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The pushes on feat/nuc-0-14-0
are free under the standing approval of 2026-12-26; the merge is the human's. The stop: two red runs
of the gate on one cause.
