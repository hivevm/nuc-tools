# API-proposed-adrs-stay-short: A rule `docs/adr-length`, off until a `nuc.toml` names it, fails a proposed project ADR of more than 1500 words or a Decision of more than 600

- **Status:** 🟡 proposed
- **Date:** 2027-01-02
- **Deciders:** Markus Brigl
- **Applies to:** the rule `docs/adr-length` in `src/rules/`, its reasons, its `decides`, and its explain text, its entry in the rules `nuc` carries and in the list of rule keys beside the contract test, and its tests in `tests/check.rs`

## Context

A session reads the ADRs that bind its work
([`AGENTS.md` §2](../../AGENTS.md#2-start-here)). On 2027-01-02 the ADRs of this
repository held a median of 2018 words, and a tenth of them more than 5483. The longest held
15416. The median Decision held 642 words. Across the derived projects, a session reads several
million cached tokens per hand-off, and the ADRs are a large part of what it reads (Q-14).

Once in force, an ADR changes only by a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6). So a bound can hold an ADR only before its
acceptance. The rule `docs/adr-applies-paths` reads the same ADRs
(API-applies-paths-stand-in-backticks). The rule ships off, so no tree that is green turns red.

## Decision

We will have a rule `docs/adr-length`, off by default, fail a proposed project ADR that is too
long.

1. **The rule.** The rule's key is `docs/adr-length`, with the reasons `words` and `decision`.
   - The rule runs only where the `rules` array of `nuc.toml` names it. No template release names
     it, so it ships off (Q-6).
   - It decides from the `nuc` release that carries it on. Its `since` is the earliest release
     `nuc` decides.
2. **The ADRs read.** The rule reads the ADRs `docs/adr-applies-paths` reads: each project ADR
   directly under `docs/adr/` whose status line holds 🟡, tracked or not, and no `NUC-` ADR.
3. **The count.** A word is a run of characters between blanks, as `wc -w` counts it.
   - `words` fails where the file holds more than 1500 words.
   - `decision` fails where the lines after the heading `## Decision` and before the next heading
     of the same level hold more than 600 words.
   - Each finding names the file, the count, and the bound.

**Out of scope:** accepted ADRs, which only a successor or a normalization shortens; the rule text
that `nuc sense rule-load` counts (Q-13); a bound a project sets itself.

## Latitude

None.

## Alternatives considered

- **A bound a `nuc.toml` sets.** It adds a setting for a figure nobody has asked to vary.
- **Read every ADR a change adds.** It needs the merge base, and it would bind a normalization,
  whose ADRs the maintainer accepts in the same change.
- **A bound of 2500 and 900 words.** It catches only the outliers.
- **A bound of 800 and 300 words.** It matches the short ADR of Michael Nygard, but would move
  context the ADRs need into tickets that get deleted.

## Sources / Prior art

- Michael Nygard, *Documenting Architecture Decisions*, 2011-11-15,
  <https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions>: "The whole document
  should be one or two pages long."
- The word counts of `docs/adr/` of this repository on 2027-01-02.
- The maintainer's answer of 2027-01-02.

## Consequences

- Positive: a session reads shorter ADRs, and a successor restates less.
- Negative / trade-offs: an ADR that needs more words splits into two, or moves its reasoning to
  the spec of its plan.
- Follow-ups: a normalization might shorten the ADRs in force under the same bound.

## Enforcement

Tests in `tests/check.rs` cite this ADR with a `Verifies:` marker. They cover an ADR at each
bound, one word over each, an accepted ADR over both, and a `NUC-` ADR over both.
