# Ticket: The ADRs of nuc 0.16.0

## What to build

Proposed ADRs, written through `propose-adr`, one decision each, in one batch:

1. **The floor.** A successor of API-releases-from-v0-15-0: `nuc` decides template releases from
   v0.16.0 on. It refuses a tree of v0.15.x with exit 2 and the same keys as the floor of 0.15.0.
   The message names `nuc` 0.15.0 as the release that takes the tree up to v0.16.0. With it, the
   supersession of each accepted ADR that decides only v0.15.x or
   NUC-checks-are-bash (now NUC-checks-run-by-nuc) in force: API-upgrade-from-v0-15-0, clause 2 of
   API-sensor-tests-cite-successor, and the fallback of API-shims-cite-adr-in-force among them.
   The ticket lists every clause those ADRs carry and where each goes: into the successor, into
   another ADR in force, or nowhere, with the reason.
2. **The keys.** None. The keys no run can reach after the floor stay listed, as clause 6 of
   API-command-line-and-check-keys keeps them. The maintainer decided so on 2026-12-26, so no
   successor of that clause is proposed.
3. **The parity harness.** A successor of
   TEST-parity-runs-as-declared-check, TEST-copied-tables-record-the-bash, that retires the
   harness and keeps the copied tables as the record of the bash. A successor of
   OPS-toolchain-checks-held-for-gate, OPS-toolchain-checks-held-without-parity, without the
   parity job, check, required check, and stamp of clauses 6, 8, 10, and 11. The void of each
   other clause that only names the harness, and a successor of each ADR whose duty changes,
   API-gate-runs-runner-lists and DEV-checks-change-here-after-bash among them.
4. **The split of the declared checks (#227).** A successor of clause 8 of
   SEC-gate-runs-checks-on-files: `nuc gate --ci` takes a subset by label, `checks/declared`
   counts a check run by some job of the checks workflow, and `github/check-lists` accepts such
   jobs. The alternatives of #227 and hivevm/nuc#174, the second workflow among them, are weighed.
5. **Another host (#229, point 8).** An ADR under DEV-checks-change-here-after-bash for
   `checks/declared` and `github/check-lists` on a tree without `.github/`, and its change of
   clause 13 of API-gate-runs-runner-lists in that ADR's successor. It chooses between the rules
   reporting nothing there and the rules reading a CI file the project names.
6. **The command line.** A successor of clauses 4, 7, and 8 of API-command-line-and-check-keys:
   - `nuc branch claim` exits 3 where another session was first, and its refusals keep 2;
   - `nuc branch` decides the tree's release before it reads `nuc.toml`;
   - `nuc measure` prints the hand-off's form `tokens <n> + <n> cached` by default, or says which
     form the hand-off takes.
7. **The labels.** A successor of clause 13 of API-gate-runs-runner-lists for the
   entries `github: check-github.sh` and `github: sensor-action-refs.sh`, with their new labels.
8. **`hooks/pin`.** An ADR under DEV-checks-change-here-after-bash: the rule fails a pin whose
   `release` line does not match its blobs, and one whose `rule hook/…` lines do not match that
   release.
9. **`shell/mode` and `nuc explain`.** The ticket reads API-shell-mode-holds-adapter-scripts and the
   clauses that decide `nuc explain`. It says whether the citation of `shell/mode` for a project's
   own scripts needs an ADR, and whether `nuc explain` of each sensor does. If so, it proposes it.

The maintainer decided on 2026-12-27 that each change of a clause of an accepted ADR of this
repository is a supersession, not a narrowing. The batch proposes one successor of each such ADR,
a change folded into a sibling where it is the natural home:

- API-gate-runs-the-carried-list supersedes API-gate-runs-runner-lists, the labels of item 7 in it;
- API-rules-read-the-carried-list supersedes API-rules-read-list-without-scripts;
- API-shims-cite-one-adr supersedes API-shims-cite-adr-in-force;
- DEV-checks-change-here-against-copies supersedes DEV-checks-change-here-after-bash;
- API-upgrade-from-v0-16-0 supersedes API-upgrade-from-v0-15-0;
- API-sensor-tests-cite-one-adr supersedes API-sensor-tests-cite-successor;
- API-command-line-and-claim-exits also supersedes API-branch-commands-keep-remote-hooks;
- DEV-review-reads-mutants-on-instruction supersedes DEV-review-reads-mutants-outside-gate;
- OPS-unrun-lines-declared-in-toml supersedes OPS-unrun-lines-as-declared-check.

The last two follow from the take-up of v0.17.0. Both drew the naming and the header form of their
sensors from clause 4 of
NUC-checks-are-bash (now NUC-checks-run-by-nuc),
and the first its place outside the gate from clause
7. The map of the release carries neither the naming nor that kind of clause 7. Each successor
decides them by itself, as the maintainer decided on 2026-12-27.

The three template ADRs are not part of this batch: their tickets propose their own ADRs after the
template's acceptance.

## Acceptance criteria

- [ ] Given each ADR, when `nuc check` and `nuc sense plain-rules --require` run, then the check
      passes and the sensor names no long sentence. Each index row mirrors its status and
      *Applies to*.
- [ ] Given the floor's successor and the ADRs it supersedes or voids, when the clause table is
      read, then every clause of every old ADR has a line. Each that goes nowhere has its reason.
- [ ] Given each ADR under DEV-checks-change-here-after-bash, when it is read, then it names the
      rule ID, its first release, and the copied-table cases it moves, or that none does.
- [ ] Given the parity ADRs, when they are read, then no clause in force names the harness, its
      job, its declared check, or its stamp, but as retired.
- [ ] Given the human's "<ID> ist angenommen" for each, when the session flips them, then the
      citations of each superseded ADR move by a map, as `propose-adr` section 5 says.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: API-releases-from-v0-15-0, API-upgrade-from-v0-15-0, API-sensor-tests-cite-successor,
  API-shims-cite-adr-in-force, API-command-line-and-check-keys,
  TEST-parity-runs-as-declared-check (now TEST-copied-tables-record-the-bash),
  OPS-toolchain-checks-held-for-gate (now OPS-toolchain-checks-held-without-parity),
  API-gate-runs-runner-lists, DEV-checks-change-here-after-bash, SEC-gate-runs-checks-on-files,
  API-shell-mode-holds-adapter-scripts,
  TEST-tables-copied-from-last-runner (now TEST-copied-tables-record-the-bash),
  SEC-gates-run-a-released-nuc
- The issues #240 with its comments, #227, #229 (point 8), and #236 with its comments
- The template at v0.17.0: `docs/backlog/another-host-fails-the-gate.md`, and
  `NUC-host-is-an-adapter` and `NUC-checks-run-by-nuc`, read at the tag
- The skill `propose-adr`, sections 2 to 5

## Blocked by

- None (can start immediately)

## Mode

with the human: the human accepts each ADR, and the session stops after the proposal until the human
says "<ID> ist angenommen". The batch is reviewed in one round.

The acceptance is one step with docs/plan/nuc-0-16-0/12-this-repository-takes-up-the-template.md,
after tickets 02 and 03 are on feat/nuc-0-16-0, as the maintainer decided on 2026-12-27. Until then
this repository's record has
NUC-checks-are-bash (now NUC-checks-run-by-nuc) in force, which API-gate-runs-the-carried-list no
longer narrows. In that step the take-up of v0.16.0 and the flips land together, and the links of
the batch move to the base of v0.16.0. OPS-toolchain-checks-held-without-parity narrows, and
SEC-gate-jobs-split-declared-checks extends,
NUC-checks-are-bash §5 (now NUC-checks-run-by-nuc). Both then name
`NUC-checks-run-by-nuc §3`, to which the map of v0.16.0 moves that clause.

The acceptance of 0.16.0 leaves API-command-line-and-claim-exits and
API-hooks-pin-matches-its-release proposed: their work, tickets 06 to 08, moves to 0.17.0, and the
ADRs they supersede stay in force until then. The maintainer decided so on 2026-12-27. The
acceptance checks that no ADR it flips to accepted cites either of them as binding.

The maintainer accepts the other eleven in one step and decided on 2026-12-27 when each flips: nine
with ticket 12, SEC-gate-jobs-split-declared-checks with the first test of ticket 04, and
API-tree-without-adapter-reports-nothing with the first test of ticket 05. A test whose marker would
move onto a clause that ticket 04 or 05 builds, such as clauses 2 and 7 of
API-gate-runs-the-carried-list or clause 10 of SEC-gate-jobs-split-declared-checks, keeps the old
identifier until that ticket.
