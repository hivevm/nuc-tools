# Any judgment on nuc.toml blocks the edit of its declared checks

Observed: on 2026-12-28, in the review of milestone 0.16.2 of nuc-0-16-1. Since `nuc upgrade`
decides `nuc.toml` by its parts (API-upgrade-deletes-the-budget-list), the merged file is written
even where a judgment stands on it. The clause *Declared checks* still leaves the checks unedited
where `nuc.toml` carries any judgment of an earlier reason: a `both` on `minimum` alone, or a
`setup` on an unrelated setup table, among them. A check that names a file the release deletes
then stays, and the gate fails after the take-up until it is edited by hand; the sentence that
names those checks is appended to every such judgment.

The fix: only a `both` on the rest of the file blocks the edit, the one judgment under which the
file written is the project's text with changes nuc did not merge. That changes the clause of an
accepted ADR and so asks for an ADR that supersedes API-upgrade-deletes-the-budget-list; the
maintainer kept the clause for 0.16.2.
