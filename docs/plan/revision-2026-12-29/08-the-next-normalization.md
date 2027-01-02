# Ticket: What the next normalization must fix in accepted text

## What to build

Accepted ADRs change only by a successor or a normalization
(NUC-decisions-are-proposed-then-accepted §6, §8). The take-up of v0.18.0 (#283) and the port of the
template's bash (port-template-bash) left these texts for the next normalization, each named in
its hand-off or found by a design revision. Line numbers are those of `main` at 2095467c.

- **SEC-gates-run-a-released-nuc**, *Enforcement*, line 176 (now SEC-gates-never-run-their-build,
  line 186): `check-gates.sh` skips the pinned hooks "through `.agents/lib/pin.sh`". Template
  release v0.18.0 deleted that library, and the script reads `.githooks/nuc.blobs` itself
  (ad65cd21, *Could not confirm*).
- **API-pre-push-names-uncommitted-paths**, lines 47 and 50, and
  **`API-blob-lists-written-and-pinned`**, line 176 (now API-blob-lists-pinned-at-floor, line
  196): sentences of history that the ADR map of the
  take-up moved to `NUC-hooks-and-index-run-nuc` where the old ADR was meant, such as "carries
  NUC-hooks-and-index-run-nuc as of v0.13.3"; v0.13.3 carried the old ADR. The maintainer left
  them for the normalization on 2026-12-29.
- Lines left short in the middle of a paragraph where the take-up split a line the longer identifier
  pushed past the width (ticket 03): **`SEC-gates-run-a-released-nuc`** lines 32, 40, 64, 128, and
  137, now SEC-gates-never-run-their-build lines 33, 41, 74, 138, and 147;
  **`API-blob-lists-written-and-pinned`** line 14, now API-blob-lists-pinned-at-floor line 15;
  **API-hook-fixups-v0-14-2** line 38;
  **API-pre-push-names-uncommitted-paths** lines 48 and 57.

- **`API-sensors-ported-settings-read-inside`** (now `API-sensors-ported-pass-take-ups`, now
  API-sensors-revision-due-departs): its title repeats word for word the title of
  `API-sensors-ported-settings-through-gh`, the ADR it superseded. So its index row does not say
  what it adds: the two differences from the script its review named (hand-off 557817ce, #296,
  *Unsure*). The design revision of port-template-bash took this entry over.
- **`API-setup-close-names-side-effects`** (now `API-setup-close-removes-budget-list`, now
  API-close-always-removes-budget-list), line 21: its
  *Context* says "The plan is `docs/plan/port-template-bash/`.", a plan its design revision closed
  on 2026-12-30. The fix reads "The plan was …, closed by its design revision".
- **OPS-nuc-tools-governs-the-template**, lines 48 and 61: the row of the former
  NUC-template-learns-from-projects §5 in its clause 1 names as its home
  OPS-template-findings-are-read, now OPS-template-findings-get-answered (hand-off of #312). The
  design revision of take-up-v0-19-0 took this entry over from the review of #312.
- **`API-remap-moves-base-citations`** (now `API-remap-moves-accepted-citations`, now
  API-remap-lists-what-it-leaves), line 64: a quoted former citation in a code span, which the
  take-up of v0.19.0 moved by the map, so its history names NUC-hooks-and-index-run-nuc where the
  old ADR of the hooks stood (#318, *Unsure*). The successor proposed as
  API-remap-moves-accepted-citations (now API-remap-lists-what-it-leaves) restates it right.
- **`API-citations-name-the-clause-home`** lines 63 and 258 (now API-citations-name-homes-in-force,
  which names the file no longer),
  **API-adrs-moved-whole-stay-named** (now API-adr-refs-reads-qualified-homes) lines 49 and 110,
  **API-close-always-removes-budget-list** lines 88 and 289, and
  **`API-upgrade-drops-unchanged-template-tables`** (now `API-upgrade-names-what-it-leaves`, now
  API-upgrade-leaves-clean-merges) lines 128
  and 683 name
  `docs/plan/take-up-v0-19-0/spec.md`, which its design revision deleted on 2026-12-31. The fix
  reads "The plan was …, closed by its design revision".
- **API-release-notes-sum-the-budget** sets aside the item *Standard output* of
  `API-sensors-ported-settings-read-inside` (now `API-sensors-ported-pass-take-ups`, now
  API-sensors-revision-due-departs) for one sensor, a set-aside that
  DEV-own-clauses-change-by-supersession says no later ADR makes. The successor
  superseded that ADR on 2027-01-01 and restated the item. The normalization folds the set-aside
  into the ADR in force that holds the item. The design revision of take-up-findings-v0-19-0 added
  this entry.
- **DEV-own-clauses-change-by-supersession**, lines 34 and 36: the item *Standard output* "now
  stands in" and is named by `API-sensors-join-by-own-adrs`, which API-sensors-revision-due-departs
  superseded on 2027-01-01, the day the DEV ADR was accepted. The review of revision-2027-01-01
  found it.
- **API-remap-lists-what-it-leaves** lines 128 and 430,
  **API-adr-refs-reads-qualified-homes** lines 70 and 170,
  **API-review-binding-passes-take-ups** lines 71 and 214,
  **`API-sensors-ported-pass-take-ups`** lines 68 and 391 (now `API-sensors-join-by-own-adrs`
  68 and 437, now API-sensors-revision-due-departs), and
  **`API-upgrade-names-what-it-leaves`** lines 187 and 854 (at 76c96d7d), now
  API-upgrade-leaves-clean-merges lines 187 and 885, name
  `docs/plan/take-up-findings-v0-19-0/spec.md`, which its design revision deleted on 2027-01-01.
  The fix reads "The plan was …, closed by its design revision".
- **OPS-nuc-tools-governs-the-template**, line 47: the row of the former
  NUC-template-work-is-paced §1 in its clause 1 names as its home
  `OPS-template-releases-keep-a-pace`, which OPS-template-pace-suspended-until-asked superseded on
  2026-12-31; its *Follow-ups* say the home moves there by the supersession.
  **OPS-template-cuts-its-releases**, line 68, says the superseded ADR "decides" the pace. The
  design revision of template-governance found both (lines of `main` at ed0b9f5b).
- **API-budget-silent-on-derived-trees**, clause 3, lines 85 to 87: the budget rules "decide
  NUC-rule-text-is-budgeted §1 and its home" and cite "as `API-citations-follow-the-clause-home §6`
  decides". Since API-citations-name-homes-in-force, accepted on 2027-01-01, they decide the
  `OPS-` home alone and cite it on every tree. The design revision of template-governance found it.
- The accepted ADRs that say "The plan is `docs/plan/template-governance/`", or name a ticket of it
  as work still to come, a plan its design revision closed on 2027-01-01 (lines at ed0b9f5b):
  OPS-nuc-tools-governs-the-template line 31, OPS-template-bash-moves-into-nuc line 31,
  OPS-template-corrects-in-place lines 26 and 76, OPS-template-cuts-its-releases lines 35, 96, and
  104, OPS-template-rule-text-is-budgeted lines 25, 33, and 101,
  OPS-template-pace-suspended-until-asked lines 47, 112, and 114,
  OPS-template-findings-get-answered line 37, API-budget-silent-on-derived-trees line 73,
  API-check-lists-hold-all-gates line 70, and API-release-notes-sum-the-budget line 138. The fix
  reads "The plan was …, closed by its design revision".
- The lines the take-up of v0.19.0 left, listed under *Lines left for the next normalization* in
  the hand-off of #318 (16bde94a): restatements of the `OPS-` homes, the table of moved clauses,
  and history naming the three `NUC-` ADRs that v0.19.0 deleted.
- What the rules that nuc 0.16.15 brought find in accepted text, which kept them off at its pin
  (the comment of the `rules` array in `nuc.toml`). The design revision of nuc-0-16-15 ran both
  on ed0b9f5b and added this entry:
  - **API-budget-silent-on-derived-trees** line 288 names
    `a_project_held_to_the_list_counts_only_the_base` as the test to rename or split, and no file
    defines it now. `traceability/named-tests` fails it as `undefined`.
  - **DEV-mutants-sensor-runs-on-instruction** lines 43 and 45 cite 1ff88b0 and 68deb76, which a
    rebase rewrote; the first is f66cf40a on `main`. `docs/cited-commits` fails them as
    `unreachable`. Its other 60 findings at ed0b9f5b name commits of the template, which ticket 07
    of revision-2027-01-01 takes up; the normalization leaves those citations as they read.
- **API-action-refs-forms-and-owners** lines 36 and 136,
  **API-adr-text-holds-accepted-text** lines 34 and 173,
  **API-applies-paths-stand-in-backticks** lines 35 and 113,
  **API-citations-refuse-repeats-per-block** line 148,
  **`API-cited-commits-reachable`** lines 38 and 123 (now API-cited-template-commits-pass, lines
  39 and 165),
  **API-named-tests-exist-and-cite** lines 41 and 147,
  **API-repo-settings-reads-dependabot** lines 36 and 108,
  **API-review-binding-fails-unbound** lines 26 and 103,
  **`API-sensors-join-by-own-adrs`** lines 96 and 441 (now API-sensors-revision-due-departs, lines
  96 and 465), **`OPS-toolchain-checks-held-as-tables`** line 262 (now
  OPS-toolchain-checks-lint-for-windows, line 298), and
  **SEC-gates-never-run-their-build** line 151 (at ed0b9f5b) name `docs/plan/nuc-0-16-15/spec.md`,
  which its design revision deleted on 2027-01-01. The fix reads "The plan was …, closed by its
  design revision".

A normalization runs only on the human's instruction, through the skill `normalize`. This ticket
holds the list until then; the normalization deletes it.

## Acceptance criteria

- [ ] Given the human's instruction to normalize, when the new series lands, then none of the texts
      above names a deleted file as read, names the successor where history meant the old ADR,
      leaves a line short in the middle of a paragraph, or carries a title that says nothing of
      what it adds to its predecessor.
- [ ] Given the new series, when `nuc check` runs with `traceability/named-tests` named, then it
      reports nothing, and the `rules` array of `nuc.toml` turns the rule on.

## Read first

- Touches: `docs/adr/`, `nuc.toml`
- Skill: `normalize`.

## Blocked by

- None (can start immediately)

## Mode

with the human: only the human orders a normalization. NUC-template-work-is-paced §3 allows one
normalization per minor of the template, after its take-up: the last ran on 2026-12-29 on v0.17.0,
and this repository has taken up v0.18.0, v0.19.0, and v0.20.0 since.
