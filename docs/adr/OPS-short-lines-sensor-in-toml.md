# OPS-short-lines-sensor-in-toml: A sensor that `nuc.toml` declares as a check names the lines a change adds that end before a word that would fit

- **Status:** ⚪ superseded by OPS-short-lines-sensor-dropped
- **Date:** 2026-12-29
- **Deciders:** Markus Brigl
- **Applies to:** the sensor of the lines left short under `scripts/` and its self-test with its fixture table, and their tables `[[check]]` in `nuc.toml`

## Context

The take-up of template release v0.18.0 (#283) moved the identifier `NUC-hooks-run-nuc` to the
longer `NUC-hooks-and-index-run-nuc` and split the lines that pushed past the width. The design
revision of take-up-v0-18-0 found some fifteen lines left short in the middle of a paragraph or a
comment block. They were in `README.md`, `CONTRIBUTING.md`, the doc comments of `src/`, and accepted
ADRs. Each ended before a word that would have fit on it. Neither of the two review rounds of #283
named one.

`docs/prose-width` and `comments/width` bound the longest line of Markdown prose and of a comment.
Neither reads how short a line is. The next take-up whose map lengthens an identifier, and every
normalization, rewrites lines the same way. A short line hurts no reader much, and a check that
fails on one would stop a gate for a matter of layout. A report shows them to the session before its
review, as the unrun lines sensor does for the lines of `src/` no test runs
(OPS-unrun-lines-sensor-in-toml).

`NUC-checks-run-by-nuc §3` runs the checks `nuc.toml` declares as tables `[[check]]` in the hooks
and in CI alike. `NUC-checks-run-by-nuc §5` keeps a script out of the gate that reads what only the
host holds or that changes the repository; a sensor that reports on the tree is neither.
`traceability/sensor-tests` asks the self-test of a sensor to cite `NUC-checks-run-by-nuc`
(API-sensor-tests-cite-checks-adr).

The maintainer chose on 2026-12-29 a sensor of this repository's own that reports and fails nothing,
over a rule of `nuc` a template release would turn on, and over no check.

## Decision

We will have a sensor of the checks name the lines a change adds that end too short.

A line ends too short where the first word of the line after it would fit on it.

- **What it reports:** `scripts/sensor-short-lines.sh` reads the lines the change adds to the files
  git tracks. The change is the diff from a base to the working tree. Without a base given, the base
  is the merge base of `HEAD` with `origin/main`, else `main`. The sensor names a line as
  `<file>:<line>` where the next line continues the same paragraph or comment block. The first word
  of that next line, after one space, must fit within the width of 100 columns. It prints a count
  and exits 0 whatever it names (Q-1: it decides nothing a gate relies on). It exits 2, naming the
  cause, where git fails, a base does not resolve, or an argument is not read.
- **Which lines:** in a Markdown file, a line of prose or of a list item counts. A line in a fenced
  block, a heading, a table row, or a quote does not. Its next line continues it: it is not blank,
  and it starts no list item, heading, table row, quote, or fence. In any other file, a comment line
  of `//`, `///`, `//!`, or `#` counts that is no shebang and no `Verifies:` marker. Its next line
  is a comment line of the same prefix and indentation, and no `Verifies:` marker. The text of a
  comment is read as Markdown, as a file of Markdown is, since a doc comment is Markdown. A line
  that ends in a hard break, and a line whose next word is a Markdown link, are no such line.
- **Where it runs:** as a table `[[check]]` of `nuc.toml` whose `run` is `bash` and the sensor, with
  `sensor = true`, and its self-test `scripts/test-sensor-short-lines.sh` in a table of its own.
  `nuc gate` runs both, in the hooks and in the job `checks` of `checks.yml`.

**Out of scope:**

- the lines of `main` a change does not add, and the files of the template's copies, which their own
  take-up rewrites;
- a rule of `nuc` for derived projects, which a later ADR may decide from what this sensor finds.

## Latitude

None.

## Alternatives considered

- **A rule of `nuc` that a template release turns on** — it would reach every derived project and
  need a release of `nuc` and of the template. The short lines came from one take-up of this
  repository; a sensor here shows whether they recur before anyone else pays for it.
- **A check that fails** — a short line misleads no reader and breaks no build. Failing the gate on
  layout would cost a round for nothing a user sees.
- **No check** — the review missed every one of the lines twice, and the next take-up or
  normalization rewrites lines the same way.
- **Refill every paragraph a change touches** — a formatter rewrites lines the change did not mean
  to change and grows every diff; Markdown has no formatter in this repository's toolchain.

## Sources / Prior art

- The design revision of take-up-v0-18-0, its ticket 02, and the lines it listed (#286).
- OPS-unrun-lines-sensor-in-toml, the form of a sensor this repository declares in `nuc.toml`.
- `fmt(1)` and the fill of Emacs and Vim, which fill a paragraph greedily to a width: the line a
  greedy fill would extend is the line this sensor names.

## Consequences

- Positive: a session sees the lines it left short before its review, at no cost to the gate's
  verdict.
- Negative / trade-offs: one more script and self-test to keep, and one more report in the gate's
  output. A line kept short on purpose, as in a poem or an address, is named and stays.
- Follow-ups: whether `nuc` should carry such a rule for derived projects, once the sensor has shown
  how often the lines recur.

## Enforcement

`scripts/test-sensor-short-lines.sh` decides the sensor on the cases of
`scripts/fixtures/sensor-short-lines.txt`. A short comment line and a short paragraph line are
named. A paragraph filled to the width, a list, a table, and a fenced block are not. Neither are a
hard break, a line before a link, and a line of `main` the change did not add. Nor is a list or a
fenced block in a doc comment. It cites this ADR and `NUC-checks-run-by-nuc` with a `Verifies:`
marker.
