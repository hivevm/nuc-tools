# API-ready-checks-handoff-sections: `nuc branch ready` refuses a hand-off without the five sections, in their order, on a tree whose record holds the template's ADR of the sections

- **Status:** 🟡 proposed
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the check of the hand-off at the head of a branch in `nuc branch ready`, its source in `src/branch/ready.rs`, its message, and its tests

## Context

The template's `NUC-handoff-has-five-sections`, accepted on 2026-12-27 at its main, gives a hand-off
commit five sections: `Summary`, `Related`, `Tests`, `Doubts`, and `Review`, in this order, each
under a `## ` heading (clause 1). Its clause 3 asks `nuc branch ready` to refuse a hand-off at the
head of a branch that lacks one of the five headings or breaks their order. Its Enforcement names
the release of `nuc` that hivevm/nuc-tools#240 plans as 0.16.0, and template release v0.18.0 is the
first that asks for it.

`nuc branch ready` checks the hand-off today as the script did: a commit at the head with a
`Reviewed-tree:` trailer and an empty diff, and one `Measures:` line in form. A hand-off that fails
that check is refused with exit 1 and a line that opens with `ready:`, as clause 8 of
API-command-line-remap-and-lanes decides. The template's hand-offs before v0.18.0 carry other
headings, six sections and the fields of the old form, so a check on every tree would refuse every
hand-off of a project on v0.16.0 or v0.17.0.

`nuc` 0.16.0 knows template releases up to v0.17.0 and places a later one at the newest it knows. It
cannot read v0.18.0 as a release of its own. The record of the tree can: a tree whose `docs/adr/`
holds `NUC-handoff-has-five-sections` in force asks for the five sections, whatever its release.

## Decision

We will have `nuc branch ready` refuse a hand-off without the five sections in their order, on a
tree whose record holds `NUC-handoff-has-five-sections` in force.

1. **When.** The check runs where `docs/adr/NUC-handoff-has-five-sections.md` of the branch's head
   exists and is in force by its `Status:` line. Elsewhere `nuc branch ready` checks the hand-off as
   before.
2. **What.** The headings are the lines of the hand-off's message that start with `## `. Each is
   read up to the end of its line, with a trailing carriage return and blanks dropped. The five
   headings `Summary`, `Related`, `Tests`, `Doubts`, and `Review` must each stand among them, and
   in this order. Another heading may stand between two of them or after `Review`. The template's
   Latitude lets a project add sections.
3. **Where in the run.** The check comes after the check of the `Measures:` line and before the
   rebase. A branch it refuses is left as it was.
4. **The refusal.** It exits 1, with an empty standard output and no key, as clause 8 of
   API-command-line-remap-and-lanes decides. Its line on the standard error opens with `ready:`,
   names each heading that is missing or out of order, and names `.agents/skills/review/handoff.md`
   as the form.

**Out of scope:**

- the fields within a section, which the review holds (clause 2 of the template's ADR);
- the lane of a hand-off, which API-ready-checks-the-lane decides;
- the description of a pull request.

## Latitude

None.

## Alternatives considered

- **The check from a template release on** — the usual gate of a rule. `nuc` 0.16.0 does not know
  v0.18.0, and a tree of a later release is placed at the newest release it knows, so the gate would
  not open before a release of `nuc` that knows v0.18.0.
- **The check on every tree** — the simplest. It refuses every hand-off of a project on v0.16.0 or
  v0.17.0, whose form has six other sections.
- **The headings in their order with nothing between them** — stricter. The template lets a
  project add sections after `Review` and fields within a section, and a heading between two of the
  five harms no reader.
- **Exit 2 and a key `[branch/ready:sections]`** — a key a caller could branch on. Exit 2 says that
  `nuc` cannot decide, and this refusal is decided, as the refusal of a missing `Measures:` line is.

## Sources / Prior art

- The template's `NUC-handoff-has-five-sections`, at its main on 2026-12-27, and its
  `.agents/skills/review/handoff.md`.
- hivevm/nuc-tools#240: the template's request for v0.18.0.
- `src/branch/ready.rs`: the check of the hand-off and of its `Measures:` line today.

## Consequences

- Positive: a hand-off of a project on v0.18.0 or later carries the five sections before it can
  reach `main`, without a reviewer to count them.
- Negative: a project that takes up the template's ADR before its new `handoff.md` refuses its own
  hand-offs until it writes them in the new form.
- Neutral: this repository's record holds no such ADR until it takes up v0.18.0, so its own
  hand-offs are checked as before.

## Enforcement

The branch tests of `ready` run it on fixture repositories and cite this ADR:

- on a tree whose record holds the ADR in force, a hand-off with the five headings in order, with a
  sixth heading after `Review`, passes;
- a hand-off without `## Doubts`, and one with `## Tests` after `## Doubts`, exits 1 with an empty
  standard output and no key, and names the heading;
- on a tree without the ADR's file, or with the ADR proposed, a hand-off in the old form passes as
  before.
