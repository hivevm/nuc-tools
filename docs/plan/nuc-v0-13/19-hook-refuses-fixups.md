# Ticket: `nuc hook pre-push` refuses a fixup bound for `main`

## What to build

Issue #144, as API-hook-refuses-fixups-for-main and API-releases-decided-new-hooks-off decide.
`nuc hook pre-push` refuses, under the new rule `hook/push-fixups`, the push of a branch bound for
`main` that carries a fixup commit:

- a branch is bound for `main` when the push sends `refs/heads/<name>`, not as a deletion, and
  `<name>` is not `main` and starts with neither `ticket/` nor `feat/`;
- its commits are those the sent object reaches and `refs/remotes/origin/main` does not, else
  `refs/heads/main`, else all;
- a fixup is a commit whose subject starts with `fixup! `, `squash! `, or `amend! `;
- each fixup is one finding at the remote ref, naming its short hash and subject, with the key
  `[hook/push-fixups:fixup]`;
- the rule refuses only on a tree the hook decides as v0.13.0 or later, before any check and
  whatever the record of green trees holds;
- it ships off: it refuses only where `nuc.toml` lists it, and a tree without `nuc.toml` keeps it
  off, while the ten `hook/` rules that port a bash hook stay on there (Q-6);
- where git cannot list the commits of a judged ref, as for a missing object, the hook exits 2.

The shell reads the subjects through `shell::git`, under the guards of the transport. The rule
gets its ID, its key, and `nuc explain`. This repository's hooks never make the refusal yet: its
tree is v0.12.3, its `nuc.toml` does not list the rule, and the released `nuc` its gate runs does
not know it. So `CONTRIBUTING.md` gets no row for it here; Part B adds the row when this
repository takes up v0.13.x and lists the rule.

The rule departs from G-2 as it is written, since no bash hook refuses a fixup. The maintainer
changes G-2 on their own; this ticket claims nothing under G-2.

## Acceptance criteria

- [ ] Given a branch `fix/x` that carries `fixup! work` over `origin/main`, on a tree of v0.13.0,
  when it is pushed, then `nuc hook pre-push` exits 1 with `[hook/push-fixups:fixup]` at
  `refs/heads/fix/x`, naming the commit.
- [ ] Given two fixups, when the push runs, then each is a finding of its own.
- [ ] Given the same branch `fix/x` on the tree of v0.13.0, with a fixup that
  `refs/remotes/fork/main` already holds and `origin/main` and the local `main` do not, when it is
  pushed to the remote `fork`, then the hook refuses it and names that fixup, since `origin/main`
  bounds the commits.
- [ ] Given the commits of the first criterion on `ticket/s/01-x` or `feat/topic`, when they are
  pushed, then the hook does not refuse them.
- [ ] Given a deletion, a fixup already on `origin/main`, a body that names `fixup!`, and a subject
  `fixup!work`, when each is pushed, then the hook does not refuse.
- [ ] Given no `origin/main` but a `main`, and given neither, when the push runs, then the commits
  judged are those `main` lacks, and else all.
- [ ] Given a tree of v0.12.3 whose `nuc.toml` lists the rule, when the push runs, then the rule
  refuses nothing; the release alone decides it.
- [ ] Given a tree without a release line whose `nuc.toml` lists the rule, when the push runs,
  then the hook refuses, deciding as the newest release.
- [ ] Given a `nuc.toml` that does not list the rule, or a tree without `nuc.toml`, both of
  v0.13.0, when the push runs, then the rule refuses nothing.
- [ ] Given a commit whose message is `fixup!`, then `rework` on the next line, when it is pushed on
  `fix/x`, then it is a fixup, since git's subject joins the first paragraph.
- [ ] Given a tree without `nuc.toml`, when `nuc hook` decides, then the ten `hook/` rules of
  `nuc` 0.3.1 are on and `hook/push-fixups` is off.
- [ ] Given a judged ref whose sent object the repository lacks, when the push runs, then
  `nuc hook pre-push` exits 2.
- [ ] Given the cases of `check-fixups.txt` of v0.13.0 that judge a pull request into `main`, when
  they run as pushes with the branch in place of the base, then each agrees or stands in the
  hook tests with the reason the ADR gives, such as a `feat/` branch's fixups.
- [ ] Given the hook scenarios, when the parity harness runs them, then they pass unchanged.

## Read first

- Touches: `src/hook.rs`, `src/config.rs`, `src/shell/hook.rs`, `tests/hooks.rs`,
  `tests/contract.rule-ids`, `tests/contract.rule-keys`, `docs/ARCHITECTURE.md`
- `docs/adr/API-hook-refuses-fixups-for-main.md`: *Decision* and *Enforcement*;
  `docs/adr/API-releases-decided-new-hooks-off.md`: clause 11;
  `docs/adr/API-hook-contract-runs-gate.md`: *Decision*
- The template's `scripts/check-fixups.sh` and `scripts/fixtures/check-fixups.txt` at v0.13.0
- The golden path: `hook/push-to-main` in `pre_push` of the hook's core
- The seam: the hook's unit tests and `tests/hooks.rs`

## Blocked by

- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the hook is on the
fail-closed path. The stop: where the hook scenarios on the bash hooks of v0.11.x differ after the
change, the session writes the scenario here and hands off. The maintainer may accept
API-hook-refuses-fixups-for-main and API-releases-decided-new-hooks-off once this ticket is green
and reviewed. The change that accepts the second moves the citations of
API-releases-decided-from-v0-11 by the map of `propose-adr` section 5.
