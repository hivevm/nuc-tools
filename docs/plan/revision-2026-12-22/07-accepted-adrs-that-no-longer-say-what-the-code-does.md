# Ticket: Accepted ADRs that no longer say what the code does

## What to build

Accepted ADRs keep their citations, and some clauses no longer say what the code does. Only a
superseding ADR or a normalization changes them
(NUC-decisions-are-proposed-then-accepted §6). This ticket hands the list to the human, who decides
which route each takes.

Text that cites a superseded ADR as if in force:

- ARCH-rules-git-gate-runs-bash: clause 6 and its *Out of scope* cite the predecessor of
  SEC-gate-may-judge-in-ci; clause 2 that of API-releases-from-v0-14-2; clause 4 that of
  TEST-template-tables-v0-14-2;
- API-sensors-at-latest-known-release cites the predecessor of API-gate-runs-without-runner three
  times, and says that the local gate of a tree of v0.13.2 needs no bash, which the floor of v0.14.2
  made stale;
- API-releases-from-v0-14-2, clause 11, cites the predecessor of API-hook-checks-without-runner;
- API-command-line-with-branch, API-config-refusals-keyed, ARCH-rules-hooks-plans-with-findings,
  and SEC-git-transport-on-users-route cite the predecessors of SEC-gate-may-judge-in-ci,
  API-hook-checks-without-runner, or API-releases-from-v0-14-2.

Clauses the code departs from:

- SEC-gate-may-judge-in-ci §8: "every other `run` that names `nuc gate` counts for no declared
  check"; the code lets a declared check whose own words are `nuc gate …` be matched by a step of
  the same words. The clause is silent on `on:`, and a step under `workflow_dispatch` alone counts.
- API-releases-from-v0-14-2 §11: "a hook reads the README only where a `hook/` rule turned on
  needs the release"; a hook now reads it on a tree without a runner too.
- API-gate-runs-without-runner §14: "must run a self-test as bash wherever the runner with `--ci`
  runs it"; the selection follows the runners of v0.14.x, and the runner of v0.13.2 runs more.
- API-command-line-with-branch §8 and its consequences: "Outside a git working tree, `nuc branch
  claim` exits 2, where its script exits 1"; the code now exits 1 with the script's line, as the
  human decided on 2026-12-22, and leaves the clause to the normalization. So do its Decision
  bullets that name `End::Refused` alone for exit 1, a run that starts only once `nuc.toml` and
  the README are read, and a directory outside a git working tree among the refusals before the
  run, exit 2: the claim's core now decides that directory, with `End::Stopped`.

Consolidation candidates:

- who may spawn a process: ARCH-rules-git-gate-runs-bash §5, §6 and clauses 1 to 4 of
  SEC-gate-may-judge-in-ci;
- how a hook reads the README: API-releases-from-v0-14-2 §11, API-hook-checks-without-runner, and
  API-hook-fixups-v0-14-2 §6;
- the options of `nuc gate`: `--only` in API-hook-checks-without-runner, the rest in
  API-gate-runs-without-runner §7;
- the releases `nuc` knows, which ticket 06 of this revision was to decide in one ADR: clauses 5
  to 10 of API-releases-from-v0-14-2, API-sensors-at-latest-known-release,
  API-gate-runs-without-runner §4, TEST-parity-corpus-v0-14-2 §1, and
  TEST-template-tables-v0-14-2 §5. A successor supersedes whole ADRs and each of these decides
  more, so the human chose on 2026-12-22 to consolidate them in the normalization. The human kept
  `Input::Release`, `on_every_release`, and `Checked::OnEveryRelease`, which
  API-releases-from-v0-14-2 §6, §7, and §9 keep for a next release whose check changes.

Evidence: the review of the branch of #191 and the survey of this revision; the acceptances
342e79d2, 5238926d, and 7a0cf56b moved citations outside `docs/adr/` only, as the skill asks.

## Acceptance criteria

- [ ] Given the list, when the human decides, then each item has a route: a superseding ADR, the
  next normalization, or none, with the reason.

## Read first

- Touches: `docs/adr/`
- The `normalize` and `propose-adr` skills

## Blocked by

- None (can start immediately)

## Mode

with the human: only a superseding ADR the human accepts, or a normalization on the human's
instruction, changes an accepted ADR.
