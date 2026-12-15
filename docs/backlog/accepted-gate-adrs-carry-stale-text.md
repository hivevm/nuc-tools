# Two accepted ADRs of nuc gate carry stale or wrong text

Observed: on 2026-12-15, the whole-branch review of the `nuc gate` work found text in two accepted
ADRs that no longer holds. The check of accepted ADR text refused the corrections, because an
accepted ADR changes only through a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6). The maintainer chose to leave them until then.

- SEC-gate-runs-declared-commands, clause 7: a sentence calls SEC-gates-switch-per-check "its
  proposed successor", which names the wrong ADR.
- SEC-gate-runs-declared-commands, the paragraph after clause 7, and API-gate-runs-check-all-list,
  *Context*: each calls an ADR "proposed" that is accepted now. Both were true when written.
- SEC-gate-runs-declared-commands, *Sources*: the line says it was consulted from memory and is to
  be verified. A check against the projects' documentation found:
  - pre-commit runs a hook's `entry` and `args` as an argument vector without a shell
    (<https://pre-commit.com/#creating-new-hooks>, `hook_cmd` in `pre_commit/lang_base.py`).
  - lefthook runs a command's `run` through `sh` (<https://lefthook.dev/configuration/run/>). It is
    prior art for the alternative the ADR rejects, not for its decision. The decision rests on Q-7
    and stands.
- API-hook-contract-runs-gate cites pre-commit and lefthook from memory as well, unverified.

The fix: the next normalization of the record, or a successor of either ADR, restates the clauses
and corrects the sources with the links above.

Where: `docs/adr/SEC-gate-runs-declared-commands.md`, `docs/adr/API-gate-runs-check-all-list.md`,
`docs/adr/API-hook-contract-runs-gate.md`.

Drafted: 2026-12-15
