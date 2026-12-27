# API-rule-comments-width: The rule `comments/width` holds a comment line of code to the width of Markdown prose, where `nuc.toml` turns it on

- **Status:** ⚪ superseded by API-rule-comments-width-leaves-vendored
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the rule `comments/width`, the files and lines it reads, its reasons, and its entry in the list `nuc` carries for template release v0.15.0

## Context

`docs/prose-width` holds a line of Markdown prose to 100 columns, so that a diff shows the sentence
that changed. Nothing holds a comment line of code to it. rustfmt on stable and Prettier leave a
comment as written, and nothing formats the comments of shell, YAML, or TOML. So only review sees a
comment that runs past. A derived project keeps a check of its own for it, about 250 lines with its
self-test (nuc-tools#225). This repository keeps one too, `scripts/check-comment-width.sh`.

The template ships no such check, at v0.14.5 or later, so the rule changes no check of a template
release. A rule turns on only where `nuc.toml` lists it, so an update of `nuc` turns nothing on
(API-toml-rules-and-hooks §2). Q-6 asks that a green project stay green when `nuc` updates. The
maintainer decided on 2026-12-26 that the rule is off until a project names it.

The list `nuc` carries for a release holds every rule `nuc check` runs at that release in exactly
one entry (API-gate-runs-runner-lists §13). An entry of rules that `nuc.toml` leaves off whole is
shown as skipped.

## Decision

We will have a rule `comments/width` that fails a comment line of code longer than the width of
`docs/prose-width`, where `nuc.toml` turns it on.

1. **Off by default.** The rule runs only where the `rules` of `nuc.toml` name it. It decides a tree
   of every release `nuc` decides, from v0.14.2 on.
2. **The width.** A comment line is at most 100 columns, the width of `docs/prose-width`. Columns
   are characters, not bytes. A line that is no valid UTF-8 is not decided, as `docs/prose-width`
   does not decide it.
3. **The files.** The rule reads the files git lists, tracked or new and not ignored. It leaves out
   a file the attribute `linguist-generated` marks, and a pinned file of `nuc.blobs`.
4. **The `//` family.** The files ending in `.rs`, `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`, and
   `.jsonc`, and `devcontainer.json`. A comment line is one whose first characters after its
   indentation are `//`, `///` and `//!` among them, or a line inside a `/* … */` block.
5. **The `#` family.** The files ending in `.sh`, `.yml`, `.yaml`, and `.toml`, a file named
   `Dockerfile` or `CODEOWNERS`, and the files under `.githooks/`. A comment line is one whose first
   character after its indentation is `#`. A shebang on line 1 is no comment line.
6. **What passes.**
   - A line that cannot break, such as a URL on a line of its own. Its text after the comment
     marker holds no space outside its Markdown links.
   - The `# Inputs:` line of a self-test, at any width, since `nuc gate` reads its paths from that
     one line.
   - A comment after code on the same line. That line's width is the formatter's.
7. **The finding.** A comment line over the width is a finding at `file:line`, with the reason
   `wide`. It names the columns.
8. **The gate.** The list `nuc` carries for v0.15.0 gains an entry of its own, `Comment line
   width`, that runs the rule. Where `nuc.toml` leaves the rule off, the entry is shown as skipped.

**Out of scope:**

- the width of a line of code, which the formatters decide;
- a comment of another language or file kind;
- what a project's own check of the width decides.

## Latitude

- Whether a project turns the rule on. It needs no ADR of the project's own.

## Alternatives considered

- **On in the list of v0.15.0 for every tree.** Every project would be held, but one with a long
  comment turns red when `nuc` updates, against Q-6.
- **The rule in the entry `Documentation consistency`.** No new label, but that entry's line would
  name the rule as off on every tree that leaves it off, and the width of code is no
  documentation.
- **The width of its own, set in `nuc.toml`.** Flexible, but a key of the file for one rule, and two
  widths where the project has one.
- **A comment after code counted too.** It would catch more, but the formatter decides that line,
  and a rewrap of the comment would mean a rewrap of the code.
- **Bytes as columns.** Simpler, but an em dash or an umlaut would count two or three times.

## Sources / Prior art

- nuc-tools#225, and the description of the derived project's check.
- This repository's `scripts/check-comment-width.sh`: the `//` and `#` families of `.rs`, `.sh`,
  `.yml`, and `.yaml`, the line that cannot break, the `# Inputs:` line, and characters as columns.
- rustfmt, `wrap_comments`, unstable and off on stable —
  <https://rust-lang.github.io/rustfmt/?search=wrap_comments>.
- Prettier, *Rationale*, *Comments* — <https://prettier.io/docs/rationale#comments>: comments are
  left as written.

## Consequences

- Positive: a project drops its own check and its self-test, and one rule holds comments in every
  language the template uses.
- Negative: the rule reads every file git lists. It is one of the slower rules on a large tree.
- Negative: the list of v0.15.0 shows one more line, skipped on a tree that leaves the rule off.
- Follow-ups: whether a later template release ships the rule turned on.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-rule-comments-width`:

- a `///` line of 101 characters fails, and one of 100 characters with an em dash passes;
- a `#` line of 101 columns fails in each file of the `#` family, and a line inside a `/* … */`
  block fails;
- a shebang, a line that cannot break, an `# Inputs:` line, a comment after code, a file marked
  `linguist-generated`, and a pinned file pass;
- a tree whose `nuc.toml` does not name the rule is not read by it.

`tests/contract.rule-ids` lists `comments/width`, and `tests/contract.rule-keys` lists
`comments/width:wide`.
