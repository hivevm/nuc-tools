# API-rule-comments-width-leaves-vendored: The rule `comments/width` holds a comment line of code to the width of Markdown prose, where `nuc.toml` turns it on, and leaves out a file marked generated or vendored

- **Status:** ⚪ superseded by API-comment-width-rules-per-kind
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the rule `comments/width`, the files and lines it reads, the attributes by which it leaves a file out, its reasons, its `nuc explain` text, and its entry in the list `nuc` carries
- **Supersedes:** [API-rule-comments-width](API-rule-comments-width.md)

## Context

This ADR carries the decision of API-rule-comments-width over word for word, with three changes:

- **The vendored file.** Clause 3 leaves out a file the attribute `linguist-vendored` marks, beside
  one marked `linguist-generated`.
- **The floor.** Clause 1 named v0.14.2 as the first release the rule decides. `nuc` decides the
  template releases from v0.16.0 on (API-releases-from-v0-16-0 §1), so clause 1 names the releases
  `nuc` decides.
- **The list.** Clause 8 named the list of v0.15.0. `nuc` carries the list of v0.16.0, as
  API-gate-runs-the-carried-list decides, and the entry stands in it.

A derived project keeps a copy of an upstream crate under `vendor/`, patched in three changes that
an ADR of the project names (hivevm/nuc-tools#250). With `comments/width` on, 69 comment lines of
that copy run past column 100. The rule left out only a file marked `linguist-generated` and a
pinned file, so the project marked the copy `linguist-generated`. That mark claims what is not
true. The copy is upstream's source, not generated, and its patches are the project's. It also
silences `docs/prose-width` and `docs/adr-refs` on the marked files. GitHub folds a generated file
in a diff, so the review of a change to a patch sees less.

GitHub's Linguist defines `linguist-vendored` for third-party code: it leaves such a file out of the
language statistics and does not fold it in a diff. A project that keeps a copy of upstream's code
marks it so already, or can, without a claim that is false. The width of upstream's comments is
upstream's, as the width of a generated file is its generator's. The maintainer chose on
2026-12-27 to take #250 up in `nuc` 0.16.0. Every other rule keeps reading such a file.

The rest of this section is the context of API-rule-comments-width, as it stood.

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
one entry. An entry of rules that `nuc.toml` leaves off whole is shown as skipped.

## Decision

We will have a rule `comments/width` that fails a comment line of code longer than the width of
`docs/prose-width`, where `nuc.toml` turns it on. It leaves out a file marked generated or vendored.

1. **Off by default.** The rule runs only where the `rules` of `nuc.toml` name it. It decides a tree
   of every release `nuc` decides.
2. **The width.** A comment line is at most 100 columns, the width of `docs/prose-width`. Columns
   are characters, not bytes. A line that is no valid UTF-8 is not decided, as `docs/prose-width`
   does not decide it.
3. **The files.** The rule reads the files git lists, tracked or new and not ignored. It leaves out
   a file the attribute `linguist-generated` marks, a file the attribute `linguist-vendored` marks,
   and a pinned file of `nuc.blobs`.
   - An attribute marks a file where git reads it for that file as `set` or `true`. An attribute
     unset, set to `false`, or unspecified marks nothing.
   - `linguist-vendored` leaves a file out of this rule alone. Every other rule reads such a file
     as it reads any other.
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
   `wide`. It names the columns. The rule's `nuc explain` text names both attributes.
8. **The gate.** The list `nuc` carries holds an entry of its own, `Comment line width`, that runs
   the rule. Where `nuc.toml` leaves the rule off, the entry is shown as skipped.

**Out of scope:**

- the width of a line of code, which the formatters decide;
- a comment of another language or file kind;
- what a project's own check of the width decides;
- whether another rule leaves out a vendored file. Each rule that would needs an ADR of its own.

## Latitude

- Whether a project turns the rule on. It needs no ADR of the project's own.
- Which files a project marks `linguist-vendored`.

## Alternatives considered

- **`linguist-generated` alone, as API-rule-comments-width left out** — no new attribute. A project
  with a vendored copy marks it generated, which is untrue, silences the docs rules on it, and folds
  it in a diff.
- **`linguist-vendored` left out by every rule that leaves out a generated file** — one meaning for
  both attributes. But a vendored file is source a project ships, and a link in it or its citation
  of an ADR still counts. The finding of #250 is about the width of upstream's comments alone.
- **A key of `nuc.toml` that lists the paths the rule leaves out** — the fallback #250 names. A
  second list of paths beside `.gitattributes`, which a project keeps already, and one more key of
  the file for one rule.
- **`vendor/` left out by its name** — no attribute to set. But a name is a convention of some
  ecosystems only, and a project's own directory of that name would be left out unasked.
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

- hivevm/nuc-tools#250, the finding of a derived project with a vendored crate.
- GitHub Linguist, *Overrides*, `linguist-vendored` and `linguist-generated` —
  <https://github.com/github-linguist/linguist/blob/main/docs/overrides.md>.
- git, *gitattributes*, the states of an attribute, and *git-check-attr*.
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
- Positive: a project with a copy of upstream's code turns the rule on without a false mark, and
  its docs rules and its diffs keep the copy in view.
- Negative: the rule reads every file git lists. It is one of the slower rules on a large tree, and
  it now reads a second attribute.
- Negative: a file marked vendored by mistake is left out of the width silently.
- Neutral: the list of v0.16.0 shows the entry, skipped on a tree that leaves the rule off.
- Follow-ups: whether a later template release ships the rule turned on.

## Enforcement

The unit tests of the rule cite this ADR with `Verifies: API-rule-comments-width-leaves-vendored`:

- a `///` line of 101 characters fails, and one of 100 characters with an em dash passes;
- a `#` line of 101 columns fails in each file of the `#` family, and a line inside a `/* … */`
  block fails;
- a shebang, a line that cannot break, an `# Inputs:` line, a comment after code, a file marked
  `linguist-generated`, a file marked `linguist-vendored`, and a pinned file pass;
- a file marked `-linguist-vendored` or `linguist-vendored=false` with a wide comment fails;
- a tree whose `nuc.toml` does not name the rule is not read by it.

A test of `docs/prose-width` holds that a file marked `linguist-vendored` alone is still read by it.

`tests/contract.rule-ids` lists `comments/width`, and `tests/contract.rule-keys` lists
`comments/width:wide`.
