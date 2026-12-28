# API-ready-checks-handoff-sections: `nuc branch ready` refuses a hand-off without the five sections, in their order, on a tree whose record holds the template's ADR of the sections

- **Status:** ⚪ superseded by API-ready-judges-at-the-base
- **Date:** 2026-12-27
- **Deciders:** Markus Brigl
- **Applies to:** the check of the hand-off at the head of a branch in `nuc branch ready`, its source in `src/branch/ready.rs`, its message and its key, and its tests

## Context

The template's `NUC-handoff-has-five-sections`, accepted on 2026-12-27 at its main, gives a hand-off
commit five sections: `Summary`, `Related`, `Tests`, `Doubts`, and `Review`, in this order, each
under a `## ` heading (clause 1). Its clause 3 asks `nuc branch ready` to refuse a hand-off at the
head of a branch that lacks one of the five headings or breaks their order. Its Enforcement names
the release of `nuc` that hivevm/nuc-tools#240 plans as 0.16.0, and template release v0.18.0 is the
first that asks for it.

`nuc branch ready` checks the hand-off today as the script did: a commit at the head with a
`Reviewed-tree:` trailer and an empty diff, and one `Measures:` line in form. A hand-off that fails
that check is refused with exit 1 and a line that opens with `ready:`. The template's hand-offs
before v0.18.0 carry other headings, six sections and the fields of the old form, so a check on
every tree would refuse every hand-off of a project on v0.16.0 or v0.17.0.

`nuc` 0.16.0 knows template releases up to v0.17.0 and places a later one at the newest it knows. It
cannot read v0.18.0 as a release of its own. The record of the tree can: a tree whose `docs/adr/`
holds `NUC-handoff-has-five-sections` with the status 🟢 asks for the five sections, whatever its
release.

This refusal is no script's, so `ready` stops where the script would rebase.
API-branch-commands-check-the-handoff names it as one of the two places where `ready` leaves the
bash, and clause 8 of API-command-line-remap-and-lanes gives it its exit and its key. The
maintainer decided on 2026-12-27 that the refusal exits 2 and ends in a key, as every refusal of
`nuc`'s own does.

## Decision

We will have `nuc branch ready` refuse a hand-off without the five sections in their order, on a
tree whose record holds `NUC-handoff-has-five-sections` with the status 🟢.

1. **When.** The check runs where `docs/adr/NUC-handoff-has-five-sections.md` of the branch's head
   exists. Its `Status:` line must name it accepted (🟢). A proposed, rejected, or superseded status
   leaves the check off, and so does a missing file. Elsewhere `nuc branch ready` checks the
   hand-off as before.
2. **What.** The headings are the lines of the hand-off's message that start with `## `. Each is
   read up to the end of its line, with a trailing carriage return and blanks dropped. The five
   headings `Summary`, `Related`, `Tests`, `Doubts`, and `Review` must each stand among them, and
   in this order, each counted at its first line. Another heading may stand after `Review`, as the
   template's Latitude allows. It may also stand between two of the five, which breaks no order
   that clause 3 of the template names. A heading of the five that stands a second time is refused
   as repeated.
3. **Where in the run.** The check comes after the check of the `Measures:` line and before the
   rebase. A branch it refuses is left as it was.
4. **The refusal.** It exits 2, with an empty standard output, as clause 8 of
   API-command-line-remap-and-lanes decides for a refusal of `nuc`'s own during the run. Its line
   on the standard error opens with `nuc:`, names each heading that is missing, out of order, or
   repeated, and names `.agents/skills/review/handoff.md` as the form. It ends in the key
   `[branch/ready:sections]`.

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
- **The check where the ADR is in force, proposed included** — what `nuc` reads as in force
  elsewhere. A project that only proposed the template's ADR has not taken up its form, and its
  hand-offs would be refused before it writes them anew.
- **The check on every tree** — the simplest. It refuses every hand-off of a project on v0.16.0 or
  v0.17.0, whose form has six other sections.
- **The headings in their order with nothing between them** — stricter. A heading between two of
  the five harms no reader, and clause 3 of the template refuses only a missing heading or a broken
  order.
- **Exit 1 and no key, as the refusal of a missing `Measures:` line** — what the script's own check
  of the hand-off does. This check is no script's. Clause 8 of the contract has every refusal of
  `nuc`'s own exit 2 and end in a key, which a caller can branch on.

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
- Negative: a normalization of the template that folds or renames the ADR turns the check off, until
  a release of `nuc` that knows that release gates it by the release. The template's backlog plans
  such a fold of its review ADRs.
- Neutral: this repository's record holds no such ADR until it takes up v0.18.0, so its own
  hand-offs are checked as before.

## Enforcement

The branch tests of `ready` run it on fixture repositories and cite this ADR:

- on a tree whose record holds the ADR accepted, a hand-off with the five headings in order, with a
  sixth heading after `Review`, passes;
- a hand-off without `## Doubts`, one with `## Tests` after `## Doubts`, and one with `## Review`
  twice exit 2 with an empty standard output. Each names the heading and ends in
  `[branch/ready:sections]`, and the branch is left as it was;
- on a tree without the ADR's file, or with the ADR proposed, a hand-off in the old form passes as
  before.
