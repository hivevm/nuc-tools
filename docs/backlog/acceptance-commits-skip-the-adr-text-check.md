# An acceptance commit with an `ADR map:` line skips the check of accepted ADR text

Observed: on 2026-12-18, the review of the whole branch `feat/nuc-v0-13` after its rebuild.
`scripts/check-adr-text.sh` skips every commit whose message holds a line that reads `ADR map:`
alone. `docs/CONVENTIONS.md` reserves that line for a normalization and for a take-up of a template
release. The two acceptance commits of `nuc-v0-13`, of the three ADRs of ticket 19 and of the gate
and sensors ADRs, carry the line above the map of the citations they move. So the check read
neither. The practice predates the branch: 4aca1e6, b831eb0, and 782ba77 on `main` carry the line
too.

Nothing slipped in this time. The review checked by hand that both commits change only the Status
and Date lines of `docs/adr/*.md` besides the index. It re-made each without the line by
`git commit-tree`, with the same tree and parent, and the check passed on both: "5 changes ... each
a flip" and "4 changes ... each a flip".

Since ticket 06 of the revision of 2026-12-15, the skip covers both parts of the check: an
acceptance commit with the line is read neither for `[adr-text/accepted:changed]` nor for
`[adr-text/status:named]`. An acceptance that moves citations and adds a line naming another ADR
by a status that moves, such as "its proposed successor", passes unread. The decision below covers
both parts.

The fix: decide with the human, either:

- an acceptance commit writes its map under another heading, such as `Map:`, so that the check
  reads it; the `propose-adr` skill names the heading;
- or the check narrows its exemption, such as to the paths the map names.

Where: `scripts/check-adr-text.sh`, `docs/CONVENTIONS.md`, `.agents/skills/propose-adr/`.

Drafted: 2026-12-18
