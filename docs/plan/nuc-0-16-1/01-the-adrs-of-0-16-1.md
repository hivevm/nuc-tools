# Ticket: The ADRs of 0.16.1

## What to build

Milestone 0.16.1. Propose, through `propose-adr`, every ADR the tickets of 0.16.1 need, each after a
round of questions with the human, and have the batch read in one fresh review:

- a successor of OPS-feature-in-hivevm-features: from 0.16.1 on, the tag `vX.Y.Z` names the commit
  that carries `release/pinned/`, so a SHA pin that Dependabot moves keeps installing (#252, way 1).
  The tags of earlier releases stay. It decides how the release workflow gets from the human's tag
  to that commit. It answers the two clauses it moves: that the release tag is interface that
  changes only with a major, and that `vX.Y.Z` names the source commit the attestation names; it
  says what the attestation names from 0.16.1 on, and how a verifier gets from the tag to it;
- a successor of API-shims-cite-checks-adr: only with a dirty working tree, the pre-push hook runs
  the gate on the tree of the pushed head in a temporary worktree inside the repository's git
  directory, and keeps the result by that tree; a clean tree runs as today (#255, option 1). It
  decides whether the shim or `nuc` makes the worktree, and what the refusal says;
- the command that writes a blob list from the tree, the blob list of the base in the template, and
  the fix `docs/base-blobs` prints (#256). It decides the command's name and whether it supersedes
  API-command-line-and-claim-exits;
- a successor of API-upgrade-keeps-sourced-libraries: `nuc upgrade` writes `.githooks/nuc.blobs`
  with the hooks it writes, drops a declared check whose run names only files the release deletes
  and the deleted paths from a run, lists what it cannot, and reads `source` after `&&`, `||`, `;`,
  `then`, and `do`, and across a line continuation. Inside a heredoc or a string the reader takes
  the line as a `source` today, which errs toward keeping; the ADR says whether that stays. This was
  ticket 02 of the revision of 2026-12-28. Its evidence: the hand-off of #253 (b8412544, *Doubts*)
  names it a candidate for 0.16.1, and its review needed three rounds on the sourced libraries, each
  finding a form the reader missed (d8221dd1, 523438df);
- a successor of API-rule-comments-width-leaves-vendored: the comments of `.py` (`#` lines and
  docstrings) and `.proto` (`//` and `/* */`), and every line of `.github/workflows/*.yml`, are held
  to the width by new rules (#251);
- a successor of ARCH-rules-git-gate-runs-bash (#218). Clause 2 says the template keeps such rules
  in its bash, which no release from the floor on ships. Clause 6 lets `src/shell/gate.rs` start
  bash for each line of the runner it does not run in-process, yet no tree from the floor on carries
  the runner, and `src/shell/gate.rs` starts only the programs of declared checks. The successor
  ports `shell/sed-in-place` and `shell/grep-q-pipefail`, and says that `shell/root` and
  `shell/bash-floor` are not ported, since no release ships the library they ask for, and what a
  project does for them. This was ticket 04 of the revision of 2026-12-28.

Each new rule of 0.16.1 runs as `comments/width` does: from an entry of the list `nuc` carries,
shown as skipped while `nuc.toml` leaves its rules off (API-rule-comments-width-leaves-vendored §8,
API-rules-read-the-carried-list §3). The ADRs of the rules decide which entry, new or existing, each
joins.

## Acceptance criteria

- [ ] Given each ADR, when it is proposed, then `nuc check` passes and the plain-rules sensor names
      no long sentence in it.
- [ ] Given the successor of OPS-feature-in-hivevm-features, when it is proposed, then it states
      what becomes of the clause that the release tag changes only with a major, and what the
      attestation names.
- [ ] Given the successor of API-upgrade-keeps-sourced-libraries, when it is proposed, then it lists
      each form of `source` read and each form left, with a case of each, the heredoc and the string
      among them.
- [ ] Given the successor of ARCH-rules-git-gate-runs-bash, when it is proposed, then no clause
      names a process or a file that no tree from the floor on has, and its *Enforcement* names a
      test that `src/shell/gate.rs` starts only resolved programs of declared checks.
- [ ] Given the ADRs of the new rules, when they are proposed, then each names the entry of the
      carried list its rules run from, and that the entry is skipped while `nuc.toml` leaves them
      off.
- [ ] Given the batch, when one fresh review has read it, then its findings are answered before the
      stop.
- [ ] Given the maintainer's acceptance of the batch, when the ADRs flip, then the ADRs they
      supersede flip in the same change, and the citations move as `propose-adr` section 5 says.

## Read first

- Touches: `docs/adr/`, `docs/adr/README.md`
- ADRs: OPS-feature-in-hivevm-features, API-shims-cite-checks-adr, NUC-hooks-run-nuc,
  NUC-base-is-fixed, API-command-line-and-claim-exits, API-upgrade-keeps-sourced-libraries,
  API-rule-comments-width-leaves-vendored, ARCH-rules-git-gate-runs-bash, in full;
  API-rules-read-the-carried-list and API-gate-runs-the-carried-list on the entries of the list
- Issues: #252, #255, #256, #251, #218, and the comment on #236 about declared checks of deleted
  files
- The hand-off of #253: b8412544
- The procedure: `.agents/skills/propose-adr/SKILL.md`

## Blocked by

- None (can start immediately)

## Mode

with the human: it proposes every ADR of its milestone, each after a round of questions with the
human, has them read in one fresh review, and stops once for the maintainer's acceptance of the
batch. The code tickets of the milestone follow without a further stop.
