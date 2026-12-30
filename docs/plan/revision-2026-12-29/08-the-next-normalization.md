# Ticket: What the next normalization must fix in accepted text

## What to build

Accepted ADRs change only by a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6, §8). The take-up of v0.18.0 (#283) and the port of the
template's bash (port-template-bash) left these texts for the next normalization, each named in
its hand-off or found by a design revision. Line numbers are those of `main` at 2095467c.

- **SEC-gates-run-a-released-nuc**, *Enforcement*, line 176: `check-gates.sh` skips the pinned
  hooks "through `.agents/lib/pin.sh`". Template release v0.18.0 deleted that library, and the
  script reads `.githooks/nuc.blobs` itself (ad65cd21, *Could not confirm*).
- **API-pre-push-names-uncommitted-paths**, lines 47 and 50, and
  **API-blob-lists-written-and-pinned**, line 176: sentences of history that the ADR map of the
  take-up moved to `NUC-hooks-and-index-run-nuc` where the old ADR was meant, such as "carries
  NUC-hooks-and-index-run-nuc as of v0.13.3"; v0.13.3 carried the old ADR. The maintainer left
  them for the normalization on 2026-12-29.
- Lines left short in the middle of a paragraph where the take-up split a line the longer
  identifier pushed past the width (ticket 03): **SEC-gates-run-a-released-nuc** lines 32, 40,
  64, 128, and 137; **API-blob-lists-written-and-pinned** line 14;
  **API-hook-fixups-v0-14-2** line 38; **API-pre-push-names-uncommitted-paths** lines 48 and 57.
- **API-own-citations-follow-the-successor**: its *Context* says that this repository's record
  lacks the successor and that the source spells the successor in two parts; since #283 the
  record holds the successor and the source spells the old ADR in two parts. Its *Follow-ups*
  name the coverage of the successor, which #283 landed, and the wording of `hooks/pin`
  (ticket 04). A restatement states the ADR as it stands in force.

- **API-sensors-ported-settings-read-inside**: its title repeats word for word the title of
  API-sensors-ported-settings-through-gh, superseded by API-sensors-ported-settings-read-inside.
  So its index row does not say what it adds: the two differences from the script its review named
  (hand-off 557817ce, #296, *Unsure*). The design revision of port-template-bash took this entry
  over.
- **API-setup-close-names-side-effects**, line 21: its *Context* says "The plan is
  `docs/plan/port-template-bash/`.", a plan its design revision closed on 2026-12-30. The fix
  reads "The plan was …, closed by its design revision".

A normalization runs only on the human's instruction, through the skill `normalize`. This ticket
holds the list until then; the normalization deletes it.

## Acceptance criteria

- [ ] Given the human's instruction to normalize, when the new series lands, then none of the texts
      above names a deleted file as read, names the successor where history meant the old ADR,
      leaves a line short in the middle of a paragraph, or carries a title that says nothing of
      what it adds to its predecessor.

## Read first

- Touches: `docs/adr/`
- Skill: `normalize`.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the human orders a normalization. NUC-template-work-is-paced §3 allows one
normalization per minor of the template, after its take-up: the last ran on 2026-12-29 on v0.17.0,
and this repository has taken up v0.18.0 since.
