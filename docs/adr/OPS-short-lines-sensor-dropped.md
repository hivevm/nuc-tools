# OPS-short-lines-sensor-dropped: No check names the lines a change adds that end before a word that would fit, since the sensor that named them prevented nothing

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the sensor of the lines left short under `scripts/` and its self-test with its fixture table, and their tables `[[check]]` in `nuc.toml`
- **Supersedes:** [OPS-short-lines-sensor-in-toml](OPS-short-lines-sensor-in-toml.md)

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
OPS-short-lines-sensor-in-toml decided that sensor, and #287 added it:
`scripts/sensor-short-lines.sh`, its self-test `scripts/test-sensor-short-lines.sh`, and its fixture
table `scripts/fixtures/sensor-short-lines.txt`, each declared in `nuc.toml`.

**What the sensor did.** Its *Follow-ups* asked how often the short lines recur. #331
asked of each sensor of this repository whether a hand-off acted on it. The sensor caused no commit:

- #324, the pull request of nuc 0.16.14, drew a report of 500 lines from it. Its hand-off rewrapped
  none of them.
- #329, the take-up of template release v0.20.0, drew 11 lines from it, all in skills copied from
  the template, which this repository does not rewrap.
- A review named the uneven lines that a0db2194 rewrapped.

The two other sensors of this repository each caused commits. The unrun lines sensor led to
84eb2a87 and 2b05af1a. The surviving mutants sensor led to 24a018e9, 5913c247, 66f1392d, and
ae448058. A sensor that prevented nothing is dropped by the design revision
(NUC-design-is-revised §7). On 2027-01-01 the maintainer chose to drop it whole, over narrowing it
to a line of one or two words inside a paragraph. This ADR restates OPS-short-lines-sensor-in-toml
and replaces its *Decision* by the drop (DEV-own-clauses-change-by-supersession).

## Decision

We will run no sensor of the lines a change adds that end too short.

- **The sensor goes.** `scripts/sensor-short-lines.sh`, its self-test
  `scripts/test-sensor-short-lines.sh`, and its fixture table
  `scripts/fixtures/sensor-short-lines.txt` are deleted.
- **Its tables go.** `nuc.toml` declares no table `[[check]]` that runs the sensor or its self-test.
  `nuc gate` runs neither, in the hooks or in CI.
- **The review reads the layout.** A review may name a line left short, as any other finding.

**Out of scope:**

- the width of a line, which `docs/prose-width` and `comments/width` decide;
- a rule of `nuc` for derived projects, which no release carries;
- the unrun lines sensor and the surviving mutants sensor, which their own ADRs decide.

## Latitude

None.

## Alternatives considered

- **Keep the sensor** — what OPS-short-lines-sensor-in-toml decided. It named 511 lines in two pull
  requests, and no hand-off rewrapped one. A report nobody acts on costs a read in every gate.
- **Narrow it to a line of one or two words inside a paragraph** — it would name the lines a0db2194
  rewrapped, and few others. But a review found those without it, and no hand-off acted on a
  report of the wider form. The maintainer chose the drop.
- **A rule of `nuc` that a template release turns on** — it would reach every derived project and
  need a release of `nuc` and of the template. The sensor here showed that the lines do not earn a
  check.
- **A check that fails** — a short line misleads no reader and breaks no build. Failing the gate on
  layout would cost a round for nothing a user sees.
- **Refill every paragraph a change touches** — a formatter rewrites lines the change did not mean
  to change and grows every diff; Markdown has no formatter in this repository's toolchain.

## Sources / Prior art

- The design revision of take-up-v0-18-0, its ticket 02, and the lines it listed (#286).
- #331, on the sensors this repository keeps.
- The reports of the sensor on #324 and #329, and the commit a0db2194.
- OPS-unrun-lines-sensor-in-toml and DEV-mutants-sensor-runs-on-instruction, the two sensors that
  stay.
- `fmt(1)` and the fill of Emacs and Vim, which fill a paragraph greedily to a width: the line a
  greedy fill would extend is the line the sensor named.

## Consequences

- Positive: one script, one self-test, one fixture table, and two tables `[[check]]` fewer to keep.
  The gate's output loses a report nobody acted on.
- Negative / trade-offs: a line left short by a take-up or a normalization shows only where a
  reader or a review sees it.
- Follow-ups: none.

## Enforcement

**Not mechanically decidable:** the decision removes a sensor. A test that its files stay absent
would hold nothing a change is likely to bring back. The review of the removal holds that
`nuc.toml` declares no table that runs the sensor or its self-test, and that the three files are
gone.
