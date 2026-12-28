# github/check-lists counts an entry of a subset of a script's rules as its port

Observed: on 2026-12-28, in the review of milestone 0.16.2 of nuc-0-16-1. The list of v0.17.0 runs
the rules of `scripts/check-docs.sh` without `docs/check-lists` (API-gate-runs-lists-per-release).
So that a workflow under `not_gates` that runs the script stays held, `ported_by` in
`src/rules/github_check_lists.rs` counts an entry of rules as porting a script where it runs some of
the script's rules and no others. The tables of today are disjoint, so the reading is right; but a
later entry that carries a few rules of another script would hold that script without a word.

The fix: match the entry of the list of v0.17.0 by its label, or by the entry of v0.16.0 it comes
from, instead of by a subset of rules. The maintainer kept the subset for 0.16.2.
