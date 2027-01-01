# API-upgrade-leaves-clean-merges: `nuc upgrade <tag>` takes up a template release from v0.19.0 on into the working tree, from the old release, the new release, and the project's `HEAD`, writing what three trees decide, deleting the template's budget list from a derived tree, dropping a check table the release drops and the project kept, leaving out a file both sides changed whose three-way merge leaves it as the plan leaves it, and listing every other change as a finding, the merge command of a file both sides changed, an Action pin below the minimum, a kept library no table lints, and each line that names a deleted path among them

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc upgrade` command, its source in the shell and in the core, the template tags it reads, the files it writes and deletes, the `rules` array and the `minimum` of `nuc.toml` it merges, the `[[check]]` tables of `nuc.toml` it edits, drops, or moves to its end, the hooks' blob list it writes, its `upgrade/` rules and keys, and its refusals, the paths of the template's own plan and backlog it leaves out, the setup parts it leaves out of a tree without `TEMPLATE-SETUP.md`, the budget list `docs/budget.txt` it deletes from such a tree, the merge command its judgment of a file both sides changed names, the three-way merge it runs on blobs to decide whether it lists such a file, the pins of `hivevm/nuc-tools` it reads under `.github/workflows/`, and the lines of the project it reads for a path the release deletes
- **Supersedes:** [API-upgrade-takes-up-from-floor](API-upgrade-takes-up-from-floor.md)

## Context

G-4 asks that a project taking up a template release run `nuc upgrade`, which applies the
mechanical migrations and lists what needs judgment.

Without `nuc upgrade`, a maintainer takes up a release by hand, in the steps of
[NUC-releases-are-semver-tags §6](NUC-releases-are-semver-tags.md) and section 7 of the normalize
skill. The maintainer fetches the tag into `refs/template/<tag>`. The base is replaced: the `NUC-`
files, `AGENTS.md`, and the blob list ([NUC-base-is-fixed §2](NUC-base-is-fixed.md)). Then come "the
other files the release notes name", the release line, and the citations a re-cut moves. The notes
name the other files in prose, written by the maintainer of the template for each release. A project
that skips releases reads the notes of each. The map of a re-cut stands in prose too
([NUC-releases-are-semver-tags §7](NUC-releases-are-semver-tags.md)).

Most of a take-up needs no prose. A project never edits its base
([NUC-base-is-fixed §1](NUC-base-is-fixed.md)), so the new base replaces it outright. Any other
file the project left as its release had it is the template's alone. The project takes the new
release's copy, adds a file the release adds, and drops one it removes. The two template tags and
the project's tree decide that per path, as git decides the trivial cases of a three-way merge.
Only a path both sides changed, a citation whose clause the new release lacks, and the notes of a
skipped release need a human.

Forces from the record:

- [API-command-line-explains-clauses](API-command-line-explains-clauses.md) holds every command of
  `nuc` to one output and to the exit codes 0, 1, and 2. A judgment is a finding: a file, often a
  line, and a reason. It fits that contract as it stands, unlike the report of `nuc measure` or
  `nuc sense`.
- [ARCH-rules-hooks-plans-with-findings](ARCH-rules-hooks-plans-with-findings.md) keeps every
  decision in a pure function and every effect in `src/shell/`.
- [API-toml-minimum-rules-workflows](API-toml-minimum-rules-workflows.md) reads the release a
  project carries from its `Template release` line, and stops `nuc` where `nuc.toml` is missing. It
  leaves how `nuc upgrade` moves a project between releases to G-4. So this ADR decides how
  `nuc upgrade` judges a `nuc.toml`, and that ADR decides every other command.
- [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md) and
  [SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md)
  bind every git `nuc` spawns. `nuc` runs no command the repository configures (Q-7).
- `nuc` reaches no network in checks and hooks (Q-11). It writes only inside the repository (Q-8)
  and reads nothing outside it (Q-12). It acts on no other repository (Q-9).
- [DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md) keeps the code with effects with the
  maintainer. `nuc upgrade` is the command that writes many files of a project's tree.
- [API-floor-at-v0-19-0](API-floor-at-v0-19-0.md) has `nuc` decide template releases from v0.19.0
  on. A project on v0.16.0 to v0.18.0 takes up v0.19.0 with `nuc` 0.16.15. The base has the same
  shape in every release from v0.19.0 on: `docs/adr/NUC-*.md`, `docs/adr/NUC.blobs`, and
  `AGENTS.md`. Every such release carries a `nuc.toml`, but a project may have dropped its own.

What the take-ups of this repository and of the template's projects found, each decided by the
maintainer:

- **The template's own work.** `nuc upgrade` once wrote each path a release adds into the project,
  the template's `docs/plan/` and `docs/backlog/` included (nuc-tools#231). A plan is the template's
  unfinished work, and a backlog entry records a finding about the template; neither is a project's
  to take up. [NUC-large-work-is-planned §2](NUC-large-work-is-planned.md) places the plan under
  `docs/plan/`, and [NUC-large-work-is-planned §7](NUC-large-work-is-planned.md) the backlog under
  `docs/backlog/`. The template preferred, on #231, that `nuc upgrade` write no path there and list
  each (2026-12-26).
- **Citations in pinned hooks.** Where the project and the new release both changed
  `.githooks/nuc.blobs`, the plan leaves the project's list. A hook the plan writes from the new
  release would then be read for its citations. A judgment there asks for a change to a file that
  `hooks/pin` holds to the release's shim byte for byte. The review of ticket 08 of nuc 0.16.0 found
  it (2026-12-27).
- **Sourced files.** A project's own scripts often source a library of the template: 174 scripts
  in the ten projects that carry `nuc.toml` source `.agents/lib/` (nuc-tools#254), 30 of them in
  this repository. The template deletes each file of `.agents/lib/` that no script of its own still
  sources. The take-up of v0.15.0 here deleted two libraries under this repository's scripts, and
  only the gate's failures named them (2026-12-25). The review of #253 then needed three rounds on
  the forms of `source` the reader missed (d8221dd1, 523438df). The maintainer decided on
  2026-12-28 to read more forms, and to let a line in a heredoc or a string still count, which errs
  toward keeping a file.
- **The hooks' list.** `nuc upgrade v0.17.0` in ticket 13 of nuc-0-16-0 wrote the five hooks of the
  release, and listed `.githooks/nuc.blobs` as `upgrade/file:both`. The list follows from the hooks
  it writes: their release, their blobs, and the `hook/` rules of that release. The session wrote
  it by hand, or `hooks/pin` fails.
- **The declared checks.** A release that deletes a file leaves each check `nuc.toml` declares on
  that file in place, and the gate then runs a check on a file that is gone. On
  hivevm/nuc-tools#236 the template named the case: a release deletes three files of `claim.sh`,
  which this repository's `nuc.toml` named in a table of its own and in the ShellCheck check. A
  review found that the script after an interpreter cannot be told by text alone, as options with
  values show. So a run whose program is an interpreter is listed for the hand and not edited.
- **The `rules` list.** On 2026-12-25 `nuc upgrade v0.15.0` listed `nuc.toml` as
  `upgrade/file:both` and left the `rules` list as it was, so `nuc check` ran the old list until the
  session merged it by hand. A project changes `nuc.toml` almost always, and the template changes
  its own at nearly every release. The `rules` array is a set in an order: a rule is in it or not.
  No rule is changed by both sides in two ways, so a three-way merge of membership has no conflict
  (ticket 12 of nuc-0-16-1). `minimum` is one value. This repository raised it to 0.16.1, and
  v0.17.0 names 0.15.0. A merge as a scalar keeps the project's value where only the project
  changed it.
- **The setup parts.** On the same day the take-up wrote `.agents/skills/setup-project/`,
  `.github/scripts/setup.sh`, and `.github/scripts/test-setup.sh` into this repository, which has no
  `TEMPLATE-SETUP.md`. The notes of the release say that a set-up project deletes them, and the
  session deleted them by hand. The `nuc.toml` of v0.17.0 says that each table whose label starts
  with "Setup " goes with the setup-project skill, and that the close of the setup removes it. The
  maintainer decided on 2026-12-28 that the setup parts are a fixed class of paths, as the
  template's own work is.
- **The budget list.** `docs/budget.txt` counts the words of the template's rule text. The take-up
  decides it as every other path. Where the project kept the old release's list, the plan writes
  the new release's. Where the project edited or deleted it, and the release changed it, the path
  is a judgment. From `nuc` 0.16.10 on, the budget rules report nothing on a tree without
  `TEMPLATE-SETUP.md` (clause 4 of API-budget-silent-on-derived-trees). So the list stays there
  unread, a count of text the project may not edit.

Template release v0.19.0 moves the ratchet to OPS-template-rule-text-is-budgeted and deletes the
template's budget ADR, `docs/adr/NUC-rule-text-is-budgeted.md`. Up to v0.18.0, clause 2 of that
file bound a project: the list belongs to the template, and a take-up replaces it. So
API-upgrade-names-what-it-leaves had a take-up to a release that still held that file replace the
list, and one to a release without it delete the list.

API-budget-silent-on-derived-trees bears on the list twice, and both stay true:

- its clause 11 refuses `nuc budget --lower` on a derived tree, since the list is the template's,
  which a take-up replaces. Up to v0.18.0 a take-up still replaces it. From v0.19.0 on no list
  remains, and the refusal keys on `TEMPLATE-SETUP.md` as before;
- its Out of scope leaves the list itself, "which is to leave derived projects with the take-up of
  v0.19.0". This ADR takes that up, from that release on and no earlier.

OPS-template-rule-text-is-budgeted is not set aside. Its *Applies to* names the budget list of
hivevm/nuc, and its Out of scope leaves the derived tree to an ADR of this repository. So it binds
the template's tree alone, which keeps its list.

The maintainer decided on 2026-12-31, as decision 3 of `docs/plan/take-up-v0-19-0/spec.md`, that
the take-up deletes the list, writes none, and lists no judgment for it. Then
API-upgrade-merges-rules-and-setup decided the rule for every other path. Its successor,
API-upgrade-deletes-the-budget-list, restated it whole and added the item *The budget list*.

What a trial take-up of v0.19.0 found, on hivevm/nuc#211, on a copy of a derived project on
v0.18.0 with `nuc` 0.16.10:

- **The tables the release drops.** v0.18.0 declares two `[[check]]` tables of its own beside its
  setup tables: "Repository settings sensor self-test (adapter)" and "ShellCheck". v0.19.0 declares
  none and rewrites the comment above where they stood. The project kept both tables as v0.18.0
  had them, and added tables of its own. So its rest of `nuc.toml` differed from the old release's,
  and the new release's did too. `nuc upgrade` merged the rules and the minimum and listed the
  rest as `upgrade/file:both`. That judgment kept the item *Declared checks* from editing the file.
  Both tables stayed and still ran the deleted `.github/scripts/test-sensor-repo-settings.sh`, and
  ShellCheck on deleted files. The notes of v0.19.0 said that `nuc upgrade` drops them.
- **The template's own work the project lacks.** v0.19.0 deletes five files under `docs/backlog/`.
  The project had no `docs/backlog/`. `nuc upgrade` listed each file as `upgrade/file:template`, a
  deletion to take up by hand. Five of the 46 judgments of the run asked for nothing.

A review of 2026-12-28 had found a related defect, kept in the backlog since. Any judgment on
`nuc.toml` kept the item *Declared checks* from editing it. A `both` on `minimum` alone, or a
`setup` on an unrelated setup table, was enough. Only a `both` on the rest leaves the project's
text with changes `nuc` did not merge.

Every project with a check of its own meets the first case. A take-up from v0.19.0 on meets no
table the release adds: OPS-template-bash-moves-into-nuc §4 has the template add no script, and
v0.19.0 declares no table. So a table the release drops is the case left to decide.

The maintainer decided on 2026-12-31, in the comment on hivevm/nuc#211, that `nuc` 0.16.12 drops a
template table that it finds unchanged. It lists no deletion of a file that the project lacks. Both
change clauses of API-upgrade-deletes-the-budget-list. A project changes an ADR in force only by a
successor (NUC-decisions-are-proposed-then-accepted §6). The maintainer's rule of 2026-12-27 makes
such a change a supersession that restates the old ADR whole. So
API-upgrade-drops-unchanged-template-tables restated API-upgrade-deletes-the-budget-list whole,
with three changes: the items *The template's own work*, *`nuc.toml`*, and *Declared checks*. Its
item *Citations* also read only the identifiers the old release holds.

The take-ups of v0.19.0 in derived projects, with `nuc` 0.16.12, then filed five findings on
`nuc upgrade`:

- hivevm/nuc#217: a judgment `both` names the `git diff` between the two tags and leaves the
  merge to the session. A three-way merge by `git merge-file`, the old tag as its base, applied
  most hunks of four such files. Only 9 hunks conflicted. The session had to know the command.
- hivevm/nuc#213: the take-up raised the `minimum` of `nuc.toml`, but not the pin of the nuc
  Action. The workflow pinned `hivevm/nuc-tools` by its SHA, with a version comment two patches
  below the new `minimum`. The first run of CI would have refused it with `[config/toml:old]`.
  Neither the notes nor `nuc upgrade` named the pin.
- hivevm/nuc#214: `nuc upgrade` kept a file of `.agents/lib/` that an own script sources, as the
  item *Sourced files* says. The same run dropped the table "ShellCheck", the only one that linted
  that file. Nothing said so. The stale comment above the dropped tables is its second part.
- hivevm/nuc#222: the release deletes a script, and the project still named it in three files of
  its own. One was the *Enforcement* of an accepted ADR. A hand `git grep` found them, since the
  names stood in code spans and comments.
- hivevm/nuc#224: over eight take-ups of one project, the first reviews found three must-fix
  findings and four lesser ones of this class. Each was a mention of a path the release removed,
  in the project's guide, overview, workflow comments, or code owners.

The maintainer decided on 2027-01-01, in decisions 1, 7, and 8 of
`docs/plan/take-up-findings-v0-19-0/spec.md`:

- the judgment of a `both` file names the ready `git merge-file` command, with the old tag as its
  base. `nuc upgrade` then merged nothing itself. A three-way merge by `nuc` stayed a later
  candidate;
- `nuc upgrade` lists, as a judgment, a reference to `hivevm/nuc-tools` whose version comment is
  older than the new minimum. No check of the gate is added;
- one new key lists each line outside the template's files that names a path the release deletes.
  A move is a deletion here. Lines of an accepted ADR are listed apart;
- hivevm/nuc#214 gets a key of its own. The stale comment is hand work, and no code changes for
  it.

The host adapter holds what reads `.github/` (NUC-host-is-an-adapter §2). A tree without `.github/`
reports nothing of it (API-tree-without-adapter-reports-nothing). So the pin is read only where
the tree holds `.github/`.

A project ADR in force changes only by a successor (NUC-decisions-are-proposed-then-accepted §6).
That clause lets a take-up move a citation of a `NUC-` clause in it, and no mention of a path. So
the judgment on its line says that the ADR changes only by a successor, or keeps the line as
history.

API-upgrade-names-what-it-leaves restated API-upgrade-drops-unchanged-template-tables whole, as
DEV-own-clauses-change-by-supersession §1 asks. It changed the items *Sourced files*, *Output*, and
its *Out of scope*. It added the items *The Action pin* and *Named paths*.

**The floor.** API-floor-at-v0-19-0 raises the floor of `nuc` to template release v0.19.0, from
`nuc` 0.19.0 on. Each refusal of a tree of v0.16.0 to v0.18.0 names `nuc` 0.16.15, which takes
such a tree up to v0.19.0. The releases `nuc` 0.19.0 knows, v0.19.0 and v0.20.0, both lack
`docs/adr/NUC-rule-text-is-budgeted.md` and ship `docs/budget.txt`. So the test of the new
release for that file decides nothing for a take-up whose old release is v0.19.0 or later.

API-upgrade-takes-up-from-floor restated API-upgrade-names-what-it-leaves whole, as
DEV-own-clauses-change-by-supersession §1 asks. What the floor changed:

- the title: a take-up from v0.19.0 on;
- the item *The budget list*: it decides the list on every tree without `TEMPLATE-SETUP.md`, and no
  longer reads whether the new release holds the budget ADR. Its last bullet loses the case of a
  release that holds it;
- the item *Output*: the text of `upgrade/file` no longer names a release without the budget ADR;
- the reasons `old` and `floor` of the item *Exit codes*: the earliest old release is v0.19.0, and
  each names `nuc` 0.16.15;
- the *Out of scope*: a take-up from before v0.19.0 is the work of `nuc` 0.16.15;
- the Enforcement: the refusal `old` on a tree of v0.18.0, and the budget list without a release
  that holds its budget ADR.

**The files taken up already.** The take-up of v0.20.0 in this repository (#329, hand-off
36386601) listed three files as `upgrade/file:both`. Two of them needed no work:

- `README.md`: the template changed only its `Template release` line. The plan moves that line
  itself. The template moves the line in every release, so every take-up listed the README.
- `.devcontainer/devcontainer-lock.json`: the printed `git merge-file` exited 0. Its output equalled
  the project's file byte for byte. The project had locked the new `nuc` already. Its lock differs
  from the template's only by a Feature of its own.

Each such line cost the session one merge to find that nothing was to do. A derived project carries
a README of its own, so it meets the first case at every take-up. It meets the second wherever its
lock holds a Feature the template's lacks and it raised `nuc` before the take-up, as the notes of
v0.20.0 ask.

The maintainer decided on 2027-01-01, in ticket 02 of `docs/plan/revision-2027-01-01/`, that
`nuc upgrade` leaves out such a file. The merge that decides it runs on blobs and writes nothing,
as the printed command does. A merge with a conflict, and one whose result differs, stay judgments.

This changes three clauses of API-upgrade-takes-up-from-floor: the item *Output*, its sentence
that `nuc upgrade` runs no merge, and the line of its *Out of scope* that keeps a three-way merge
by `nuc` a later candidate. The merge that decides the listing takes up part of that candidate,
though it writes nothing. So this ADR restates API-upgrade-takes-up-from-floor whole, as
DEV-own-clauses-change-by-supersession §1 asks. What it changes:

- the title and the *Applies to*: a file whose merge leaves it as it is, left out;
- the Context, the Alternatives, the Sources, and the Consequences: the case of #329;
- the item *Clean merges*, new: the merge that decides whether a `both` file is listed;
- the item *Output*: the sentence that `nuc upgrade` runs no merge, and a path left out;
- the *Out of scope*: a merge by `nuc upgrade` that writes a file stays a later candidate;
- the Enforcement: the cases of the ticket, and a row of `tests/isolation.rs` that reaches the
  merge.

## Decision

We will have `nuc upgrade <tag>` decide a take-up purely from three trees and write it into the
working tree once no refusal stands. The trees are the old release's, the new release's, and the
project's `HEAD`. Each change it cannot decide is a finding.

- **Inputs:**
  - The old release is the tag the first `**Template release:**` line of `README.md` names. The new
    release is the argument. Each is a tag `vX.Y.Z` as
    [NUC-releases-are-semver-tags §1](NUC-releases-are-semver-tags.md) forms it.
  - Each is read from `refs/template/<tag>`, which must be an annotated tag object whose tag name
    is `<tag>`. The maintainer fetches it as section 7 of the normalize skill says. `nuc` fetches
    nothing. The refusal of a missing ref names the fetch command to run.
  - The project's files are read from `HEAD`. The run refuses a working tree or an index that
    differs from `HEAD`, an untracked file that is not ignored included. It reads them under the
    neutralized filters as `nuc sense` does, with optional locks off.
  - Where the project has a `nuc.toml`, `nuc upgrade` reads it as `nuc check` does. A project
    without one has no minimum to judge.
  - Where the new release ships a `nuc.toml`, the run refuses when it names a `minimum` above the
    running version (G-5). It refuses too where this `nuc` cannot read it, which a newer one may.
    A release without one asks for no minimum.
  - Every blob the plan writes is read before the first write.
- **The base:** `AGENTS.md`, `docs/adr/NUC.blobs`, and each `docs/adr/NUC-*.md` take the new
  release's entry, whatever the project's regular file holds. A `NUC-` file the new release lacks
  is deleted.
- **Every other path** is decided by its entry, mode and blob, in the three trees. A missing entry
  equals a missing one. The first case that holds decides:
  - the new release's entry equals the old's: nothing;
  - the project's entry equals the new release's: nothing;
  - the project's entry equals the old release's: the path takes the new release's entry, or is
    deleted where the new release lacks it;
  - any other case is a judgment.
- **Sourced files:** the rule for every other path, or the item *The budget list*, may delete a
  file that an own script sources.
  Such a file is kept. Each line that sources it is a judgment at its `file:line`.
  - An own script is a file of the tree as the plan leaves it, with a path that ends in `.sh`. The
    new release has no file at that path.
  - A line ending in `\` is joined to the next one, and so on, before it is read. The judgment
    stands at the line that holds the word `source` or `.`.
  - A line is split into commands. A command starts the line, after its indentation, and follows
    each `&&`, `||`, and `;` of it. A command whose first word is `then`, `do`, `else`, or `{` is
    read from its next word.
  - The split reads no quote, heredoc, or comment. A line inside a heredoc or a string that reads as
    a `source` counts. So does a command after a separator inside a string or a comment. The reader
    errs toward keeping a file.
  - A command sources a file where its first word is `source` or `.` and its next word resolves to
    that file's path. The word resolves in three forms:
    - a path from the root of the tree;
    - a path behind `"$(dirname "${BASH_SOURCE[0]}")/"`, from the script's directory;
    - a path behind `"$ROOT/"` or `"${ROOT}/"`, from the root.
  - Quotes around the word are dropped, and `.` and `..` components are folded.
  - A word of any other form is not resolved, and sources no file.
  - The forms read, a case of each, with `L` for `.agents/lib/root.sh`:
    - at the start of a line: `source L`;
    - after `&&`: `cd "$ROOT" && source L`;
    - after `||`: `[[ -n "$X" ]] || . L`;
    - after `;`: `set -e; source L`;
    - after `then`: `if [[ -f L ]]; then source L; fi`;
    - after `do`: `for x in a; do . L; done`;
    - after `else`: `if [[ -n "$X" ]]; then :; else source L; fi`;
    - after `{`: `{ source L; }`;
    - across a line continuation: `source \` with `  L` on the next line, and `true && \` with
      `source L` on the next line;
    - inside a heredoc: the line `source L` between `cat <<EOF` and `EOF`;
    - inside a string: `echo "a; source L"`, and the line `source L` inside a string that spans
      lines;
    - after a separator in a comment: `: # a; source L`.
  - A kept file may lose its lint. A check table of the project's `HEAD` may name the file, and
    the plan may leave that table out of the `nuc.toml` it writes. The item *The tables the release
    drops* and the item *Declared checks* leave a table out. The kept file is then a judgment of
    reason `unlinted`, without a line. It names the label of each such table.
    - A table of the `nuc.toml` the plan leaves that names the file still lints it. The file is
      then no judgment `unlinted`.
    - A table names the file where a string of its `run` equals the file's path. It may equal it
      byte for byte or after a leading `./`, as the item *Declared checks* reads a string.
    - The judgment stands beside the judgments `sourced` of the lines that source the file.
  - The forms left, a case of each:
    - after `|` or `&`: `x | source L`, `x & source L`;
    - inside `(`, `$(`, or backticks, a subshell whose functions never reach the script:
      `( source L )`, `v=$(source L)`;
    - after `if`, `elif`, `while`, `until`, or `!`: `if source L; then :; fi`;
    - behind `command`, `builtin`, `eval`, or `exec`: `builtin source L`, `eval "source L"`;
    - a word of another form: `source "$LIB/root.sh"`;
    - a line that starts with `#`, up to its first separator: `# source L`.
- **The hooks' list:** where the plan writes a hook under `.githooks/` that the new release's
  `.githooks/nuc.blobs` names, the list is written too.
  - It is written by the writer of `nuc blobs` (API-blob-lists-written-and-pinned §5). It takes
    the new release's list, and each hook line holds the blob of that hook as the plan leaves it.
  - This holds where each hook the new release's list names takes or has the new release's entry,
    whatever the project's list holds. The list is then no judgment.
  - Where a hook stays a judgment, the list is not written, and is decided as every other path.
- **Declared checks:** where the plan deletes a file that a check of `nuc.toml` names, the run of
  that check is edited, in the `nuc.toml` the plan leaves.
  - A string of `run` names a deleted file where it equals a path the plan deletes, byte for byte
    or after a leading `./`.
  - The program is the first string, compared by its basename. Where it is `env`, the program is
    the first string after it that neither starts with `-` nor holds `=`.
  - The interpreters are `bash`, `sh`, `dash`, `zsh`, `python`, `python3`, `node`, `perl`, and
    `ruby`. Where the program is one of them and any string after it names a deleted file, the
    table is not edited. It is a judgment of reason `check` at the line of its `[[check]]`, which
    names the deleted files. `run = ["bash", "x.sh", "docs/a.md"]` with `x.sh` deleted is one.
  - Where the program itself names a deleted file, the table is dropped whole, and listed. It goes
    from the comment lines right above its `[[check]]` line through the line that ends its last
    value. The listing is a judgment of reason `check` on `nuc.toml` without a line, which names
    the label.
  - Otherwise each argument that names a deleted file is dropped from the array, with its comma. A
    line left with nothing but blanks goes too. `run = ["shellcheck", "-x", "a.sh", "b.sh"]` with
    `a.sh` deleted keeps `b.sh`.
  - A table it cannot edit so is a judgment of reason `check` at the line of its `[[check]]`, and
    names the deleted files. Such are a `run` that is no array of strings in the form `nuc` reads,
    and a deleted argument on a line with a comment. So is a key `files` that names a deleted path.
  - Where `nuc.toml` carries a judgment of reason `both` on its rest, nothing of it is edited.
    That judgment's message names each check this clause would edit, drop, or list.
  - A judgment of another reason on `nuc.toml`, such as `both` on its `minimum`, `setup`, or
    `kept`, does not stop the edit.
- **Links:** where a tree has a symlink or a submodule, a path the plan would write or delete is a
  judgment, in the base too. A path with the same link in every tree is left
  alone.
- **Modes:** where the working tree cannot carry a mode, as an executable bit under
  `core.fileMode=false`, `nuc` writes the content and lists the mode as a judgment.
- **The working tree:** a path the plan adds that the working tree has, such as an ignored file, is
  a judgment. So is a file the plan writes where the working tree keeps a directory, or below a
  file it keeps, after the plan's deletions.
- **The release line:** the line is edited after the file is written. In the first
  `**Template release:**` line, the old tag is replaced by the new one; a line that names the new
  tag already stays. No other byte of `README.md` is written by this clause.
- **Citations:** each line that names a `NUC-` identifier that the old release holds and the new
  release lacks is a judgment at its `file:line`. The lines are read outside the base, in the tree
  as the plan leaves it. A citation is read as the rule `docs/adr-refs` reads one, and a code span
  is none
  ([NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)). Copies of another
  record are listed as well, and
  [TEST-copies-keep-foreign-identifiers](TEST-copies-keep-foreign-identifiers.md) has them left. No
  citation is moved. A hook that the new release's `.githooks/nuc.blobs` pins, or the list as the
  plan leaves it, is read for no citation.
- **Skipped releases:** the release after `vX.Y.Z` is `vX.Y.(Z+1)`, `vX.(Y+1).0`, or
  `v(X+1).0.0`. When the new release is none of these, one judgment says that the notes of the
  releases between the two were not read.
- **The template's own work:** a path under `docs/plan/` or `docs/backlog/` is never written or
  deleted. A missing entry equals a missing one. The first case that holds decides:
  - the new release's entry equals the old's: nothing;
  - the project's entry equals the new release's: nothing. Among them is a path the release
    deletes and the project lacks;
  - any other case is a judgment of reason `template`.

  This clause decides before the rule for every other path and before the links.
- **The setup parts:** these paths are the setup parts:
  - `TEMPLATE-SETUP.md`;
  - each path under `.agents/skills/setup-project/`;
  - `.claude/skills/setup-project`, and each path under it;
  - `.github/scripts/setup.sh` and `.github/scripts/test-setup.sh`;
  - `.github/ISSUE_TEMPLATE/template-finding.md`;
  - each `[[check]]` table of `nuc.toml` whose `label` starts with `Setup `.

  Where the project's `HEAD` has no entry `TEMPLATE-SETUP.md`, a setup part is never written or
  deleted. The release may add or change a part, so that the new release's entry differs from the
  old's. That part is then a judgment of reason `setup`, whatever the project's entry holds. A
  table is compared by its text, from the comment lines right above its `[[check]]` line through
  the line that ends its last value. A table is listed on `nuc.toml` without a line, and the
  judgment names its label. Where the release deletes a setup part, nothing is written and nothing
  is listed. This clause decides before the rule for every other path and before the links. Where
  `HEAD` has `TEMPLATE-SETUP.md`, the setup parts are taken up as every other path, and a table as
  the rest of `nuc.toml`.
- **The budget list:** this item alone decides `docs/budget.txt` where the project's `HEAD` has no
  entry `TEMPLATE-SETUP.md`.
  - Where `HEAD` holds a regular file there, of mode 100644 or 100755, the plan deletes it. The
    entries of the old and the new release do not count.
  - Where `HEAD` holds no entry there, nothing is written there, whatever the releases hold.
  - In neither case is the path a judgment.
  - Where `HEAD` holds a symbolic link or a submodule there, the path is a judgment of reason
    `link`, whatever the releases hold.
  - This item decides before the rule for every other path and before the links.
  - The item *Sourced files* holds for the deletion. Where an own script sources the list, the list
    is kept, and each line that sources it is a judgment of reason `sourced`.
  - A list that the item *Sourced files* keeps is read for citations like every path the plan
    keeps.
  - Where `HEAD` has `TEMPLATE-SETUP.md`, the list is decided as every other path, as before.
- **`nuc.toml`:** the old release, the new release, and `HEAD` may each hold `nuc.toml` as a
  regular file that this `nuc` reads. The file is then decided by its parts, not as one path. Each
  of the three must hold its `rules` array with each rule on a line of its own. A comment may
  follow a rule on its line, and a line may hold a comment alone. Where a file fails this,
  `nuc.toml` is decided as every other path.
  - **The rules:** the array is merged three ways, from the old release's, the new release's, and
    the project's.
    - A rule of the new release stays, unless the old release names it and the project does not.
      Such a rule the project turned off.
    - A rule of the project that neither release names stays. It is the project's own.
    - Every other rule goes. Among them is a rule the release drops.
    - The order is the new release's, then the project's own rules in the project's order.
    - Each rule is written with the lines that hold a comment alone right above it in its array.
      These lines come from the project's array where it names the rule, and from the new
      release's otherwise. Lines of a comment alone after the last rule come from the project's
      array.
    - A merge of membership has no conflict, so the array is never a judgment.
  - **The tables the release drops:** a check table is a `[[check]]` table of `nuc.toml`. Its
    label is the string of its `label` key.
    - Its span runs from the comment lines right above its `[[check]]` line to the end of its last
      value, as a setup table's does. A table that goes or moves takes its span.
    - Its text, for the comparison, runs from its `[[check]]` line through the line that ends its
      last value. A dropped table goes with the comment lines right above it.
    - A dropped table is a check table of the old release whose label no table of the new release
      carries.
    - A setup table is no dropped table in a tree without `TEMPLATE-SETUP.md`. The item *The setup
      parts* decides it.
    - Where the project's `nuc.toml` holds a table of that label with the old release's text, the
      file written leaves it out. It is no judgment.
    - Where the project's table of that label differs from the old release's, the table stays. It
      is a judgment of reason `kept` on `nuc.toml` without a line, which names its label.
    - An own table is a check table of the project whose label no table of either release carries.
      A dropped table that the project changed counts as an own table from here on.
    - A file may hold two tables of one label, or a check table without a label. No table is then
      dropped, and no table is an own table. The rest is decided as if this item were absent.
  - **The minimum:** `minimum` is merged as one value, its text between the quotes.
    - Where the project's value equals the old release's, the new release's value is taken.
    - Where the new release's value equals the old release's, the project's value stays.
    - Where the project's value equals the new release's, it stays.
    - Otherwise the project's value stays, and the line of `minimum` is a judgment of reason
      `both`.
  - **The rest:** the rest of the file is its text without the lines of the `rules` array and the
    line of `minimum`. In a tree without `TEMPLATE-SETUP.md`, the setup tables are left out too.
    The old release's rest leaves out the span of each dropped table. The project's rest leaves
    out the span of each table of a dropped label and of each own table. The three rests decide as
    every other path does.
    - Where the project's rest equals the old release's, the file is written from the new
      release's text.
    - Otherwise the file is written from the project's text, without the span of each dropped
      table it holds with the old release's text.
    - The new release's rest may differ from the old's, and the project's rest from both. The rest
      is then a judgment of reason `both` on `nuc.toml` without a line. The merged array and the
      merged minimum are still written.
  - The file written is that text with its `rules` array and its `minimum` replaced by the merged
    ones.
    - Where it is the new release's text, the project's own tables follow at its end.
    - Where it is the new release's text in a tree without `TEMPLATE-SETUP.md`, its setup tables
      are left out. The project's setup tables then follow at its end too.
    - The tables that follow keep the project's order.
  - The file keeps the project's mode. It is written only where its bytes differ from `HEAD`'s.
  - The clause *Declared checks* then edits the file as the plan leaves it.
- **The Action pin:** where the tree as the plan leaves it holds `.github/`, each workflow is read
  for a pin of the nuc Action.
  - A workflow is a regular file directly under `.github/workflows/` whose name ends in `.yml` or
    `.yaml`.
  - A pin is a line whose `uses:` value starts with `hivevm/nuc-tools@` or `hivevm/nuc-tools/`,
    quoted or not. Its comment after the value must be `# v<X.Y.Z>`, with nothing after the
    version but blanks.
  - The minimum is the `minimum` of the `nuc.toml` the plan leaves. A tree without it, or with a
    value this `nuc` cannot read as `X.Y.Z`, reads no pin.
  - A pin whose `<X.Y.Z>` is below that minimum, by the order of versions, is a judgment of rule
    `upgrade/pin` and reason `old`, at its `file:line`. It names the version and the minimum.
  - A pin at or above the minimum is no judgment. Nor is a reference by tag without such a
    comment, such as `@v0`, or a comment of another form.
  - The workflows the plan writes from the new release are read too, as the plan leaves them.
- **Named paths:** each line of the project that names a path the release deletes is a judgment
  of rule `upgrade/path` and reason `named`, at its `file:line`.
  - A path the release deletes is a path that the old release holds and the new release lacks. A
    move is such a deletion. The tree as the plan leaves it must lack the path too. So a file that
    the plan keeps, such as a sourced one, is no deleted path.
  - The files read are the regular files of the tree as the plan leaves it whose path neither
    release holds. The base, `docs/adr/template.md`, and every other file of a release are not
    read, whatever the project's copy holds.
  - A file the hooks' blob list pins is not read, nor is a file with a NUL byte or of no UTF-8.
    Nor is a superseded or rejected project ADR, whose text is history.
  - Nor is `nuc.toml`, whose checks on a deleted file the item *Declared checks* decides. A
    project's own `nuc.toml` would list those lines twice.
  - A line names a path where the path stands in it from the root of the tree, whole. The byte
    before it is none of a letter, a digit, `_`, `-`, `.`, and `/`, or the line starts with it. A
    leading `./` before the path counts as such a start, where the byte before the `./` holds the
    same. The byte after it is none of a letter, a digit, `_`, `-`, and `/`. It is no `.` with a
    letter or a digit after it either.
  - A code span and a comment count. A path relative to the file's directory, a bare file name, and
    a directory are not read.
  - A line that names several such paths is one judgment, which names each in the order of the
    line.
  - A line of an accepted project ADR is listed with a message of its own. It says that an
    accepted ADR changes only by a successor, and that the line may stay as history. Its status is
    read as `nuc remap` reads it.
- **Clean merges:** the run leaves out a judgment of reason `both` on a path, without a line,
  in one case. The three-way merge of the path leaves the file as the plan leaves it.
  - The merge is the command the judgment names, with the old release's file as its base. It reads
    the blob of `HEAD`, of the old release, and of the new release.
  - The file as the plan leaves it is `HEAD`'s file. For `README.md`, it is the project's README
    with its release line moved, as the item *The release line* moves it.
  - The judgment is left out where three conditions hold:
    - git exits 0;
    - its output equals the file as the plan leaves it, byte for byte;
    - the new release changed no mode the project's file lacks.
  - Only a clean merge that changes nothing in that file is left out. A mode the release changed
    and the project's file lacks is a change the merge does not see, so such a path stays listed.
  - A merge with a conflict keeps the judgment. So does one whose output differs, and any other
    exit of git, as on a binary file or on a git before 2.43.0.
  - A git ended by a signal refuses the run, as every git call of `nuc upgrade` does.
  - The merge writes no file, no object, no index, and no ref. `nuc` reads its output from git's
    standard output alone.
  - The judgments of `nuc.toml` are never left out. The plan writes that file with the merged
    `rules` and `minimum`.
  - A path left out is no judgment. The summary does not count it among the paths listed.
- **Writing:**
  - A file gets the blob's bytes as git stores them. No filter, `textconv`, or end-of-line
    conversion runs, and no git command writes the working tree.
  - Deletions come first, then a directory they leave empty is removed, then the writes, each
    creating its missing parent directories.
  - It writes a regular file with mode 644 or 755, deletes a regular file or an empty directory,
    and nothing else.
  - The guards hold each path the plan writes or deletes, the directories it removes included.
  - Before the first write, the run refuses each path git's `verify_path` refuses with
    `core.protectNTFS` and `core.protectHFS` on, whatever the platform. Among them are an empty,
    `.`, or `..` component, and a `.git` component in any case or alias. It also refuses an
    absolute path and a backslash. It refuses a path to write that differs only in letter case
    from another the plan writes or from one the working tree keeps.
  - It refuses a path with an ancestor in the working tree that is a symlink. Each ancestor is
    read without following a link.
  - `nuc upgrade` writes no index, no ref, and no commit.
- **Output:**
  - Each judgment is a finding line of
    [API-command-line-explains-clauses](API-command-line-explains-clauses.md) under one of five
    rules: `upgrade/file`, `upgrade/citation`, `upgrade/notes`, `upgrade/pin`, and `upgrade/path`.
    `upgrade/citation` has the reason `removed`, and `upgrade/notes` the reason `skipped`.
  - Two rules read lines the plan leaves. `upgrade/pin` has the reason `old`, and `upgrade/path`
    the reason `named`.
  - `upgrade/file` has eleven reasons:
    - `template`: a path of the template's own work that the release adds, changes, or deletes,
      where the project's entry differs from the new release's;
    - `setup`: a setup part that the release adds or changes, in a tree without
      `TEMPLATE-SETUP.md`;
    - `both`: both sides changed the path, or the `minimum` or the rest of `nuc.toml`;
    - `deleted`: the project lacks a path the template changed;
    - `added`: the working tree keeps a file or a directory at a path the plan writes, or a file
      above it;
    - `kept`: the template removes a path or a check table the project changed;
    - `sourced`: a line of an own script that sources a file the plan keeps for it;
    - `unlinted`: a file kept for an own script, which a table of `HEAD` named and no table the
      plan leaves names;
    - `check`: a declared check dropped for its deleted script, or one on a deleted file that the
      plan cannot edit;
    - `link`: a symlink or a submodule;
    - `mode`: a mode the working tree cannot carry.
  - A path where several reasons hold carries the first in the order `template`, `setup`, `link`,
    `both`, `deleted`, `added`, `kept`, `sourced`, `unlinted`, `check`, `mode`.
  - The message of a judgment `both` on a path names two commands. The first is the `git diff`
    between the two tags, as before. The second merges the file three ways, the old release's as
    its base:
    `git merge-file -p --object-id HEAD:<path> refs/template/<old>:<path>
    refs/template/<new>:<path> > <path>`, on one line.
    - The message says that the command needs git 2.43.0 or later, whose `git merge-file` reads
      blobs by `--object-id`.
    - A `both` on the `minimum` or on the rest of `nuc.toml` names no such command. The plan writes
      that file with the merged `rules` and `minimum`, which a merge from `HEAD` would undo.
    - A `both` on `README.md` names no such command either. The plan moves its release line in
      the project's bytes, which a merge from `HEAD` would undo.
    - `nuc upgrade` runs the merge only to decide the listing, as the item *Clean merges* says.
      It writes no merge. The path in the command stands as in the `git diff` before it.
    - A judgment `both` is listed only where the item *Clean merges* keeps it.
    - The message says that the command exits with the count of conflicts, at most 127, and
      leaves markers in the file for each. An exit from 1 to 127 is no failure of git, and 255 is
      one.
  - The rules are explained by `nuc explain`. Their keys join the list kept beside the contract
    test, `upgrade/file:unlinted`, `upgrade/pin:old`, and `upgrade/path:named` among them.
    `nuc.toml` turns none of them on or off.
  - The text of `upgrade/file` says that a project without `TEMPLATE-SETUP.md` loses
    `docs/budget.txt` at a take-up.
  - The deletion of the budget list adds no rule, no reason, and no key. The summary counts it
    among the paths deleted.
  - The summary on the standard error names both tags and the notes of the new release to read.
    It counts the paths written, deleted, and listed.
- **Exit codes:** 0 when the plan is written and holds no judgment, 1 when it holds one, 2 when it
  cannot decide. A refusal before the first write writes nothing. Each refusal of its own ends in
  `[upgrade/run:<reason>]`:
  - `usage`: no tag, or more than one argument;
  - `main`: `main` is checked out;
  - `changed`: the working tree or the index differs from `HEAD`;
  - `release`: the release line is `unreleased`, forked, or unreadable;
  - `old`: the old release is before v0.19.0; the message names `nuc` 0.16.15, which takes it up
    to v0.19.0;
  - `floor`: the tree has `scripts/check-all.sh`; the message names `nuc` 0.16.15, as
    API-floor-at-v0-19-0 §1 decides;
  - `order`: the new release is not above the old;
  - `ref`: a ref is missing or not a tag of its name;
  - `version`: the new release's `nuc.toml` asks for a newer `nuc`, or this one cannot read it;
  - `path`: a path to write fails the guards above;
  - `write`: a write failed after the first; the message names the paths written so far.

  A cause the reading of git refuses, as a missing object or a filter not decided, exits 2 under
  the key that reading gives.

**Out of scope:** what a human does: fetching a tag, moving citations by a map, and merging a file
both sides changed. Also the budget rules and `nuc budget --lower`
(API-budget-silent-on-derived-trees), and the template's list on its own tree
(OPS-template-rule-text-is-budgeted). Also the content of the notes, and a take-up from before
v0.19.0, which `nuc` 0.16.15 does, or by a fork. Of `nuc.toml`, the clauses above merge its `rules`
array and its `minimum`, and leave out its setup tables. They also drop the tables the release
drops, and edit its declared checks. Every other key
and table of it follows the rule for other paths and nothing more. The normalize skill calling
`nuc upgrade` is the template's.

Also out of scope are a three-way merge that `nuc upgrade` writes into a file and a reason
`conflict`, a later candidate (decision 1 of the spec). So is a check of the gate on the Action
pin (decision 7). So is the stale comment above the dropped tables, the second part of
hivevm/nuc#214, which is hand work (decision 8). Nor is a mention of a deleted path rewritten:
the hand rewrites it. A pin in another file than a workflow, such as a composite action, is not
read. The merge of the item *Clean merges* decides only whether a path is listed, and writes
nothing.


## Latitude

None.

## Alternatives considered

- **The release's `rules` list written whole, with the project's own rules added** — the fix the
  backlog entry named. But a rule the project turned off would come back at each take-up.
- **The array judged per rule where both sides changed the same rule** — the other half of that
  fix. But membership has no change by two sides that differ, so the judgment never fires.
- **The merged rules in the order of the project** — the project's order stays. But a rule the
  release adds has no place in it, and the release's order is the one its `nuc.toml` documents.
- **`minimum` always the release's** — one rule for the whole file. But this repository's 0.16.1
  would fall to the 0.15.0 of v0.17.0, below the shims its hooks run.
- **`minimum` the higher of the two values** — no judgment ever. But it decides for the project a
  value neither side chose. A project may also have lowered it on purpose.
- **`nuc.toml` taken up as one path** — what an earlier ADR decided (successor:
  this ADR). But the file is a judgment of reason `both` at nearly every take-up, and the `rules`
  list was merged by hand each time.
- **`nuc.toml` merged as TOML, key by key and table by table** — every key merged. But it needs a
  writer of TOML that keeps comments, and the declared checks are read by text already.
- **The setup parts written, and each listed as a step of the take-up** — the second fix the
  backlog entry named. But the project then deletes each by hand, as the session did on
  2026-12-25.
- **The setup parts read from a file of the release** — a move of a part needs no release of `nuc`.
  But each release would keep the file in step, and a part missing from it lands in a project
  unseen, as with the template's own work.
- **A set-up project told by `.agents/skills/setup-project/`** — the skill is the core of the
  setup. But the guide is the file the setup reads first and the close removes, and the backlog
  entry named it.
- **A setup part the release deletes listed too** — as the template's own work lists a deletion.
  But a tree without the guide has no setup part to lose, and a listing there asks for nothing.
- **The hooks' list from the row of `src/pin.rs` for the release** — the fix the backlog entry
  named. But the new release's list is at hand, and a release `nuc` does not carry yet has no row.
- **The hooks' list left a judgment** — what an earlier ADR decided.
  But its content follows from the hooks the plan writes, and a hand that
  writes it wrong fails `hooks/pin`.
- **Declared checks listed, never edited** — `nuc upgrade` keeps out of `nuc.toml`. But each such
  check is the same edit by hand, and the gate fails on it until then.
- **A dropped table left as a comment** — what a line that cannot move once became. But a declared
  check of a deleted file has nothing left to run.
- **Drop only the deleted argument, the script among them** — one rule for every string. But
  `bash x.sh docs/a.md` with `x.sh` deleted would run `bash docs/a.md`.
- **Drop a table only where every file it names is deleted** — no list of interpreters. But the
  table above keeps running with its script gone.
- **Drop the table where the first argument after an interpreter is deleted** — what the
  maintainer first chose. But an option with a value, as `python -m mod` or `bash -o pipefail x.sh`,
  moves the script, and a guess drops a check that still runs.
- **`source` read only as the first word of a line** — what an earlier ADR
  decided. But the review of #253 found forms after a separator and across a
  line continuation, and each form missed deletes a library a script needs.
- **The forms of `source` read by a parser of bash** — every quote and heredoc known. But it is a
  second reader of bash in `nuc` for one rule, and a miss there drops a file. The split by text
  errs toward keeping.
- **A line in a heredoc or a string left out** — fewer kept files. But that needs the parser above,
  and a file kept by a false reading costs one judgment, while one deleted costs a broken script.
- **Keep every file of `.agents/lib/` and `scripts/lib/`** — no reading of scripts. But a project
  keeps libraries no script of its own sources, and the notes would still have to say which.
- **Keep the file without a judgment** — the take-up stays at exit 0. But the project then carries
  a file of an old release it never chose, and nothing says why it is there.
- **Delete the file and list the lines** — what an earlier ADR decided (successor:
  this ADR), with the lines named. But each script that sources it fails until the project restores
  the file from the old tag.
- **Read every word of a `source` line, by running bash** — every form resolved. But `nuc` runs no
  script of the project (Q-7), and a word with a variable of another name stays unknown anyway.
- **Every file, not only `.sh`** — a script without the suffix is read too. But a file the project
  marks by its first line alone is rare here, and reading every file's lines widens what a take-up
  reads.
- **Read the blob list as the plan leaves it alone** — what an earlier ADR decided.
  But where the plan leaves the project's list, a hook the plan writes as the
  release's shim is judged for its citation, and the fix the judgment asks for fails `hooks/pin`.
- **Leave the pinned hooks for a later release** — no change then. But `nuc` 0.16.0 would release a
  judgment that a project cannot act on.
- **Keep the earliest old release at v0.16.0** — what API-upgrade-names-what-it-leaves decided. A
  project on v0.16.0 to v0.18.0 could take up the newest release with the newest `nuc`. But `nuc`
  decides no tree before v0.19.0 (API-floor-at-v0-19-0 §1), so it would read an old tree it refuses
  everywhere else. `nuc` 0.16.15 does that take-up.
- **Keep the earliest old release at v0.15.0** — what an earlier ADR decided (successor:
  API-upgrade-names-what-it-leaves). A project on v0.15.x could take up the newest release with the
  newest `nuc`. But `nuc` decides no tree before v0.19.0, so it would read an old tree it refuses
  everywhere else; `nuc` 0.15.0 and then 0.16.15 do that take-up.
- **Keep the earliest old release at v0.14.2, and move a runner's own lines into `nuc.toml` across
  the cut** — what two earlier ADRs decided. But `nuc` 0.15.0 decides no tree before v0.15.0, so it
  would write a tree it then refuses;
  `nuc` 0.14.0 does that take-up.
- **The runner across the cut kept as a judgment of reason `kept`** — what an earlier ADR
  decided for a project's runner. But `nuc gate` refuses a tree of v0.15.0 with a runner, and each
  project with a line of its own would move it by hand.
- **Keep the earliest old release at v0.9.0, or at v0.12.0, the first that ships a `nuc.toml`** —
  what earlier records decided. But no project that runs `nuc` carries one of them, and an older
  `nuc` takes such a project up.
- **A `nuc.toml` required** — what an earlier record decided first. But a project before v0.12.0
  could not take up any release with `nuc upgrade`, the take-up of v0.12.0 among them.
- **A manifest in each template release** — a file that lists the paths to take up and the map of
  a re-cut, for `nuc` to read. It would let `nuc` move citations. It needs a template release first,
  and each release a list kept by hand beside the prose. Every path it lists, the three trees decide
  already.
- **Migrations coded in `nuc` per pair of releases** — a table in the tool of what each release
  changes. It puts the template's rules into the tool, against the non-goals, and every template
  release would wait on a release of `nuc`.
- **`nuc` fetches the tag** — one step less for the maintainer. It would be the first network access
  of `nuc` outside a sensor that names it, and a remote to trust. `git fetch` does the same in one
  line the skill already gives.
- **A dry run by default, writing only with a flag** — safer to try. The tree must be clean anyway,
  so `git restore` and `git clean` undo every write, and the diff is the clearest preview.
- **`nuc` commits the take-up** — one step less. The take-up is incomplete until a human settles
  the judgments. A commit before that would be red and need amending.
- **Conflict markers in a file both sides changed**, as `git merge-file` and copier write them — the
  maintainer would merge in place. Writing them runs the merge in `nuc`, a file with markers fails
  every later check, and a binary file has no markers. A finding naming both tags lets the
  maintainer merge with any tool.
- **A three-way merge by `nuc upgrade`, behind an option** — the proposal of hivevm/nuc#217, with
  a reason `conflict` where markers remain. It runs the merge in `nuc`, and a file with markers
  needs a check of its own. The maintainer chose the command in the message (decision 1).
- **The merge command with files in the working tree, such as by process substitution** — no git
  minimum. But process substitution is bash's, and the template ports its bash out. Blobs by
  `--object-id` need no file of their own.
- **The merge command for `nuc.toml` and `README.md` too** — one message for every `both`. But the
  plan writes the merged `rules` and `minimum` into the one and the release line into the other,
  and the command reads `HEAD`'s text.
- **Every `both` file listed, the merge left to the session** — what API-upgrade-takes-up-from-floor
  decided (successor: this ADR). But the README is listed at every take-up for a line the plan
  moves itself. A lock that holds the new `nuc` already is listed too. Each costs one merge to find
  nothing to do (#329).
- **A file whose merge changes nothing listed under a reason of its own, such as `taken`** — the
  session still sees the path. But the run exits 1 for a path that asks for no choice, and the
  reason asks for no step. G-15 asks for the judgments a project must decide.
- **The README alone left out, where the template changed only its release line** — no merge run.
  But the lock of #329 needs the merge anyway, and one rule decides both.
- **The merge run with the README as the plan leaves it as its own side** — the words of the
  ticket. But git merges only a file or a blob, and either would be a write of `nuc`. The merge
  from `HEAD`'s README takes the release's line where the template changed only that line. Its
  output then equals the README with the line moved, so the same files are left out.
- **A three-way merge coded in `nuc`** — no git call more. But a second merger may decide a file
  otherwise than the command the judgment prints, and it is code for one rule.
- **The merge run on files the working tree or a temporary directory holds** — any git merges
  them. But `nuc` writes only inside the repository (Q-8), and a write there for a read is a
  write still. Blobs by `--object-id` need no file.
- **The merge command with its path quoted** — a path with a blank works. But the `git diff`
  beside it quotes none, and the template's paths hold no blank.
- **A check of the gate on the Action pin** — the other proposal of hivevm/nuc#213. It fails every
  run of a tree whose pin lags, not only its take-up. The maintainer chose the judgment
  (decision 7).
- **Every reference to `hivevm/nuc-tools` read, the tag `@v0` among them** — no pin escapes. But a
  major tag follows each release, and it names no version to compare.
- **The pin read in every YAML file under `.github/`** — a composite action is read too. But the
  template references the Action in its workflows alone, and `nuc sense action-refs` reads the same
  files.
- **The pin compared with the new release's `minimum`** — one value per release. But the project
  may keep a higher `minimum`, which the plan leaves.
- **A reason `pin` under `upgrade/file`** — one rule less. But that rule judges paths, and a pin
  is a line of a file the project keeps.
- **`unlinted` only for a file of `.agents/lib/`** — the case of the finding. But the reason is the
  lint the plan drops, wherever the file lies.
- **`unlinted` read from every check table, whatever the plan does** — more files listed. But a
  table the plan keeps lints the file still.
- **The stale comment above the dropped tables replaced or listed by `nuc upgrade`** — the other
  part of hivevm/nuc#214. A comment has no label to match, and its text is the project's own. The
  maintainer left it to the hand (decision 8).
- **A key of its own for the lines of an accepted ADR, such as `upgrade/path:accepted`** — a
  reader filters by key. But the maintainer chose one key for hivevm/nuc#222 and #224. Its own
  message lists such a line apart.
- **A named path matched by its file name alone** — the finding's mentions of a script by name are
  found too. But a name such as `setup.sh` stands in many places, and most name another file.
- **A named path read in every file, the template's among them** — one reading. But a file of the
  template takes the release's text, or is a judgment `both` already.
- **A deleted directory matched as a path** — a mention of `.agents/lib/` is found. But a release
  deletes files, and a directory may keep files of the project.
- **A named path left out of code spans, as a citation** — fewer lines. But hivevm/nuc#222 found
  the names in code spans and comments, where no link reads them.
- **Checking out the files with git** — `git checkout refs/template/<tag> -- <path>` as the skill
  does. It runs the repository's filters (Q-7). `nuc` writes the blob's bytes itself.
- **A clause for `nuc upgrade` in the contract of the command line** — as measure and sense got. A
  judgment is a finding, so API-command-line-explains-clauses holds as it stands.
- **The template's own paths read from the release** — a file of the release that names them, for
  `nuc` to leave out. It would follow a move of either place without a release of `nuc`. But every
  release would keep one more file in step with its tree, and a path missing from it lands in a
  project unseen, which is the defect of #231 again. The two places are fixed in one ADR of the
  template, and a move there is a release of `nuc` too.
- **Keep the budget list on a derived tree, as `nuc` 0.16.10 does** — no change. But each take-up
  writes the list again, a count of text the project may not edit and no rule reads.
- **Delete the list on a take-up to any release, while `nuc` decided v0.16.0 to v0.18.0** — one
  rule from `nuc` 0.16.11 on. But up to v0.18.0 the release's budget ADR said that a take-up
  replaces the list. From the floor v0.19.0 on, no release holds that ADR, and this ADR drops the
  test of it.
- **Keep the test of the new release for the budget ADR** — a fork that names v0.19.0 or later and
  still holds the ADR would keep its list replaced. But no template release from the floor on
  holds it. A fork is out of scope, and the test would keep a branch that no release reaches.
- **Tell the cut by the version of the new tag, v0.19.0 or later** — no read of a tree. But a fork
  or a re-cut may name another version, and the release's `NUC-` files carry the clause itself.
- **Delete the list only where the project kept the old release's** — the three-way rule. But an
  edited list would stay a judgment, though no rule reads it there.
- **List a judgment that asks the project to delete the list** — the project decides. But it allows
  no other choice, and G-15 asks for the judgments a project must decide.
- **A reason of its own under `upgrade/file`, such as `budget`** — the deletion is named. But the
  run would exit 1 for a step that needs no choice, and the summary counts it already.
- **Delete it on a tree with `TEMPLATE-SETUP.md` too** — one rule. But a project in its setup is
  the template's tree until the close (clause 3 of API-budget-silent-on-derived-trees), which then
  removes the list.
- **Delete a link at the path too** — no judgment. But the plan deletes regular files alone, and a
  link stays a judgment, as everywhere.
- **Delete the list even where an own script sources it** — no judgment. But the item *Sourced
  files* errs toward keeping a file, and a second rule for one path would break that.
- **Narrow the old ADR by one of its own** — no restatement. But it changes the rule for every
  other path, and an accepted clause changes only by a successor.
- **The tables the release drops listed for the hand, as before** — what an earlier ADR decided
  (successor: this ADR), through the judgment of the rest. But every project with a check of its
  own then drops them by hand. The gate fails on them until then, as the trial of hivevm/nuc#211
  showed.
- **The dropped tables left out, the own tables kept in the rest** — a smaller change. But a
  project with a check of its own still differs from the old release's rest. Its `nuc.toml` stays
  a judgment of reason `both`, which keeps the item *Declared checks* from editing it, so the
  trial's case is not fixed.
- **Each check table merged three ways by its label** — the rule for every other path, table by
  table, added and changed tables among them. But from v0.19.0 on the template declares no table
  and adds no script (OPS-template-bash-moves-into-nuc §4). Only the drop is met, and the rest is
  code no take-up runs. A table the release adds or changes still reaches a project that kept the
  old release's rest.
- **A table the release drops dropped even where the project changed it** — no judgment. But a
  file the project changed is never overwritten, and a table is a part of such a file.
- **A table matched by its text alone, without its label** — no reading of keys. But a project
  that reorders its tables or edits a comment between them would keep a dropped one. The label is
  the key a check is known by in `nuc gate`.
- **The own tables kept where the project placed them** — the project's layout stays. But the
  new release's text has no place for them, and the setup tables follow at its end already.
- **Only a deletion that the project lacks left unlisted** — the words of the maintainer's comment
  on hivevm/nuc#211. But the case is the second case of the rule for every other path. A project
  that holds the release's entry has nothing to take up either.
- **Every judgment on `nuc.toml` keeps its checks unedited** — what an earlier ADR decided
  (successor: this ADR). But a `both` on `minimum` alone, or a `kept` on one table, then leaves a
  check on a deleted file. The gate fails until a hand edit.
- **Citations of every identifier the new release lacks** — what an earlier ADR decided. But a
  copy of another record and an identifier gone for many releases were listed at each take-up.
- **Two successors, one for each change** — one decision each. But both restate the same ADR
  whole, and two such restatements cannot both stand. A chain would wait for the first to be
  accepted before the second is written.
- **The changes left to the notes of each release** — no change of `nuc`. But the notes of v0.19.0
  promised the drop, and the trial found the promise false.
- **The template's own paths written, and named in the notes** — what v0.16.0 did. No change of
  `nuc`, but each release that adds a plan or an entry names its files, and a project that misses
  the sentence keeps them, read as its own work.

## Sources / Prior art

- The backlog entries on the `rules` list left to a merge and on the setup parts written without
  the guide, from ticket 02 of take-up-v0-15-0.
- The `nuc.toml` of the template's v0.17.0, its `rules` array and its comment on the tables whose
  label starts with "Setup ", as `git show refs/template/v0.17.0:nuc.toml` prints it.
- The paths of the setup parts in the template's v0.17.0, as `git ls-tree -r refs/template/v0.17.0`
  lists them.
- Ticket 12 of nuc-0-16-1, on the merge of membership and on `docs/check-lists` in v0.17.0.
- [git-merge-file](https://git-scm.com/docs/git-merge-file) and the three-way merge of a scalar: a
  value changed on one side only takes that side, and two different changes conflict.
- The maintainer's decisions of 2026-12-28 on the `rules` array, the `minimum`, the setup parts,
  the hooks' list, the declared checks, and the forms of `source`.
- The hand-off of #253 (b8412544, *Doubts*), and its review rounds d8221dd1 and 523438df.
- hivevm/nuc-tools#236, the template's comment of 2026-12-26 on the declared checks of deleted
  files.
- The backlog entry on the hooks written without their pin, from ticket 13 of nuc-0-16-0.
- Bash Reference Manual, *Lists of Commands*, *Compound Commands*, and *Escape Character* —
  <https://www.gnu.org/software/bash/manual/bash.html>.
- [git-read-tree, "3-Way Merge"](https://git-scm.com/docs/git-read-tree): a path the same in all
  three trees, or changed on one side only, collapses to the changed side. Any other difference is
  left to "porcelain policy". The rule for every other path is that table, with a judgment as the
  policy.
- [Copier, "Updating a project"](https://copier.readthedocs.io/en/stable/updating/): regenerates
  the project from the old template version, takes the diff to the project, applies the new
  version, and reapplies the diff, writing conflict markers or `.rej` files where a hunk does not
  apply.
- [NUC-releases-are-semver-tags §6](NUC-releases-are-semver-tags.md) and section 7 of the normalize
  skill: the take-up by hand this command does.
- The take-up of v0.12.1 in this repository, commit 2110947: 23 files changed. The base was
  unchanged, and every file the notes named was taken up from the tag.
- nuc-tools#231, with the template's comment of 2026-12-26 that prefers the first form, and the
  probe on a clone of hivevm/nectar that wrote three paths of v0.16.0.
- The maintainer's decision of 2026-12-26 on the floor at v0.16.0.
- API-floor-at-v0-19-0, and the maintainer's decision of 2027-01-01 that everything before v0.19.0
  may go.
- The trees of template releases v0.19.0 and v0.20.0, read at their tags on 2027-01-01: each holds
  `docs/budget.txt` and no `docs/adr/NUC-rule-text-is-budgeted.md`.
- The review of ticket 08 of nuc 0.16.0, on the whole output of the pin's judgment, and the
  maintainer's decision of 2026-12-27.
- Decision 3 of `docs/plan/take-up-v0-19-0/spec.md`, and the maintainer's decisions of 2026-12-31
  on the scope of the deletion.
- `docs/budget.txt` and `docs/adr/NUC-rule-text-is-budgeted.md` of template release v0.18.0, and
  ticket 09 of `docs/plan/template-governance/`.
- nuc-tools#254, with its count of the own scripts that source `.agents/lib/` on 2026-12-27, and
  this repository's take-up of v0.15.0 on 2026-12-25, which deleted two files of `scripts/lib/`.
- hivevm/nuc#211: the trial take-up of v0.19.0 with `nuc` 0.16.10, and its findings 1 and 3. Its
  maintainer's comment of 2026-12-31 gives them to `nuc` 0.16.12.
- The `nuc.toml` of template releases v0.18.0 and v0.19.0, and their trees under `docs/backlog/`,
  as `git show` and `git diff --stat` print them.
- hivevm/nuc#213, #214, #217, #222, and #224, the findings of the take-ups of v0.19.0, and
  decisions 1, 7, and 8 of `docs/plan/take-up-findings-v0-19-0/spec.md`.
- The release notes of git 2.43.0, `Documentation/RelNotes/2.43.0.adoc` of git/git: "git
  merge-file" learns a mode to read three variants of the contents to be merged from blob
  objects. The command ran with git 2.56.1 in the Dev Container on 2027-01-01, on annotated tags
  under `refs/template/`.
- The table "ShellCheck" of the `nuc.toml` of template release v0.18.0, which names three files of
  `.agents/lib/`.
- The take-up of v0.20.0 in this repository, #329 and its hand-off 36386601: the judgments `both`
  on `README.md` and `.devcontainer/devcontainer-lock.json`, and the merge of the lock that exited
  0 with the project's bytes.
- Ticket 02 of `docs/plan/revision-2027-01-01/`, and the maintainer's decision of 2027-01-01 to
  leave such a file out rather than list it under a reason of its own.
- `git merge-file -h` of git 2.56.1 in the Dev Container on 2027-01-01: the command reads no file
  name `-` as the standard input, and `--object-id` reads each side from a blob.

## Consequences

- Positive: a take-up is one command and a list (G-4). A project several releases behind takes up
  the newest in one run. The notes of a release no longer need to name each file. A file the
  project changed is never overwritten.
- Positive: a judgment is a finding, so a hand-off can paste the list and a reviewer can check each
  line was settled.
- Positive: a take-up writes nothing of the template's own plan and backlog, and lists each path,
  so the notes of a release need not name them (G-4).
- Positive: a take-up keeps a library an own script sources and names each line, so the template
  can remove its library without breaking the projects (G-4).
- Positive: a take-up writes the hooks' list, and drops what the declared checks name of the files
  it deletes, so the gate runs after it without a hand edit of either.
- Positive: a take-up writes the release's `rules` list into `nuc.toml` and keeps the project's own
  rules and the rules it turned off, so `nuc check` runs the new release's list after it (G-4).
- Positive: a project that raised its `minimum` keeps it across a release that left it.
- Positive: a project without `TEMPLATE-SETUP.md` gets no setup part, and each one the release adds
  or changes is listed (G-4).
- Negative: a template file the project never touched but should not carry, such as one only the
  template needs, is still taken up. The project deletes it once; from then on it is a judgment of
  reason `deleted` at each release that changes it.
- Negative: the template's README changes at nearly every release, since its release line does,
  and a project's README is its own. Where the project wrote its release line otherwise than the
  template, or changed a line next to it, `README.md` stays a judgment of reason `both`.
- Positive: a take-up no longer lists a file whose merge leaves it as the plan leaves it, such as a
  README where the template moved only its release line, or a lock that holds the new `nuc`
  already (#329). Each judgment `both` then asks for a merge (G-15).
- Negative: a take-up runs one `git merge-file` for each `both` file. With a git before 2.43.0 the
  merge fails, and each such file stays listed, as before.
- Negative: a merge that git resolves cleanly is trusted without a read. A clean merge whose
  output equals the project's file leaves out a change of the template that the project's file
  holds already.
- Negative: a re-cut still has its citations moved by hand with `nuc remap`. A repository that
  keeps copies of an older record, as this one does, gets their lines listed at each re-cut and
  exits 1.
- Negative: the rule for skipped releases reads only the two versions. A patch cut on an older line
  after the next minor, as a v0.16.3 after v0.17.0, goes unlisted.
- Negative: the shell has a writer of many paths, which the structural test and the security tests
  have to hold to Q-7 and Q-8.
- Negative: a project that wants a backlog entry of the template copies it by hand.
- Negative / trade-offs: a project on v0.16.0 to v0.18.0 takes up v0.19.0 with `nuc` 0.16.15
  first, and then moves to the newest `nuc`. A project on v0.15.x takes up v0.16.0 with `nuc`
  0.15.0 before that.
- Negative: a line that sources a file in another form, such as through a variable of another
  name, is not read, and the file it names is deleted.
- Negative: a separator in a string or a comment, and a line in a heredoc, keep a file no script
  sources.
- Negative: `nuc upgrade` edits `nuc.toml`, a file of the project's, by text. A table in a form it
  does not read stays a judgment.
- Negative: a dropped check whose label a workflow names after `--only` leaves that label to no
  check, and `github/check-lists` then fails it as `label`.
- Negative: the hooks' list is written whole from the new release's, so a comment the project
  edited in `.githooks/nuc.blobs` is overwritten.
- Negative: the rest of `nuc.toml` is still a judgment of reason `both` where both sides changed it,
  as a header comment both edited. That judgment keeps the declared checks unedited.
- Positive: a project with checks of its own takes up a release that drops the template's tables
  without a hand edit of `nuc.toml`, and the item *Declared checks* then edits its own tables (G-4).
- Positive: a take-up lists no path of the template's own work that the project already holds as
  the release does, such as a deletion it lacks, so each judgment asks for a choice (G-15).
- Positive: a judgment on the `minimum` or on a setup table no longer keeps the declared checks
  unedited.
- Positive: the item *Citations* no longer lists an identifier that the old release lacks too.
  Such is one of a copy, or one long gone.
- Neutral: no rule or sensor changes, so no case of the copies moves
  (DEV-checks-change-here-against-copies).
- Negative: a comment the project changed right above a dropped table goes with it.
- Negative: where `nuc.toml` is written from the new release's text, the project's own tables move
  to its end. Their order among themselves stays.
- Negative: a table the project renamed counts as its own. A table the project changed and the
  release drops is a judgment of reason `kept`.
- Negative: a `nuc.toml` with two tables of one label, or a table without one, gets none of this;
  `nuc check` refuses such a file anyway.
- Negative: a `rules` array not one rule per line leaves the whole file to the rule for other
  paths.
- Negative: a project that drops its guide before the setup is done gets no setup part of a later
  release.
- Positive: a derived project that takes up v0.19.0 or later keeps no counts of text it may not
  edit, and lists one judgment fewer (G-15).
- Negative: a project that kept the list for its own reading loses it at that take-up. Its history
  and the template's tree still hold it.
- Positive: a take-up names the merge of each `both` file, with the old release as its base
  (hivevm/nuc#217). The session runs it, and settles only the hunks that conflict.
- Positive: a take-up lists an Action pin that CI would refuse (hivevm/nuc#213), a kept library
  left without a lint (hivevm/nuc#214), and each mention of a deleted path in an own file
  (hivevm/nuc#222, #224). G-4 then holds for them.
- Negative: a mention in the project's copy of a file of the release is not listed, such as a
  line of `docs/ARCHITECTURE.md` or `.github/CODEOWNERS`. Decision 8 reads only lines outside the
  template's files. Such a copy is listed only where it is a judgment `both`. Part of the mentions
  of hivevm/nuc#224 stood there, so the review still reads those files.
- Negative: the merge command needs git 2.43.0 or later. An older git refuses `--object-id`, and
  the `git diff` stays.
- Negative: the redirect `> <path>` of the command is the shell's. Windows PowerShell 5.1 writes
  UTF-16 through it, so a session there writes the file another way.
- Negative: a line that names a deleted path as history is listed too, such as a line of the
  project's plan. The judgment asks for a read, and the line may stay.
- Negative: a take-up reads every file of the project once more, for the named paths. The run
  reads them from the trees it already holds.
- Negative: a pin whose comment lags the SHA, or a SHA without a comment, is not judged. The
  comment is what a SHA pin of the Action carries, as in hivevm/nuc#213. The template's own
  reference `@v0` is no pin.
- Follow-ups: the notes of template release v0.19.0 tell a project to delete the list, for a `nuc`
  older than 0.16.11. The notes of v0.20.0 name the Action pin in the step that updates `nuc`, and
  the stale comment as hand work. A machine-readable map of a re-cut in the template, which would
  let `nuc` move citations; the template's normalize skill calling `nuc upgrade` in section 7.

## Enforcement

`tests/contract.rs` must cite this ADR with
`Verifies: API-upgrade-leaves-clean-merges` and `G-4`. On fixtures with two template
tags under `refs/template/` it must check the following:

- The base takes the new release's bytes and modes, and a `NUC-` file the new release lacks is
  gone.
- The release line names the new tag, and no other line of `README.md` changed by that clause.
- Each case of the rule for every other path gives its write, deletion, or finding. Each reason of
  `upgrade/file` has a case, the ignored file and the directory of `added` among them.
- A file that becomes a directory and a directory that becomes a file are taken up.
- A symlink that stays the same in every tree gives no finding.
- A citation of a `NUC-` identifier the new release lacks is a finding. One in a code span is none,
  and so is one the file the plan writes no longer has.
- Where the plan leaves the project's own blob list, a hook the new release's list pins and the
  project's does not gives no citation finding.
- A file the plan would delete and an own script sources stays, in each of the three forms, and
  each line that sources it gives `upgrade/file:sourced`. A word of another form sources nothing.
- Each form read keeps the file, and each form left does not, with the cases the clause lists.
- A release that changes the hooks writes `.githooks/nuc.blobs` with them, where the project changed
  the list, and `hooks/pin` passes. A hook the project changed keeps the list a judgment.
- A table whose program is deleted is dropped and listed with `upgrade/file:check`. A table whose
  program is an interpreter and names a deleted file is listed with that key and left as it was.
  So is one with `env` before the interpreter, or with a path to it. Another table loses the
  deleted arguments alone. A table with a deleted argument beside a comment gives
  `upgrade/file:check`.
- A take-up across a skipped release gives the finding of `upgrade/notes`, and one to the next
  release none.
- Each refusal exits 2 with its key, and `git status --porcelain` is as before. An old release of
  v0.18.0 refuses with `old` and names `nuc` 0.16.15, and one of v0.19.0 does not.
- A project without a `nuc.toml` takes up a release, and so does a project whose new release ships
  none. A new release whose `nuc.toml` this `nuc` cannot read refuses with `version`.
- A judgment exits 1, and a plan without one exits 0.
- A release that adds a plan, a backlog entry, and an ADR writes the ADR and lists the other two
  with `upgrade/file:template`. A release that changes or deletes a path under `docs/plan/` or
  `docs/backlog/` lists it with the same key and changes nothing there.
- A release that deletes a file under `docs/backlog/` gives no finding where the project lacks the
  file. A release that adds a plan gives none where the project holds the release's entry.
- The trial of hivevm/nuc#211 is a fixture. Its old release declares two check tables. Its new
  release declares none and rewrites the comment above them. A project keeps both tables
  unchanged. It adds a table of its own that runs `shellcheck` on an own script and on a file the
  release deletes. Its `nuc.toml` is
  then the new release's text with the merged rules and minimum, and its own table at its end
  without the deleted file. The file gives no finding, and the run exits 0.
- A project that changed a table the release drops keeps it, and gets `upgrade/file:kept` on
  `nuc.toml`, which names the label.
- A project whose `nuc.toml` holds a table without a label takes up the same release as before this
  ADR, byte for byte.
- A rest that both sides changed gives `upgrade/file:both`, and an unchanged dropped table still
  goes. The declared checks are then left unedited, and the message names them.
- A `both` on `minimum` alone leaves the declared checks edited.
- In a tree without `TEMPLATE-SETUP.md`, the item *The setup parts* decides a `Setup ` table that
  the release drops. Nothing is written, and nothing is listed.
- A dropped table whose comment right above it the project changed goes with that comment, and
  gives no finding.
- Several own tables follow at the end of the file written, in the project's order.
- A line that names a `NUC-` identifier that neither release holds gives no citation finding.
- A fixture release drops `docs/check-lists` and adds a rule. A project with a rule of its own and a
  rule it turned off takes it up. Its `nuc.toml` then names the release's list in its order, without
  `docs/check-lists`, with the added rule, then the project's rule, and without the rule it turned
  off. A comment on a kept line stays.
- A `minimum` that only the project changed stays, and one that only the release changed is taken.
  One that both changed to different values gives `upgrade/file:both` at its line.
- A rest of `nuc.toml` that both sides changed gives `upgrade/file:both`, with the merged array and
  minimum written.
- In a tree without `TEMPLATE-SETUP.md`, a release that adds a setup part, a setup table among them,
  writes none and lists each with `upgrade/file:setup`. In a tree with it, the same release writes
  them.
- In a tree without `TEMPLATE-SETUP.md`, a take-up decides `docs/budget.txt` so. The path is a
  judgment in the last two cases alone, and each run without another judgment exits 0:
  - both releases hold the same list, and the project kept it: deleted;
  - the project holds the new release's list: deleted;
  - the new release lacks the list, and the project edited it: deleted, with no `kept`;
  - the project's list has mode 100755: deleted;
  - the project has no list, and the new release changed it: nothing written;
  - an own script sources the list: kept, and each line that sources it a judgment of reason
    `sourced`;
  - a symbolic link or a submodule at the path: a judgment of reason `link`.
- In a tree with `TEMPLATE-SETUP.md`, the list is decided as every other path.
- The summary counts the deletion among the paths deleted.
- A `both` file's judgment names the `git merge-file` command and git 2.43.0. Run in the fixture,
  the command merges the file with the old release as its base. A `both` on `nuc.toml` or on
  `README.md` names no such command.
- A workflow pin `hivevm/nuc-tools@<sha> # v0.16.10`, with a new minimum above it that the running
  `nuc` reads, such as 0.16.13, is a judgment
  `upgrade/pin:old` at its line. A pin at the minimum, a pin `@v0`, and a tree without `.github/`
  give none.
- A kept file of `.agents/lib/` that the dropped table "ShellCheck" named gives
  `upgrade/file:unlinted`, which names the label. A kept file that a kept table names gives none,
  whether a dropped table named it too or not.
- An own script whose header names a path the release deletes gives `upgrade/path:named` at that
  line. A line of an accepted project ADR that names it gives the same key with its own message. A
  file of the release, such as `CONTRIBUTING.md`, gives none, and so do a superseded ADR and
  `nuc.toml`.
- A path that names the deleted one as a prefix, such as `<path>.bak`, is no mention. A mention
  followed by `.` at the end of a sentence, or in a code span, is one.
- A take-up without a `both` file, a pin, or a kept file, whose release deletes no path, gives the
  output of `nuc` 0.16.13, byte for byte.
- A project whose README differs from the template's, taking up a release that changed only the
  release line, gets no judgment on `README.md`. The line moves, and the run exits 0 where
  nothing else is listed.
- A project whose Dev Container lock holds the new release's entry and one Feature of its own
  gets no judgment on the lock.
- A file both sides changed on the same line in two ways gives `upgrade/file:both` with the merge
  command, as before. So does a file whose clean merge differs from the project's.
- A file whose content the project holds as the new release does, where the release also set the
  executable bit the project's file lacks, gives `upgrade/file:both`.
- A row of `tests/isolation.rs` takes up a `both` file whose attributes name a merge driver, a
  diff driver, and a filter of the bait. The merge runs none of them.

The core's case is decided before the guard that skips a path whose new entry equals the project's
or the old release's. Its unit tests on three trees as values hold each case above.

`tests/check.rs` must check, beside the explain tests of the budget rules, that the text of
`nuc explain upgrade/file` names the deletion of the budget list. It cites this ADR. The key list
beside the contract test, `tests/contract.rule-keys`, holds the three new keys, and
`nuc explain` explains `upgrade/pin` and `upgrade/path`.

The core of `nuc upgrade` must have unit tests on three trees as values. `tests/functional_core.rs`
must cite this ADR and hold the core to no effect. It lists the shell function that writes in
`tests/functional_core.writers`. `tests/isolation.rs` must cite it and check the following:

- No filter or `textconv` driver of the repository runs (Q-7). A row reaches the merge of the item
  *Clean merges*, and no command of the repository runs there either.
- Each path the guards refuse ends the run before any write (Q-8). Among them are a symlinked
  ancestor in the working tree and a tree entry with a `.git` alias, a `..`, or a backslash.

