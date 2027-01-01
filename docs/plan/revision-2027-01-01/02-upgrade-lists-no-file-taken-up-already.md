# Ticket: `nuc upgrade` lists no `both` file that the project has taken up already

## What to build

`nuc upgrade` lists a file as `upgrade/file:both` wherever the template and the project each
changed it since the old tag. The take-up of v0.20.0 in this repository (#329, hand-off 36386601)
listed three such files. Two of them needed no work:

- `README.md`: the template changed only its `Template release` line, which the plan of
  `nuc upgrade` writes itself. The template moves that line in every release, so every take-up
  lists the README.
- `.devcontainer/devcontainer-lock.json`: the printed `git merge-file` exited 0, and its output
  equalled the project's file byte for byte. The project had locked the new `nuc` already, and
  its lock differs from the template's only by a Feature of its own.

Each such line costs the session one merge to find that nothing is to do. A derived project
carries a README of its own, so it meets the first at every take-up. It meets the second wherever
its lock holds a Feature the template's lacks and it raised `nuc` before the take-up, as the notes
of v0.20.0 ask.

Have `nuc upgrade` leave out a `both` file where the three-way merge of the old tag's file, the new
tag's file, and the file as the plan leaves it is clean and equals the file as the plan leaves it.
The merge runs on blobs and writes nothing, as the printed command does. For `README.md`, the file
as the plan leaves it carries the new release line. A merge with a conflict, and one whose result
differs, stay judgments, as today.

This changes the item *Output* of API-upgrade-names-what-it-leaves. It also changes its sentence
"`nuc upgrade` merges nothing itself", and the line of its *Out of scope* that keeps a three-way
merge by `nuc` a later candidate: the merge that decides the listing takes up part of that
candidate, though it writes nothing. A change of its clause is a supersession
(DEV-own-clauses-change-by-supersession), so a successor ADR decides it first. The successor also
weighs its alternative: listing such a file under a reason of its own, such as `taken`, in place of
leaving it out.

## Acceptance criteria

- [ ] Given a project whose README differs from the template's, and a template that changed only
      the release line between the tags, when `nuc upgrade` runs, then it lists no judgment for
      `README.md` and moves the line, and it exits 0 where nothing else is listed.
- [ ] Given a project whose Dev Container lock holds the template's new entry and one Feature of
      its own, when `nuc upgrade` runs, then it lists no judgment for the lock.
- [ ] Given a file both sides changed on the same line in two ways, when `nuc upgrade` runs, then
      it lists `upgrade/file:both` with the merge command, as today.
- [ ] Given the change, when it lands, then an accepted successor of
      API-upgrade-names-what-it-leaves decides it, and the contract tests of `nuc upgrade` that
      change each carry their reason.

## Read first

- Touches: `src/upgrade.rs`, `src/shell/upgrade.rs`, `tests/contract/upgrade_leaves.rs`,
  `tests/contract.rs`
- ADRs: API-upgrade-names-what-it-leaves, DEV-own-clauses-change-by-supersession (proposed),
  SEC-git-transport-on-users-route.
- Conventions: *A git command a port adds is tried against the repository's own commands*.
- Skill: `propose-adr` for the successor.

## Blocked by

- None (can start immediately)

## Mode

with the human: the change needs a successor ADR, which only the human accepts.
