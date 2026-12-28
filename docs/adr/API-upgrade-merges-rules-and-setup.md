# API-upgrade-merges-rules-and-setup: `nuc upgrade <tag>` takes up a template release from v0.16.0 on, replaces the base, takes up each other file the project left as its release had it but the template's own plan and backlog, moves the release line, writes only the working tree, lists every other change as a finding but a citation in a hook a blob list pins, keeps a file an own script sources, read after a separator and across a line continuation too, writes the hooks' blob list with the hooks, drops what a declared check names of the files it deletes, merges the `rules` array and the `minimum` of `nuc.toml` three ways, leaves the setup parts out of a tree without a setup guide, and judges a `nuc.toml` only where there is one

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc upgrade` command, its source in the shell and in the core, the template tags it reads, the files it writes and deletes, the `rules` array and the `minimum` of `nuc.toml` it merges, the `[[check]]` tables of `nuc.toml` it edits, the hooks' blob list it writes, its `upgrade/` rules and keys, and its refusals, the paths of the template's own plan and backlog it leaves out, and the setup parts it leaves out of a tree without `TEMPLATE-SETUP.md`
- **Supersedes:** [API-upgrade-writes-pin-drops-checks](API-upgrade-writes-pin-drops-checks.md)

## Context

This ADR carries every clause of API-upgrade-writes-pin-drops-checks word for word, with these
changes:

- a new clause, *`nuc.toml`*, merges its `rules` array three ways and its `minimum` as one value,
  and decides the rest of the file as every other path;
- a new clause, *The setup parts*, leaves the setup parts out of a tree without
  `TEMPLATE-SETUP.md`, as *The template's own work* leaves the plan and the backlog out;
- `upgrade/file` gains the reason `setup`, second in the order of reasons;
- the *Out of scope* no longer says that `nuc.toml` is taken up as one path and nothing more;
- the Enforcement gains a case of each change.

- **The `rules` list.** On 2026-12-25, in ticket 02 of take-up-v0-15-0, `nuc upgrade v0.15.0` listed
  `nuc.toml` as `upgrade/file:both`. It left the `rules` list as it was. So `nuc check` on the
  result ran the list of v0.14.5 until the session merged it by hand. The backlog entry
  `upgrade-leaves-the-rules-list-to-a-merge.md` records it. A project changes `nuc.toml` almost
  always: this repository names a `minimum` of its own, four rules of its own, a key `not_gates`,
  and tables of its own. The template changes its `nuc.toml` at nearly every release too. So the
  file is a judgment of reason `both` at nearly every take-up, and the list is merged by hand.
- **A merge of membership.** The `rules` array is a set in an order. A rule is in it or not. The
  release adds or drops a rule, and the project adds a rule or turns one off. No rule is changed by
  both sides in two ways, so a three-way merge of membership has no conflict. Ticket 12 of
  nuc-0-16-1 found this. It also found that the template's v0.17.0 still names
  `docs/check-lists`.
- **The minimum.** `minimum` is one value. This repository raised it to 0.16.1, and v0.17.0 names
  0.15.0. A merge as a scalar keeps the project's value where only the project changed it.
- **The setup parts.** On the same day `nuc upgrade v0.15.0`, run by `nuc` 0.13.0, wrote
  `.agents/skills/setup-project/`, `.github/scripts/setup.sh`, and `.github/scripts/test-setup.sh`
  into this repository. This repository has no `TEMPLATE-SETUP.md`. The notes of the release say
  that a set-up project deletes them, and the session deleted them by hand. The backlog entry
  `upgrade-writes-setup-parts-without-template-setup.md` records it. The `nuc.toml` of v0.17.0 says
  that each table whose label starts with "Setup " goes with the setup-project skill, and that the
  close of the setup removes it.

The maintainer decided on 2026-12-28 the following:

- `nuc upgrade` merges the `rules` array three ways, in the new release's order and then the
  project's own rules, with the comments of kept lines.
- It merges `minimum` as a scalar and judges it only where both sides changed it to different
  values.
- The rest of `nuc.toml` follows the rule for every other path.
- The setup parts are a fixed class of paths, as the template's own work is. In a tree without
  `TEMPLATE-SETUP.md` they are never written, and each the release adds or changes is listed under
  the reason `setup`. In a tree with it they are taken up as every other path.

The rest of this section is the context of API-upgrade-writes-pin-drops-checks, as it stood.

This ADR carries every clause of API-upgrade-keeps-sourced-libraries word for word, with these
changes:

- the clause of sourced files reads more forms;
- two clauses are new, the hooks' list and the declared checks;
- `upgrade/file` gains the reason `check`, and the Enforcement a case of each change;
- the reason `floor` cites API-floor-at-v0-16-0 §1, the successor of the ADR it cited.

- **The hooks' list.** `nuc upgrade v0.17.0` in ticket 13 of nuc-0-16-0 wrote the five hooks of the
  release, and listed `.githooks/nuc.blobs` as `upgrade/file:both`. The list follows from the hooks
  it writes: their release, their blobs, and the `hook/` rules of that release. The session wrote
  it by hand, or `hooks/pin` fails.
- **The declared checks.** A release that deletes a file leaves each check `nuc.toml` declares on
  that file in place. The gate then runs a check on a file that is gone. On hivevm/nuc-tools#236 the
  template named the case: its next release deletes three files of `claim.sh`, which this
  repository's `nuc.toml` names in a table of its own and in the ShellCheck check.
- **The forms of `source`.** The review of #253 needed three rounds on the sourced libraries. Each
  round found a form the reader missed (d8221dd1, 523438df). The hand-off of #253 names more forms a
  candidate for 0.16.1. A line that reads as a `source` inside a heredoc or a string counts today.
  That errs toward keeping a file.

The maintainer decided on 2026-12-28 that `nuc upgrade` writes `.githooks/nuc.blobs` with the hooks
it writes. It drops a declared check whose run names only files the release deletes, and the deleted
paths from a run, and lists what it cannot do. It reads `source` and `.` after `&&`, `||`, `;`,
`then`, and `do`, and across a line continuation. A line in a heredoc or a string still counts. The
ADR lists each form read and each form left, with a case of each. After the review of the first
draft, the maintainer decided the same day that a deleted file in the script position drops the
whole table, which the take-up lists. The review also asked for `else` and `{`. A second review
found that the script after an interpreter cannot be told by text alone, as options with values
show. So a run whose program is an interpreter is listed for the hand and not edited.

The rest of this section is the context of API-upgrade-keeps-sourced-libraries, as it stood.

This ADR carries every clause of API-upgrade-reads-no-pinned-hook word for word, and adds one
clause, the files an own script sources. It also adds one reason to `upgrade/file`, and one case
to the Enforcement. The clause of the output cites the contract of the command line by the ADR now
in force, API-command-line-and-claim-exits, in place of API-command-line-and-check-keys.

The rule for every other path deletes a file the project left as its old release had it and the new
release lacks. A project's own scripts often source a library of the template: 174 scripts in the
ten projects that carry `nuc.toml` source `.agents/lib/` (nuc-tools#254), 30 of them in this
repository. The template's ADR on moving its bash into `nuc`, accepted with hivevm/nuc#191, has the
template delete each file of `.agents/lib/` that no script of the template still sources. Once its
last port lands, a take-up would delete the library under those scripts. The same failure happened
here on 2026-12-25: the take-up of v0.15.0 deleted `scripts/lib/check.sh` and `scripts/lib/git.sh`,
and only the gate's failures named the scripts that source them. Two entries of this repository's
backlog record it. The maintainer decided on 2026-12-28 that this lands in nuc 0.16.0, before the
template removes its library.

The rest of this section is the context of API-upgrade-reads-no-pinned-hook, as it stood.

This ADR carries every clause of API-upgrade-from-v0-16-0 word for word, and adds one sentence to
the clause of the citations. That clause reads a citation as the rule `docs/adr-refs` reads one,
in the tree as the plan leaves it, and that rule reads no hook the tree's blob list pins. Where the
project and the new release both changed `.githooks/nuc.blobs`, the plan leaves the project's
list. A hook the plan writes from the new release and the project's list does not pin is then
read, and its citation of a `NUC-` identifier the release lacks is a judgment. That judgment asks
for a change to a file that `hooks/pin` holds to the release's shim byte for byte. The review of
ticket 08 of nuc 0.16.0 found it, by a contract test that asserts the whole output. The maintainer
decided on 2026-12-27 that `nuc upgrade` reads no citation in a hook the blob list of either the
new release or the plan pins.

The rest of this section is the context of API-upgrade-from-v0-16-0, as it stood.

This ADR carries every clause of API-upgrade-from-v0-15-0 but one. It moves the earliest old
release. From `nuc` 0.16.0, `nuc` decides template releases from v0.16.0 on
(API-releases-from-v0-16-0). The maintainer decided on 2026-12-26 that `nuc upgrade` follows that
floor. A project on v0.15.x takes up v0.16.0 with `nuc` 0.15.0. So the earliest old release moves
to v0.16.0, and the reason `old` names `nuc` 0.15.0. The replay of this repository's take-ups goes
with the parity harness (TEST-copied-tables-record-the-bash), so the Enforcement no longer names it.

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of API-upgrade-from-v0-15-0, as it stood.

This ADR carries every clause of API-upgrade-across-the-cut but two. It moves the earliest old
release, drops the clause of the runner across the cut, and adds one clause.

- **The floor.** From `nuc` 0.15.0, `nuc` decides template releases from v0.15.0 on. The maintainer
  decided on 2026-12-26 that `nuc upgrade` follows that floor. A project on an earlier release
  takes up v0.15.0 with `nuc` 0.14.0, the last that takes up across the cut. So the earliest old
  release moves to v0.15.0, and the clause of the runner across the cut goes with the releases
  that had a runner.
- **The template's own work.** `nuc upgrade` wrote each path a release adds into the project, the
  template's `docs/plan/` and `docs/backlog/` included (nuc-tools#231). A plan is the template's
  unfinished work, and a backlog entry records a finding about the template; neither is a
  project's to take up. The notes of v0.16.0 had to name two such files for the project to delete.
  [NUC-large-work-is-planned §2](NUC-large-work-is-planned.md) places the plan under
  `docs/plan/`, and [NUC-large-work-is-planned §7](NUC-large-work-is-planned.md) the backlog under
  `docs/backlog/`, so what lies there is always the repository's own work. The template
  preferred, on #231, that `nuc upgrade` write no path there and list each.

The rest of this section is the context of API-upgrade-across-the-cut, as it stood.

G-4 asks that a project taking up a template release run `nuc upgrade`, which applies the
mechanical migrations and lists what needs judgment.

The command was first decided on the belief that every release from v0.9.0 on ships a `nuc.toml`.
Only v0.12.0 and later do. A project on v0.9.0 to v0.11.1 has no `nuc.toml`, and that decision
refused such a project, as `nuc check` refuses a missing one. So it refused the take-up of v0.12.0
from those releases, the one that puts the project's hooks on `nuc`. A replay of this repository's
own take-ups of v0.11.1 and v0.12.0 showed it. A later record kept that decision
and judged a `nuc.toml` only where there is one.

This ADR keeps that record and changes one point: the earliest old release. From 2026-12-20 on,
`nuc` decides template releases from v0.14.2 on
([API-releases-nuc-knows](API-releases-nuc-knows.md)). The maintainer decided
that `nuc upgrade` follows that floor. A project on an earlier release takes up v0.14.2 with `nuc`
0.8.0, the last that takes up from its release, and from then on with the newest `nuc`.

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

- [API-command-line-and-exits](API-command-line-and-exits.md) holds every command of `nuc` to
  one output and to the exit codes 0, 1, and 2. A judgment is a finding: a file, often a line, and a
  reason. It fits that contract as it stands, unlike the report of `nuc measure` or `nuc sense`.
- [ARCH-rules-hooks-plans-with-findings](ARCH-rules-hooks-plans-with-findings.md) keeps every
  decision in a pure function and every effect in `src/shell/`.
- [API-toml-rules-and-hooks](API-toml-rules-and-hooks.md) reads the release a
  project carries from its `Template release` line. It leaves open how `nuc upgrade` moves it. Its
  *Fail closed* stops `nuc` where `nuc.toml` is missing, `nuc hook` excepted, and `nuc measure`
  reads no `nuc.toml` at all. Its *Out of scope* leaves how `nuc upgrade` moves a project between
  releases to G-4. So this ADR decides how `nuc upgrade` judges a `nuc.toml`, and that ADR decides
  every other command.
- [SEC-git-transport-on-users-route](SEC-git-transport-on-users-route.md) and
  [SEC-repository-commands-neutralized-in-submodules](SEC-repository-commands-neutralized-in-submodules.md)
  bind every git `nuc` spawns. `nuc` runs no command the repository configures (Q-7).
- `nuc` reaches no network in checks and hooks (Q-11). It writes only inside the repository (Q-8)
  and reads nothing outside it (Q-12). It acts on no other repository (Q-9).
- [DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md) keeps the code with effects with the
  maintainer. `nuc upgrade` is the first command that writes many files of a project's tree.

The base has the same shape from template release v0.9.0 on: `docs/adr/NUC-*.md`,
`docs/adr/NUC.blobs`, and `AGENTS.md`. Every release from v0.12.0 on carries a `nuc.toml`, but a
project may have dropped its own.

Template release v0.15.0 ships no `scripts/` and no runner (issue #203). `nuc` carries the list of
that release (API-gate-runs-runner-lists §13), and `nuc gate` refuses a tree of it that still has
a runner. A project of v0.14.5 often adds `run` lines of its own to `scripts/check-all.sh`, as this
repository does. Under API-upgrade-from-v0-14-2, the template removes the runner, and the project
changed it, so the runner stays as a judgment of reason `kept`. The project's own lines would then
be lost to the gate, or the gate would refuse the tree. A project declares such a check in
`nuc.toml` with a label and an argument vector (SEC-gate-judges-in-ci §3). From v0.15.0 the step
`nuc gate --ci` of `checks.yml` runs every declared check, so `checks.yml` needs no new step
(SEC-gate-judges-in-ci §8).

This ADR carries the decision of API-upgrade-from-v0-14-2 over word for word and adds one
clause, the runner across the cut. The maintainer decided on 2026-12-24 that a line
`nuc upgrade` cannot move is a finding. It stands as a comment in `nuc.toml`, so that no line is
lost.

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
- **Sourced files:** the rule for every other path may delete a file that an own script sources.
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
  - It is written by the writer of `nuc blobs` (API-nuc-blobs-writes-lists). It takes the new
    release's list, and each hook line holds the blob of that hook as the plan leaves it.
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
  - Where `nuc.toml` carries a judgment of an earlier reason, nothing of it is edited. That
    judgment's message names the checks this clause would edit.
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
- **Citations:** each line that names a `NUC-` identifier the new release lacks is a judgment at its
  `file:line`. The lines are read outside the base, in the tree as the plan leaves it. A citation
  is read as the rule `docs/adr-refs` reads one, and a code span is none
  ([NUC-adrs-are-named-by-category §6](NUC-adrs-are-named-by-category.md)). Copies of another
  record are listed as well, and
  [TEST-copies-keep-foreign-identifiers](TEST-copies-keep-foreign-identifiers.md) has them left. No
  citation is moved. A hook that the new release's `.githooks/nuc.blobs` pins, or the list as the
  plan leaves it, is read for no citation.
- **Skipped releases:** the release after `vX.Y.Z` is `vX.Y.(Z+1)`, `vX.(Y+1).0`, or
  `v(X+1).0.0`. When the new release is none of these, one judgment says that the notes of the
  releases between the two were not read.
- **The template's own work:** a path under `docs/plan/` or `docs/backlog/` is never written or
  deleted. Where the new release's entry differs from the old's, the path is a judgment of reason
  `template`, whatever the project's entry holds. Where the two releases agree, nothing. This
  clause decides before the rule for every other path and before the links.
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
  - **The minimum:** `minimum` is merged as one value, its text between the quotes.
    - Where the project's value equals the old release's, the new release's value is taken.
    - Where the new release's value equals the old release's, the project's value stays.
    - Where the project's value equals the new release's, it stays.
    - Otherwise the project's value stays, and the line of `minimum` is a judgment of reason
      `both`.
  - **The rest:** the rest of the file is its text without the lines of the `rules` array and the
    line of `minimum`. In a tree without `TEMPLATE-SETUP.md`, the setup tables are left out too.
    The three rests decide as every other path does.
    - Where the project's rest equals the old release's, the file is written from the new
      release's text.
    - Otherwise the file is written from the project's text.
    - The new release's rest may differ from the old's, and the project's rest from both. The rest
      is then a judgment of reason `both` on `nuc.toml` without a line. The merged array and the
      merged minimum are still written.
  - The file written is that text with its `rules` array and its `minimum` replaced by the merged
    ones. It may be the new release's text in a tree without `TEMPLATE-SETUP.md`. Its setup tables
    are then left out, and the project's setup tables follow at its end.
  - The file keeps the project's mode. It is written only where its bytes differ from `HEAD`'s.
  - The clause *Declared checks* then edits the file as the plan leaves it.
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
    [API-command-line-explains-clauses](API-command-line-explains-clauses.md) under one of three
    rules. `upgrade/citation` has the reason `removed`, and `upgrade/notes` the reason `skipped`.
  - `upgrade/file` has ten reasons. `template`: a path of the template's own work that the
    release adds, changes, or deletes. `setup`: a setup part that the release adds or changes, in a
    tree without `TEMPLATE-SETUP.md`. `both`: both sides changed the path, or the `minimum` or the
    rest of `nuc.toml`. `deleted`: the project lacks a path the template changed. `added`: the
    working tree keeps a file or a directory at a path the plan writes, or a file above it. `kept`:
    the template removes a path the project changed. `sourced`: a line of an own script that
    sources a file the plan keeps for it. `check`: a declared check dropped for its deleted script,
    or one on a deleted file that the plan cannot edit. `link`: a symlink or a submodule. `mode`: a
    mode the working tree cannot carry.
  - A path where several reasons hold carries the first in the order `template`, `setup`, `link`,
    `both`, `deleted`, `added`, `kept`, `sourced`, `check`, `mode`.
  - The rules are explained by `nuc explain`. Their keys join the list kept beside the contract
    test. `nuc.toml` turns none of them on or off.
  - The summary on the standard error names both tags and the notes of the new release to read.
    It counts the paths written, deleted, and listed.
- **Exit codes:** 0 when the plan is written and holds no judgment, 1 when it holds one, 2 when it
  cannot decide. A refusal before the first write writes nothing. Each refusal of its own ends in
  `[upgrade/run:<reason>]`:
  - `usage`: no tag, or more than one argument;
  - `main`: `main` is checked out;
  - `changed`: the working tree or the index differs from `HEAD`;
  - `release`: the release line is `unreleased`, forked, or unreadable;
  - `old`: the old release is before v0.16.0; the message names `nuc` 0.15.0, which takes it up
    to v0.16.0;
  - `floor`: the tree has `scripts/check-all.sh`; the message names `nuc` 0.15.0, as
    API-floor-at-v0-16-0 §1 decides;
  - `order`: the new release is not above the old;
  - `ref`: a ref is missing or not a tag of its name;
  - `version`: the new release's `nuc.toml` asks for a newer `nuc`, or this one cannot read it;
  - `path`: a path to write fails the guards above;
  - `write`: a write failed after the first; the message names the paths written so far.

  A cause the reading of git refuses, as a missing object or a filter not decided, exits 2 under
  the key that reading gives.

**Out of scope:** what a human does: fetching a tag, moving citations by a map, and merging a file
both sides changed. Also the content of the notes, and a take-up from before v0.16.0, which `nuc`
0.15.0 does, or by a fork. Of `nuc.toml`, the clauses above merge its `rules` array and its
`minimum`, leave out its setup tables, and edit its declared checks. Every other key and table of it
follows the rule for other paths and nothing more. The normalize skill calling `nuc upgrade` is the
template's.

## Latitude

None.

## Alternatives considered

- **The release's `rules` list written whole, with the project's own rules added** — the fix the
  backlog entry names. But a rule the project turned off would come back at each take-up.
- **The array judged per rule where both sides changed the same rule** — the other half of that
  fix. But membership has no change by two sides that differ, so the judgment never fires.
- **The merged rules in the order of the project** — the project's order stays. But a rule the
  release adds has no place in it, and the release's order is the one its `nuc.toml` documents.
- **`minimum` always the release's** — one rule for the whole file. But this repository's 0.16.1
  would fall to the 0.15.0 of v0.17.0, below the shims its hooks run.
- **`minimum` the higher of the two values** — no judgment ever. But it decides for the project a
  value neither side chose. A project may also have lowered it on purpose.
- **`nuc.toml` merged as TOML, key by key and table by table** — every key merged. But it needs a
  writer of TOML that keeps comments, and the declared checks are read by text already.
- **The setup parts written, and each listed as a step of the take-up** — the second fix the
  backlog entry names. But the project then deletes each by hand, as the session did on
  2026-12-25.
- **The setup parts read from a file of the release** — a move of a part needs no release of `nuc`.
  But each release would keep the file in step, and a part missing from it lands in a project
  unseen, as with the template's own work.
- **A set-up project told by `.agents/skills/setup-project/`** — the skill is the core of the
  setup. But the guide is the file the setup reads first and the close removes, and the backlog
  entry names it.
- **A setup part the release deletes listed too** — as the template's own work lists a deletion.
  But a tree without the guide has no setup part to lose, and a listing there asks for nothing.

- **The hooks' list from the row of `src/pin.rs` for the release** — the fix the backlog entry
  names. But the new release's list is at hand, and a release `nuc` does not carry yet has no row.
- **The hooks' list left a judgment** — no change. But its content follows from the hooks the plan
  writes, and a hand that writes it wrong fails `hooks/pin`.
- **Declared checks listed, never edited** — `nuc upgrade` keeps out of `nuc.toml`. But each such
  check is the same edit by hand, and the gate fails on it until then.
- **A dropped table left as a comment** — what a runner line that cannot move becomes. But a
  declared check of a deleted file has nothing left to run.
- **Drop only the deleted argument, the script among them** — one rule for every string. But
  `bash x.sh docs/a.md` with `x.sh` deleted would run `bash docs/a.md`.
- **Drop a table only where every file it names is deleted** — no list of interpreters. But the
  table above keeps running with its script gone.
- **Drop the table where the first argument after an interpreter is deleted** — what the
  maintainer first chose. But an option with a value, as `python -m mod` or `bash -o pipefail x.sh`,
  moves the script, and a guess drops a check that still runs.
- **The forms of `source` read by a parser of bash** — every quote and heredoc known. But it is a
  second reader of bash in `nuc` for one rule, and a miss there drops a file. The split by text
  errs toward keeping.
- **A line in a heredoc or a string left out** — fewer kept files. But that needs the parser above,
  and a file kept by a false reading costs one judgment, while one deleted costs a broken script.
- **Keep every file of `.agents/lib/` and `scripts/lib/`** — no reading of scripts. But a project
  keeps libraries no script of its own sources, and the notes would still have to say which.
- **Keep the file without a judgment** — the take-up stays at exit 0. But the project then carries
  a file of an old release it never chose, and nothing says why it is there.
- **Delete the file and list the lines** — the plan as it stands, with the lines named. But each
  script that sources it fails until the project restores the file from the old tag.
- **Read every word of a `source` line, by running bash** — every form resolved. But `nuc` runs no
  script of the project (Q-7), and a word with a variable of another name stays unknown anyway.
- **Every file, not only `.sh`** — a script without the suffix is read too. But a file the project
  marks by its first line alone is rare here, and reading every file's lines widens what a take-up
  reads.
- **Read the list as the plan leaves it alone** — the clause as API-upgrade-from-v0-16-0 had it.
  But where the plan leaves the project's list, a hook the plan writes as the release's shim is
  judged for its citation, and the fix the judgment asks for fails `hooks/pin`.
- **Leave it for 0.17.0** — no change now. But 0.16.0 would release a judgment that a project
  cannot act on.
- **Keep the earliest old release at v0.15.0** — what API-upgrade-from-v0-15-0 decided. A project
  on v0.15.x could take up the newest release with the newest `nuc`. But `nuc` 0.16.0 decides no
  tree before v0.16.0, so it would read an old tree it refuses everywhere else; `nuc` 0.15.0 does
  that take-up.
- **Keep the earliest old release at v0.9.0** — what an earlier record decided. A
  project on v0.9.0 to v0.14.1 could take up the newest release with the newest `nuc`. But no
  project that runs `nuc` carries one of them, `nuc` 0.8.0 takes such a project up to v0.14.2, and
  the replays of the take-ups from those releases stay in the parity harness for no project.
- **The earliest old release at v0.12.0, the first that ships a `nuc.toml`** — the take-ups that
  put a project on `nuc` would stay. But no project needs them any more, and the replays would keep
  take-ups from releases no project carries.
- **A `nuc.toml` required** — what this record decided first. But a project before v0.12.0 could not
  take up any release with `nuc upgrade`, the take-up of v0.12.0 among them.
- **The earliest release raised to v0.12.0 to keep a `nuc.toml` required** — the same refusal,
  stated outright. Only the take-ups from v0.12.0 on would use the command.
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
- **Checking out the files with git** — `git checkout refs/template/<tag> -- <path>` as the skill
  does. It runs the repository's filters (Q-7). `nuc` writes the blob's bytes itself.
- **A successor of API-command-line-and-exits with a clause for `nuc upgrade`** — as measure and
  sense got. A judgment is a finding, so the contract holds as it stands, and its citations need not
  move.
- **The runner across the cut kept as a judgment of reason `kept`** — what API-upgrade-from-v0-14-2
  decides. It needs no new clause. But `nuc gate` refuses a tree of v0.15.0 with a runner, and
  each project with a line of its own would move it by hand.
- **The runner kept with only the lines not moved** — nothing of the project stays outside its
  runner. But `nuc gate` refuses that tree until the project removes it, and a red take-up of a
  release is what the command exists to avoid.
- **A line with an operator handed to `bash -c`** — it would move every line. But no declared
  check runs through a shell (SEC-gate-judges-in-ci §4).
- **A step in `checks.yml` per moved check** — the form the other kind of step takes. From v0.15.0
  the step `nuc gate --ci` runs every declared check, and a step written into the project's
  workflow is a change of a file the project owns.
- **The runner across the cut kept in 0.15.0** — what API-upgrade-across-the-cut decided. A
  project on v0.14.x could take up v0.15.0 with the newest `nuc`. But `nuc` 0.15.0 decides no tree
  before v0.15.0, so it would write a tree it then refuses; `nuc` 0.14.0 does that take-up.
- **The template's own paths read from the release** — a file of the release that names them, for
  `nuc` to leave out. It would follow a move of either place without a release of `nuc`. But every
  release would keep one more file in step with its tree, and a path missing from it lands in a
  project unseen, which is the defect of #231 again. The two places are fixed in one ADR of the
  template, and a move there is a release of `nuc` too.
- **The template's own paths written, and named in the notes** — what v0.16.0 did. No change of
  `nuc`, but each release that adds a plan or an entry names its files, and a project that misses
  the sentence keeps them, read as its own work.

## Sources / Prior art

- `docs/backlog/upgrade-leaves-the-rules-list-to-a-merge.md` and
  `docs/backlog/upgrade-writes-setup-parts-without-template-setup.md`, from ticket 02 of
  take-up-v0-15-0.
- The `nuc.toml` of the template's v0.17.0, its `rules` array and its comment on the tables whose
  label starts with "Setup ", as `git show refs/template/v0.17.0:nuc.toml` prints it.
- The paths of the setup parts in the template's v0.17.0, as `git ls-tree -r refs/template/v0.17.0`
  lists them.
- Ticket 12 of nuc-0-16-1, on the merge of membership and on `docs/check-lists` in v0.17.0.
- [git-merge-file](https://git-scm.com/docs/git-merge-file) and the three-way merge of a scalar: a
  value changed on one side only takes that side, and two different changes conflict.
- The maintainer's decisions of 2026-12-28 on the `rules` array, the `minimum`, and the setup
  parts.

- The hand-off of #253 (b8412544, *Doubts*), and its review rounds d8221dd1 and 523438df.
- hivevm/nuc-tools#236, the template's comment of 2026-12-26 on the declared checks of deleted
  files.
- `docs/backlog/upgrade-writes-hooks-without-their-pin.md`, from ticket 13 of nuc-0-16-0.
- The maintainer's answers of 2026-12-28.
- Bash Reference Manual, *Lists of Commands*, *Compound Commands*, and *Escape Character* —
  <https://www.gnu.org/software/bash/manual/bash.html>.
- The template's tags v0.9.0, v0.10.0, v0.11.0, and v0.11.1 hold no `nuc.toml` at their root, and
  v0.12.0 and v0.12.1 hold one, as `git ls-tree` lists them.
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
- This repository's `scripts/check-all.sh`, whose own `run` lines run the Rust toolchain and
  the parity harness beside the template's lines.
- The maintainer's answer of 2026-12-24 on a line that cannot move.
- nuc-tools#231, with the template's comment of 2026-12-26 that prefers the first form, and the
  probe on a clone of hivevm/nectar that wrote three paths of v0.16.0.
- The maintainer's decision of 2026-12-26 on the floor at v0.15.0.
- The maintainer's decision of 2026-12-26 on the floor at v0.16.0.
- The review of ticket 08 of nuc 0.16.0, on the whole output of the pin's judgment, and the
  maintainer's decision of 2026-12-27.
- nuc-tools#254, with its count of the own scripts that source `.agents/lib/` on 2026-12-27, and
  this repository's take-up of v0.15.0 on 2026-12-25, which deleted two files of `scripts/lib/`.
- The maintainer's decision of 2026-12-28 to land it in nuc 0.16.0.

## Consequences

- Positive: a take-up is one command and a list (G-4). A project several releases behind takes up
  the newest in one run. The notes of a release no longer need to name each file. A file the
  project changed is never overwritten.
- Positive: a judgment is a finding, so a hand-off can paste the list and a reviewer can check each
  line was settled.
- Negative: a template file the project never touched but should not carry, such as one only the
  template needs, is still taken up. The project deletes it once; from then on it is a judgment of
  reason `deleted` at each release that changes it.
- Negative: the template's README changes at nearly every release, since its release line does,
  and a project's README is its own. So `README.md` is a judgment of reason `both` at nearly every
  take-up, beside the release line `nuc upgrade` moves.
- Negative: a re-cut still has its citations moved by hand with `remap.sh`. A repository that keeps
  copies of an older record, as this one does, gets their lines listed at each re-cut and exits 1.
- Negative: the rule for skipped releases reads only the two versions. A patch cut on an older line
  after the next minor, as a v0.12.2 after v0.13.0, goes unlisted.
- Negative: the shell gains a writer of many paths, which the structural test and the security
  tests have to hold to Q-7 and Q-8.
- Positive: a take-up writes nothing of the template's own plan and backlog, and lists each path,
  so the notes of a release need not name them (G-4).
- Negative: a project that wants a backlog entry of the template copies it by hand.
- Negative / trade-offs: a project on v0.15.x takes up v0.16.0 with `nuc` 0.15.0 first, and then
  moves to the newest `nuc`.
- Positive: a take-up keeps a library an own script sources and names each line, so the
  template can remove its library without breaking the projects (G-4).
- Negative: a line that sources a file in another form, such as through a variable of another
  name, is not read, and the file it names is deleted as before.
- Positive: a take-up writes the hooks' list, and drops what the declared checks name of the files
  it deletes, so the gate runs after it without a hand edit of either.
- Negative: `nuc upgrade` now edits `nuc.toml`, a file of the project's, by text. A table in a form
  it does not read stays a judgment.
- Negative: a dropped check whose label a workflow names after `--only` leaves that label to no
  check, and `github/check-lists` then fails it as `label`.
- Negative: the hooks' list is written whole from the new release's, so a comment the project
  edited in `.githooks/nuc.blobs` is overwritten.
- Negative: a separator in a string or a comment, and a line in a heredoc, keep a file no script
  sources.
- Positive: a take-up writes the release's `rules` list into `nuc.toml` and keeps the project's own
  rules and the rules it turned off, so `nuc check` runs the new release's list after it (G-4).
- Positive: a project that raised its `minimum` keeps it across a release that left it.
- Positive: a project without `TEMPLATE-SETUP.md` gets no setup part, and each one the release adds
  or changes is listed (G-4).
- Negative: the rest of `nuc.toml` is still a judgment of reason `both` where both sides changed it,
  as a header comment both edited. That judgment keeps the declared checks unedited.
- Negative: a `rules` array not one rule per line leaves the whole file to the rule for other
  paths.
- Negative: a project that drops its guide before the setup is done gets no setup part of a later
  release.
- Follow-ups: a machine-readable map of a re-cut in the template, which would let `nuc` move
  citations; the template's normalize skill calling `nuc upgrade` in section 7.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-upgrade-merges-rules-and-setup` and
`G-4`. On fixtures with two template tags under `refs/template/` it must check the following:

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
  v0.15.0 refuses with `old` and names `nuc` 0.15.0, and one of v0.16.0 does not.
- A project without a `nuc.toml` takes up a release, and so does a project whose new release ships
  none. A new release whose `nuc.toml` this `nuc` cannot read refuses with `version`.
- A judgment exits 1, and a plan without one exits 0.
- A release that adds a plan, a backlog entry, and an ADR writes the ADR and lists the other two
  with `upgrade/file:template`. A release that changes or deletes a path under `docs/plan/` or
  `docs/backlog/` lists it with the same key and changes nothing there.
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

The core of `nuc upgrade` must have unit tests on three trees as values. `tests/functional_core.rs`
must cite this ADR and hold the core to no effect. It lists the shell function that writes in
`tests/functional_core.writers`. `tests/isolation.rs` must cite it and check the following:

- No filter or `textconv` driver of the repository runs (Q-7).
- Each path the guards refuse ends the run before any write (Q-8). Among them are a symlinked
  ancestor in the working tree and a tree entry with a `.git` alias, a `..`, or a backslash.

