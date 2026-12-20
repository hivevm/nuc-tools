# Ticket: The next normalization restates the drifted text of the record

## What to build

Accepted ADRs carry text that no longer says what the system does or what the record decides. An
accepted ADR changes only through a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6), and `scripts/check-adr-text.sh` refuses any other
change. This ticket gathers each such text in one place, so that the next normalization the human
orders, or a successor, restates it. It is worked with the `normalize` skill, on the human's
instruction alone; until then, the ticket waits.

The texts:

- From the backlog entry this ticket replaces, of 2026-12-15:
  - SEC-gate-runs-declared-commands, clause 7: a sentence calls SEC-gates-switch-per-check "its
    proposed successor", which names the wrong ADR;
  - SEC-gate-runs-declared-commands, the paragraph after clause 7: it calls an ADR "proposed" that
    is accepted now;
  - SEC-gate-runs-declared-commands, *Sources*: the line says it was consulted from memory. A check
    against the projects' documentation found that pre-commit runs a hook's `entry` and `args` as an
    argument vector without a shell (<https://pre-commit.com/#creating-new-hooks>, `hook_cmd` in
    `pre_commit/lang_base.py`), and that lefthook runs a command's `run` through `sh`
    (<https://lefthook.dev/configuration/run/>), prior art for the alternative the ADR rejects;
    the decision rests on Q-7 and stands.
- From `nuc-v0-13`:
  - API-command-line-with-branch, its clause on `nuc measure`: it says that "a breakdown or a
    draft it is asked for" stands before the last line `tokens <n>`, and does not name the split
    of `--split`, which ticket 20 added before that line. The hand-off of ticket 20 left it to the
    maintainer;
  - accepted ADRs name, in their *Decision* or *Consequences*, an ADR superseded since
    2026-12-17 as the one that decides:
    - API-gate-runs-check-all-list gave way to API-gate-reads-closed-runner-forms;
    - API-sensor-cores-ask-the-shell gave way to API-sensors-ported-while-git-only;
    - API-releases-decided-from-v0-11 gave way to API-releases-decided-new-hooks-off;
    - API-hook-contract-runs-gate gave way to API-hook-contract-without-nuc (#161).

    The lines of their accepted text, which no change moves:
    - ARCH-rules-hooks-plans-with-findings, line 134 (*Decision*);
    - SEC-gates-switch-per-check, lines 61 and 64 (*Decision*);
    - TEST-parity-corpus-from-v0-11, line 93 (*Decision*);
    - API-sensors-ported-while-git-only, line 131 (*Decision*);
    - API-command-line-with-branch, line 154 (*Decision*);
    - API-gate-reads-closed-runner-forms, lines 215, 263, and 276 (*Decision*);
    - API-hook-refuses-fixups-for-main, line 94 (*Decision*).

    A citation in a *Context* or among the *Alternatives* tells the history and stays as text.
- From the revision of 2026-12-12: API-branch-commands-keep-remote-hooks, line 134
  (*Consequences*), says "Q-7 holds for every command", while Q-7 now excepts the hooks of the
  remote the claim of `nuc branch` pushes to, which that ADR lets run.
- From ticket 02 of the revision of 2026-12-15: SEC-gates-switch-per-check, *Applies to* and
  *Enforcement*. Rule 7 of `scripts/check-gates.sh` holds the Feature `ghcr.io/hivevm/features/nuc`
  that `.devcontainer/devcontainer-lock.json` locks to the `minimum` of `nuc.toml`, and so enforces
  clause 4, the Dev Container's installation of `nuc` by the Feature its lock pins. *Applies to*
  names neither `.devcontainer/devcontainer.json` nor `.devcontainer/devcontainer-lock.json`, so
  `scripts/sensor-binding-adrs.sh` binds no change of the lock alone to the ADR, and its review
  never reads clause 4. *Enforcement* names the comparison of `release/gate/VERSION` with the
  `minimum` (rule 6) but not rule 7. Nothing in the *Decision* is contradicted; the restated ADR
  names the two files in *Applies to* and rule 7 in *Enforcement*.
- From ticket 04 of the revision of 2026-12-15: TEST-hook-scenarios-on-bash-hooks, line 102
  (*Decision*), gives "the count of the draft notice" as an example of the fields an ID carries.
  No row of `tests/parity/hooks.tsv` has carried that notice since the corpus starts at v0.11.0,
  and the hook scenario of drafts is gone.
- From ticket 05 of the revision of 2026-12-15: TEST-parity-corpus-from-v0-11, clause 2
  (*Decision*), speaks of one edit per variant ("an edit on which the bash reports no finding of
  its rule"), and says an edit "runs no command, and writes no other file". A variant now makes
  several edits in their order, rows named `+` in `tests/parity/variants.tsv`, and its edit `main`
  runs `git branch main HEAD`, which creates the branch `main` in its copy's `.git`, never in the
  cache. The restated clause reads its "edit" as the variant's edits together, and names the
  branch `main` of the copy. Line 118 (*Alternatives*) rejects "Several edits in one variant, one
  making the check speak"; its reason, the setup file only on the template's trees, narrows it to
  several edits so that one fires on trees where the others do not apply.
- From issue #161, since G-5 decides a missing `nuc` apart from one too old, and a shim without
  `nuc` guards `main` alone:
  - API-releases-decided-new-hooks-off says that "a missing or too old binary fails closed (G-5)";
  - SEC-gates-switch-per-check says that "a hook without `nuc` refuses", which holds only for the
    hooks of a release before 0.5.0.

The normalization restates each clause as the system and the record now stand. The map of its
commit moves every citation of a superseded ADR, as the `normalize` skill says, so the lines above
are the ones a reader checks after it, not the whole of its work.

## Acceptance criteria

- [ ] Given the normalization the human orders, when it restates the ADRs above, then each text of
  this ticket reads as the system and the record stand, and the hand-off names each.
- [ ] Given the restated SEC-gate-runs-declared-commands, when a reader reads its *Sources*,
  then each cited project is linked, and no line says it was consulted from memory.
- [ ] Given the restated API-command-line-with-branch, when a reader reads its clause on `nuc
  measure`, then it names the split of the tokens and where it stands.
- [ ] Given the normalization's commit, when `scripts/check-adr-text.sh` runs, then it passes by
  the commit's `ADR map:` line.

## Read first

- Touches: `docs/adr/SEC-gate-runs-declared-commands.md`,
  `docs/adr/API-command-line-with-branch.md`, `docs/adr/API-releases-decided-new-hooks-off.md`,
  `docs/adr/ARCH-rules-hooks-plans-with-findings.md`, `docs/adr/SEC-gates-switch-per-check.md`,
  `docs/adr/TEST-parity-corpus-from-v0-11.md`, `docs/adr/API-sensors-ported-while-git-only.md`,
  `docs/adr/TEST-hook-scenarios-on-bash-hooks.md`,
  `docs/adr/API-gate-reads-closed-runner-forms.md`,
  `docs/adr/API-hook-refuses-fixups-for-main.md`, and what the normalization renames
- The skill `normalize`; NUC-decisions-are-proposed-then-accepted §6 and §8
- `docs/CONVENTIONS.md`: *A commit that restates accepted ADRs carries its map*

## Blocked by

- None (can start immediately)

## Mode

with the human: a normalization runs only on the human's instruction
(NUC-decisions-are-proposed-then-accepted §8), and the human accepts each restated ADR.
