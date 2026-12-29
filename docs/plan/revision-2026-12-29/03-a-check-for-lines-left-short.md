# Ticket: A check for a line left short in the middle of a paragraph or a comment

## What to build

A check that reads the lines a change adds in Markdown prose and in comment blocks, and names each
line that ends before a word that would fit on it: the next line continues the same paragraph or
comment, and its first word fits within the width `docs/prose-width` and `comments/width` hold.
List items, headings, table rows, fenced blocks, a line that ends a sentence before a link on its
own line, and a line ending in a hard break are no such line.

The take-up of v0.18.0 (#283) left some fifteen such lines in `README.md`, `CONTRIBUTING.md`,
`src/`, and accepted ADRs (ticket 02, ticket 08). By the implementer's account, a script split the
lines the longer identifier pushed past the width by line numbers from before its own inserts.
Neither review round of #283 named them, and both width rules bound only the longest line, so
nothing saw them. The next take-up whose map lengthens an identifier, and every normalization,
rewrites lines the same way.

An ADR is due before the code: whether this is a sensor of this repository's own, declared in
`nuc.toml` as the unrun lines sensor is (OPS-unrun-lines-sensor-in-toml), or a rule of `nuc` that
a template release turns on (Q-6), and whether it reports or fails. Draft it with the human through
`propose-adr`.

## Acceptance criteria

- [ ] Given a change that adds a comment line `//! pins the` followed by `//! four others alone
      (…)`, when the check runs, then it names the file and the line.
- [ ] Given a change that adds a paragraph wrapped to the width, a list, a table, or a fenced
      block, when the check runs, then it names nothing.
- [ ] Given the lines of `main` the change did not add, when the check runs, then it names none of
      them.

## Read first

- Touches: `src/rules/docs_prose_width.rs`, `src/rules/comments_width.rs`, `nuc.toml`, or a script
  under `scripts/`, as the ADR decides
- ADRs: API-comment-width-rules-per-kind, OPS-unrun-lines-sensor-in-toml,
  NUC-checks-run-by-nuc §4 (a sensor fails nothing).

## Blocked by

- None (can start immediately); its ADR comes first.

## Mode

with the human: the ADR is the human's to accept.
