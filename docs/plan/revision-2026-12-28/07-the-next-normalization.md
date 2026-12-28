# Ticket: What the next normalization must fix in accepted text

## What to build

Accepted ADRs change only by a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6, §8). The work of nuc-0-16-0 left these texts for the
next normalization, each named in a hand-off or found by this revision:

- **SEC-gates-run-a-released-nuc** names `.github/scripts/check-action-refs.sh`, which #259
  deletes, as the example of a script, and `scripts/check-parity.sh` and the parity harness, both
  deleted, as tests of the build in its *Decision* and *Enforcement*. Its *Context* and
  *Alternatives* cite SEC-action-shas-checked-by-nuc (now SEC-action-shas-declared-in-toml).
- **TEST-copies-keep-foreign-identifiers** names the template's deleted bash ADR in a code span as
  its example of a copied identifier (b4d02ad4, *Review*).
- **API-command-line-and-claim-exits (now API-command-line-explains-clauses)** cites the ADR of the
  sections and lanes at the merge base as
  deciding, which API-ready-judges-base-and-main superseded, and
  **API-hooks-pin-matches-sha1-blobs** cites the ADR of the upgrade from v0.16.0, which
  API-upgrade-writes-pin-drops-checks (now API-upgrade-merges-rules-and-setup) superseded in turn
  (b8412544, *Doubts*).
- The "word for word" sentences of **API-ready-judges-base-and-main** and
  **API-rule-comments-width-leaves-vendored (now API-comment-width-rules-per-kind)** undercount the
  clauses they change; clause 5 of API-hooks-pin-matches-sha1-blobs keeps its predecessor's wrap
  (b8412544).
- **API-remap-names-its-differences** counts nine differences in its *Context* and *Consequences*;
  clause 8 lists ten (ac9c6dcd, *Doubts*).
- Seventeen accepted ADRs still name the parity harness, `scripts/check-all.sh`, or the last runner
  in their *Decision*, most as history; a normalization restates each ADR in force alone.
- **SEC-branch-driver-and-identity** says in its committer bullet that the caller's variables that
  move the configuration stay out of every other call; the reads of
  SEC-repository-commands-neutralized-in-submodules pass them too (review of #276).
- **API-pre-push-names-uncommitted-paths**, *The green tree*, answers 0 for a tree of `HEAD` the
  record holds beside any working tree that is not clean. Where the working tree cannot be told
  clean, SEC-repository-commands-neutralized-in-submodules has the checks run and the record
  unread, as `nuc` does; the restatement must say which ADR wins there (f512829a, *Doubts*, 05).

A normalization runs only on the human's instruction, through the skill `normalize`. This ticket
holds the list until then; the normalization deletes it.

## Acceptance criteria

- [ ] Given the human's instruction to normalize, when the new series lands, then none of the texts
      above names a deleted file or a superseded ADR as deciding, and each count matches its list.

## Read first

- Touches: `docs/adr/`
- Skill: `normalize`.

## Blocked by

- None; it waits for the human's instruction.

## Mode

with the human: only the human orders a normalization.
