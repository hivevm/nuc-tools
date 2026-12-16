# Ticket: `nuc measure` counts each request toward the branch of its message

## What to build

Issue #147, within API-reads-outside-without-repo-links and API-command-line-declares-checks as
they stand:

1. **The branch of a message.** A request counts toward the branch that the `gitBranch` of its own
   message names. A session that moved from `main` to `feat/x` counts its requests on `main` under
   `main` and the rest under `feat/x`. Today a request takes the branch of the first of its lines.
   The issue reports a session that counted all its 429 messages under one branch. The first step
   is a test that shows where that happens, the adapter, the selection, or the lines of one
   request.
2. **A branch that selects nothing.** A `--branch` that selects no request is named on the standard
   error. Where another branch selects requests, the run goes on and prints its measures. Where no
   branch selects any, it exits 2 as today.
3. **The split.** A new option prints the line `tokens <fresh> + <cache reads> cached` before the
   last line. Fresh is the input, the cache written, and the output tokens. The last line stays
   `tokens <n>`, with `<n>` their sum, as API-command-line-declares-checks decides. The option's
   name is settled with the maintainer in this ticket.

`nuc measure` reads no Measures line, and the template's line of v0.13.2, which carries no tokens,
changes nothing here. The README names the option.

## Acceptance criteria

- [ ] Given a transcript whose messages carry `main` and then `feat/x`, when `nuc measure` runs on
  `feat/x`, then it counts only the requests of the messages on `feat/x`.
- [ ] Given a request whose lines carry two branches, when it is selected, then it counts toward the
  branch the rule of item 1 names, and a unit test holds that rule.
- [ ] Given `--branch typo` beside a branch with requests, when `nuc measure` runs, then the
  standard error names `typo`, the standard output ends in `tokens <n>`, and it exits 0.
- [ ] Given only `--branch typo` on a detached HEAD, when `nuc measure` runs, then it exits 2 as
  today.
- [ ] Given the split option, when `nuc measure` runs, then the line before the last reads
  `tokens <fresh> + <cache reads> cached`, and fresh plus cache reads equals the last line's `<n>`.
- [ ] Given the existing tests of `nuc measure`, when they run, then they pass, or each one changed
  names the reason.

## Read first

- Touches: `src/measure.rs`, `src/measure/claude_code.rs`, `src/shell/measure.rs`,
  `tests/measure.rs`, `README.md`
- `docs/adr/API-reads-outside-without-repo-links.md`: *Decision*, the selection and the figure;
  `docs/adr/API-command-line-declares-checks.md`: `nuc measure`
- Issue #147 of this repository
- The seam: the unit tests of the selection and the process tests on fixture transcripts

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the adapter parses
transcripts outside the repository. The stop: where the selection already counts by each
message's branch and the issue's figure comes from elsewhere, the session writes what it found
here and asks the maintainer before changing the selection.
