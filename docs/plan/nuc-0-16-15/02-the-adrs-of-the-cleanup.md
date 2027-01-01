# Ticket: The ADRs of the cleanup

## What to build

Through `propose-adr`, with the human, this ticket drafts the four successors of the cleanup. Each
restates its old ADR whole, with `Supersedes:`, and changes only the clauses named here
(DEV-own-clauses-change-by-supersession).

- **Of API-citations-refuse-a-repeated-identifier** (now API-citations-refuse-repeats-per-block).
  Clause 4 changes: two markers in one comment block that name one identifier fail, as `repeated` or
  a reason of their own. The successor decides whether two markers of one ADR with two different
  clauses pass. Two such blocks stand in `src/rules/docs_adr_clauses.rs` and `tests/contract.rs`. It
  lists the cases of the copied tables it moves (Q-2).
- **Of OPS-short-lines-sensor-in-toml** (now OPS-short-lines-sensor-dropped). The sensor goes. Its
  *Context* carries the evidence. #324 named 500 lines and rewrapped none. #329 named 11 lines of
  copied skills. The review found the uneven lines of a0db2194. The human may narrow it instead, to
  a line of one or two words inside a paragraph. The successor records that choice.
- **Of OPS-toolchain-checks-held-without-parity** (now OPS-toolchain-checks-held-as-tables). Clauses
  2, 5, 6, and 7 name three tables `[[check]]` beside the format table, for lint, build, and tests.
  The portability job and the two macOS steps run the same commands as steps. The *Enforcement*
  names the test that holds each step to the tables.
- **Of SEC-gates-run-a-released-nuc** (now SEC-gates-never-run-their-build). Clause 5 and the
  *Enforcement* name the build tables in place of the build script as the test of the build. The
  check of the gates no longer skips a script by name.

Where the human keeps the build script, the last two successors are not drafted. Ticket 11 then
keeps it.

This ticket writes only ADR text, four restated ADRs of about 900 lines. It cannot be cut below
400 lines, since a successor restates its ADR whole.

## Acceptance criteria

- [ ] Given the four drafts, when `nuc gate` runs from the repository root, then it passes.
- [ ] Given each draft, when it is compared with its old ADR, then it differs only in the parts
      above, and `docs/adr-supersessions` passes.
- [ ] Given the short-lines successor, when the human reads it, then it names the drop or the
      narrowing, and the evidence.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- `.agents/skills/propose-adr/SKILL.md`; the four old ADRs whole.
- The evidence of the spec's *Judged sensors*.

## Blocked by

- None (can start immediately)

## Mode

with the human: the human decides what to drop (NUC-design-is-revised §7), and each ADR is theirs
to accept.
