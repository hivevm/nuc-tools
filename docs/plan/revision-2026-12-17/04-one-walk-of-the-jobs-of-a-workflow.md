# Ticket: One walk of the jobs of a workflow

## What to build

The rules `docs/check-lists` and `github/check-lists` each walk the jobs of a workflow on their
own: `Workflows::read_one` of `src/rules/docs_check_lists.rs` and of
`src/rules/github_check_lists.rs` hold the same loop over the job, the key, and the matrix, the
same closure `job_done`, and two near copies of `step_script`. The overview says that the pair
"share each reading" in `src/check_lists.rs`; this one they do not.

`src/check_lists.rs` gains one walk of a workflow's jobs and steps, as the bash's awk pass reads
them, which hands each rule the job, whether it is a matrix job, and each step's script. Each rule
keeps only what it decides from them: which findings, and from which release. `step_script` of
both rules becomes one function, which reads a host's script from the release the caller names.
No finding changes.

Evidence: ticket 16 of `nuc-v0-13`, review 1, S3. Five mutants survived in the job loop that
`github/check-lists` copied from `docs/check-lists`. The tests of the copy did not reach what the
tests of the original reached.

## Acceptance criteria

- [ ] Given the source after the change, when a reader searches `src/rules/` for the loop over a
  workflow's jobs, then it stands only in `src/check_lists.rs`.
- [ ] Given each of the five mutants that review 1 of ticket 16 found surviving in
  `src/rules/github_check_lists.rs` (lines as of this design revision), when it is applied to the
  shared walk, then a test fails:
  - the guard `if !in_jobs { continue; }` deleted (line 169);
  - `key = None;` at a new job dropped (line 179);
  - `if spaces == 0 { return None; }` after `bash` dropped (line 223);
  - `host == 0 ||` dropped (line 236);
  - `(4..=run)` made `(3..=run)` (line 241).
- [ ] Given the copies of the template's tables and the parity variants of both rules, when the
  suite and the parity harness run, then they pass unchanged.
- [ ] Given this repository's tree, when `nuc gate` runs, then it passes, Parity included.

## Read first

- Touches: `src/check_lists.rs`, `src/rules/docs_check_lists.rs`,
  `src/rules/github_check_lists.rs`, `docs/ARCHITECTURE.md` (*Rules*, the paragraph on the
  GitHub adapter's rules)
- ARCH-rules-hooks-plans-with-findings, ARCH-rules-git-gate-runs-bash,
  TEST-template-tables-alone, TEST-parity-corpus-from-v0-11
- `docs/CONVENTIONS.md`: *A port copies the bash, quirks included*
- The reading `nuc::rules::checks_declared::read` of `checks.yml` for `checks/declared` (ticket 01
  of the revision of 2026-12-15) reads its jobs and steps. It reads by columns and differs from the
  bash's awk pass, so it stays apart; the session names in the hand-off whether the two can share.

## Blocked by

- None (can start immediately)

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work. The stop: the two loops
differ in a way a finding shows, beyond the release each reads. The session names the case and
asks before it unifies it.
