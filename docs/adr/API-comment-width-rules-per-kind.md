# API-comment-width-rules-per-kind: The rule `comments/width` holds a comment line of code to the width of Markdown prose, `comments/python` and `comments/proto` the comments of Python and proto, and `workflows/width` every line of a workflow, each where `nuc.toml` turns it on, and each leaves out a file marked generated or vendored

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the rules `comments/width`, `comments/python`, `comments/proto`, and `workflows/width`, the files and lines they read, the attributes by which they leave a file out, their reasons, their `nuc explain` texts, and their entry in the list `nuc` carries
- **Supersedes:** [API-rule-comments-width-leaves-vendored](API-rule-comments-width-leaves-vendored.md)

## Context

This ADR carries the decision of API-rule-comments-width-leaves-vendored over word for word, with
three new rules. `comments/width` itself is unchanged. Clauses 9 to 12 are new, clause 8 runs
the new rules from the same entry, and clause 2 names the lines of each rule. The Enforcement gains
a case of each rule.

hivevm/nuc-tools#251 asks for the width of three more kinds of line:

- the `#` comments and the docstrings of Python, which `comments/width` does not read;
- the `//` and `/* */` comments of proto files;
- every line of a workflow under `.github/workflows/`, not its comments alone. A long `run:` line
  or expression is as hard to review in a diff as a long comment.

Each kind is a rule of its own, so that a project turns on the kinds it has. A new rule ships off
(Q-6). The maintainer decided on 2026-12-28 that each stays off until `nuc.toml` names it. Each runs
from the entry `Comment line width`, which is skipped while `nuc.toml` leaves all its rules off, as
API-rules-read-the-carried-list §3 has it for an entry whose rules are off. The width, the line
that cannot break, and the files left out are those of `comments/width`.

The rest of this section is the context of API-rule-comments-width-leaves-vendored, as it stood.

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

We will have four rules hold a line to the width of `docs/prose-width`, each where `nuc.toml` turns
it on. `comments/width` holds a comment line of code, `comments/python` and `comments/proto` those
of Python and proto, and `workflows/width` every line of a workflow. Each leaves out a file marked
generated or vendored.

1. **Off by default.** The rule runs only where the `rules` of `nuc.toml` name it. It decides a tree
   of every release `nuc` decides.
2. **The width.** A line a rule holds is at most 100 columns, the width of `docs/prose-width`. The
   comment rules hold their comment lines, and `workflows/width` every line. Columns are
   characters, not bytes. A line that is no valid UTF-8 is not decided, as `docs/prose-width`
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
   the rule, and the rules of clauses 9 to 11. It runs each of them that `nuc.toml` turns on. Where
   `nuc.toml` leaves all four off, the entry is shown as skipped.
9. **`comments/python`.** Off by default, as clause 1 says for `comments/width`. It reads the files
   ending in `.py`, by clauses 2, 3, 6, and 7, under its own rule ID.
   - A `#` line is one whose first character after its indentation is `#`. A shebang on line 1 is
     no comment line.
   - A docstring line is a line of a string in three quotes, `"""` or `'''`, that opens a statement.
     Its quotes are then the first characters after the line's indentation. They may carry a
     prefix of Python's string literals: `r`, `u`, `b`, `f`, or two of them such as `rb`, `br`,
     `fr`, and `rf`, in either case. Each line from the one that opens it through the one
     that closes it counts.
   - A line that cannot break is read after the `#`, or after the indentation and the opening
     quotes on a docstring line.
10. **`comments/proto`.** Off by default. It reads the files ending in `.proto`, by clauses 2, 3, 6,
    and 7, under its own rule ID. A comment line is one of the `//` family as clause 4 reads it.
11. **`workflows/width`.** Off by default. It reads the files ending in `.yml` or `.yaml` directly
    under `.github/workflows/`, by clauses 2, 3, and 7, under its own rule ID. Every line counts,
    not its comments alone.
    - A line passes that cannot break. After its indentation, an optional `- `, an optional key
      with its colon, and an optional `#`, it holds one word. That word has no space outside its
      Markdown links, as a URL or a long value has none.
    - A line passes too where that word is followed by a comment of one word alone, as
      `uses: owner/action@<40 hex digits> # vX.Y.Z` is: the pin and its version cannot break. A
      comment of more words after it can move to a line of its own, so that line is held.
    - Where `comments/width` is on as well, a comment line of a workflow over the width is its
      finding alone. `workflows/width` decides every other line.
12. **`comments/width` stays.** Clauses 1 to 7 hold for `comments/width` as they stand. Its files
    and lines, and its findings, are those of 0.16.0. A tree that turns on none of the new rules
    gets the verdicts of 0.16.0.

**Out of scope:**

- the width of a line of code, which the formatters decide;
- a comment of another language or file kind, but those of clauses 9 and 10;
- a line of a YAML file outside `.github/workflows/`, but a comment line `comments/width` reads;
- what a project's own check of the width decides;
- whether another rule leaves out a vendored file. Each rule that would needs an ADR of its own.

## Latitude

- Whether a project turns each rule on. It needs no ADR of the project's own.
- Which files a project marks `linguist-vendored`.

## Alternatives considered

- **The new kinds in `comments/width`** — one rule. But a project with `comments/width` on would
  turn red by an update of `nuc` alone, on a Python file or a workflow (Q-6).
- **One rule for all three new kinds** — fewer IDs. But a project that wants the workflows held and
  not its Python, or the other way, could not choose.
- **A new entry of the list for the new rules** — one entry per kind. But each entry is a label the
  gate jobs of `checks.yml` count, and the width is one concern.
- **Docstrings read by a parser of Python** — every string literal known. But a second parser in
  `nuc` for one rule, while a statement that opens with three quotes is what a docstring is in
  practice.
- **Every line of a workflow, comments included, under `workflows/width` alone** — no overlap. But
  a comment line over the width would then be two findings where `comments/width` is on too.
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

- hivevm/nuc-tools#251, and the maintainer's answers of 2026-12-28.
- PEP 257, *Docstring Conventions* — <https://peps.python.org/pep-0257/>.
- Protocol Buffers, *Language Guide (proto 3)*, *Adding Comments* —
  <https://protobuf.dev/programming-guides/proto3/>.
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
- Positive: a project with Python, proto, or long workflows holds them to the same width, by the
  rules it turns on.
- Negative: four rules read the files git lists from one entry, and the entry's label names
  comments while `workflows/width` reads every line.
- Negative: a statement that opens with three quotes and is no docstring is read as one.
- Follow-ups: whether a later template release ships the rules turned on.

## Enforcement

The unit tests of the rules cite this ADR with `Verifies: API-comment-width-rules-per-kind`:

- a `///` line of 101 characters fails, and one of 100 characters with an em dash passes;
- a `#` line of 101 columns fails in each file of the `#` family, and a line inside a `/* … */`
  block fails;
- a shebang, a line that cannot break, an `# Inputs:` line, a comment after code, a file marked
  `linguist-generated`, a file marked `linguist-vendored`, and a pinned file pass;
- a file marked `-linguist-vendored` or `linguist-vendored=false` with a wide comment fails;
- a tree whose `nuc.toml` does not name the rule is not read by it;
- a wide `#` line and a wide docstring line of a `.py` file fail `comments/python`, and a wide
  string assigned to a name passes;
- a wide `//` line of a `.proto` file fails `comments/proto`;
- a wide line of a workflow that is no comment fails `workflows/width`, and a URL alone after a key
  passes;
- a wide `uses: owner/action@<40 hex digits> # vX.Y.Z` line passes `workflows/width`, and a wide
  line of a short value and a comment of several words fails it;
- a tree that turns on `comments/width` alone gets the findings of 0.16.0 on Python, proto, and
  workflow files;
- a tree that turns on none of the four shows the entry `Comment line width` as skipped.

A test of `docs/prose-width` holds that a file marked `linguist-vendored` alone is still read by it.

`tests/contract.rule-ids` lists `comments/width`, `comments/python`, `comments/proto`, and
`workflows/width`, and `tests/contract.rule-keys` lists each with the reason `wide`.
