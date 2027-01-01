# API-close-always-removes-budget-list: `nuc setup` with `--open` or `--close` does the template setup's two acts in one command, the core's part and then the GitHub adapter's, as the template's two setup scripts did, on a tree that no longer ships them, with the rules on the repository itself, the close's writes and their side effects named, and the template's budget list removed wherever it stands

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc setup` command, its source in the shell and in the core, the files it reads, writes, and removes, the rules it runs for `--open`, its refusals and keys, and the tree it acts on, among them `docs/budget.txt`, which the close removes wherever it stands
- **Supersedes:** [API-setup-close-removes-budget-list](API-setup-close-removes-budget-list.md)

## Context

The template sets a new project up by `TEMPLATE-SETUP.md`. Two of its acts are scripts. The
core's `.agents/skills/setup-project/setup.sh --open` lists what the setup still leaves open, for a
session that resumes it. `--close` removes the setup file and what exists only for it. The GitHub
adapter's `.github/scripts/setup.sh` does the same for the adapter's own files, with the same
option, run after the core's, since the core names no file of the host (NUC-host-is-an-adapter §5).
Both run on instruction, since `--close` changes the tree (NUC-checks-run-by-nuc §5).

NUC-template-bash-moves-into-nuc has the template's bash move into `nuc`, with the interface of
the scripts. The template proposed this port on nuc-tools#288. The maintainer decided on 2026-12-30
that one command runs both parts, and that it ships in `nuc` 0.16.8, a patch under
OPS-nuc-minor-names-its-floor. The plan is `docs/plan/port-template-bash/`.

Each tree `nuc` decides, from template release v0.16.0 on, still ships both scripts. Until a
template release deletes them, a tree would carry two implementations of one step. The maintainer
decided on 2026-12-30 that `nuc setup` refuses such a tree.

The core's `--open` copies the tree without `TEMPLATE-SETUP.md` into a temporary directory and runs
`nuc check` there. That copy is written outside the repository, which Q-8 forbids `nuc`. The
maintainer decided on 2026-12-30 that `nuc` reads the rules in-process instead.

The core's `--close` edits three files and removes files and directories one by one. Where a write
fails half way, the tree is left half closed, and the script says nothing of it. The maintainer
decided on 2026-12-30 that `nuc` plans the close and refuses before its first write. `nuc upgrade`
does the same (API-upgrade-deletes-the-budget-list).

The close tells the template's plan and backlog from the project's by the commit that added
`TEMPLATE-SETUP.md`. Only git knows that commit.

API-setup-runs-core-then-adapter named the ways the command differs from the scripts and said there
were no others. The review of `--open` on 2026-12-30 found two it did not name. The script's copy
was a fresh repository: `git init`, every file not ignored added, and no commit. `nuc` reads the
repository itself, its history, index, and `origin/main` included. And the script dropped a refusal
of `nuc check` and listed the rest with exit 0, where `nuc` exits 2. The maintainer decided on
2026-12-30 to keep both and name them.

API-setup-reads-the-repository-itself named them and again said there were no others. The review of
`--close` on 2026-12-30 found five it did not name. The script printed each removal as it went;
`nuc` prints once every write is done. The script wrote an edited file in place with `cat >`;
`nuc` writes a file beside it and renames it over it. The script's `sort` followed the caller's
locale; `nuc` sorts by bytes. The script handled a name of no UTF-8 by its bytes; `nuc` does not
decide it. And where a directory stood at a path the close removes, the script's `rm` printed an
error; `nuc` leaves the directory and says nothing. The maintainer decided on 2026-12-30 to keep
all five and name them.

API-setup-close-names-its-writes named the five. The second review of `--close` on 2026-12-30 found
two of them told short. Under `docs/plan/` and `docs/backlog/`, the script also printed a line
`removed:` for a directory it could not remove. And the rename has effects of its own: a file whose
bytes stay is not written, a file the user may not write is replaced all the same, its owner and
its extended attributes are not kept, and a path already standing beside the file refuses the
write. The maintainer decided on 2026-12-30 to name them as well.

API-setup-close-names-side-effects named the seven. API-setup-close-removes-budget-list restated it
whole and added one path,
the template's budget list `docs/budget.txt`. The list counts the words of the template's rule
text. The core's script of v0.18.0 kept it, so the close kept it too.

From `nuc` 0.16.10 on, the budget rules report nothing on a tree without `TEMPLATE-SETUP.md`
(clause 4 of API-budget-silent-on-derived-trees). A closed setup is such a tree. So the list stays
there unread, a count of text the project may not edit.

Template release v0.19.0 moves the ratchet to OPS-template-rule-text-is-budgeted and deletes the
template's budget ADR, `docs/adr/NUC-rule-text-is-budgeted.md`. Up to v0.18.0, clause 2 of that
file binds a project: the list belongs to the template, and a take-up replaces it. So a tree before
the cut keeps the list, and a tree from the cut on loses it. API-setup-close-removes-budget-list
told the two apart by the tree's own `NUC-` files: where that file stands, the tree is before the
cut.

API-budget-silent-on-derived-trees bears on the list twice, and both stay true:

- its clause 11 refuses `nuc budget --lower` on a derived tree, since the list is the template's,
  which a take-up replaces. The refusal keys on `TEMPLATE-SETUP.md`, and the close removes that
  file too;
- its Out of scope leaves the list itself, "which is to leave derived projects with the take-up of
  v0.19.0". API-setup-close-removes-budget-list took that up for the close, from the same release
  on.

OPS-template-rule-text-is-budgeted is not set aside. Its *Applies to* names the budget list of
hivevm/nuc, and its Out of scope leaves the derived tree to an ADR of this repository. So it binds
the template's tree alone, and the close never acts there: it refuses the template's title.

The maintainer decided on 2026-12-31, as decision 3 of `docs/plan/take-up-v0-19-0/spec.md`, that
the close removes the list. The removal changes a public interface, so it needed an ADR first
(NUC-decisions-are-proposed-then-accepted §1). Clause 12 of API-setup-close-names-side-effects
lists the differences from the script as the only ones. A project changes an ADR in force only by
a successor (NUC-decisions-are-proposed-then-accepted §6). So API-setup-close-removes-budget-list
superseded it.

Since `nuc` 0.19.0, `nuc` refuses every tree before template release v0.19.0
(API-floor-at-v0-19-0). Template release v0.19.0 deleted `docs/adr/NUC-rule-text-is-budgeted.md`.
So no tree the close runs on holds that file from a release, and the condition of clause 6 of
API-setup-close-removes-budget-list decides nothing. It keeps a constant, a read of the shell, and
a value of the core for a tree that a project builds by hand. The hand-off of #337 named this under
*Doubts*. API-floor-at-v0-19-0 voids that bullet for every tree `nuc` decides. A tree built by hand
still reaches it, so its words stay until a successor drops them.

The maintainer decided on 2027-01-01, on ticket 01 of `docs/plan/revision-2026-12-31/`, that the
close removes the list wherever it stands. This changes clauses 6, 9, and 12 of
API-setup-close-removes-budget-list. A change of a clause of this repository's ADRs is a
supersession, which restates the old ADR whole (DEV-own-clauses-change-by-supersession §1). So
this ADR supersedes it, restates it whole, and keeps each clause's number.

## Decision

We will make `nuc setup` do the template setup's core part, then its GitHub part, as two scripts
did, on a tree without them.

1. **Interface:** `nuc setup` takes exactly one of `--open` and `--close`, and `--repo <path>`. It
   acts on the repository whose root `--repo` names, or the one the working directory is in. No
   mode, two modes, or another argument is a usage error, exit 2.
2. **The old scripts:** where the tree holds `.agents/skills/setup-project/setup.sh` or
   `.github/scripts/setup.sh`, `nuc setup` exits 2 with the key `[setup/<mode>:script]`. Its message
   names each script the tree holds. It reads and writes nothing else first.
3. **The adapter's part:** it runs after the core's part, with the same mode, where the tree holds
   `.github/`. The core's part names no file of the host. Its source lies in a module of its own
   beside the core's (NUC-host-is-an-adapter §2, §5).
4. **`--open`, the core's part:** it changes nothing. Where `TEMPLATE-SETUP.md` is gone, it prints
   the script's line that the setup is done, runs no other part, and exits 0. Otherwise it prints,
   one line each, in the script's order and words:
   - each finding the rules of `nuc check` give on a view of the tree without `TEMPLATE-SETUP.md`.
     Its key names `docs/`, or an area with a `<area>/template-identity` rule in `nuc.toml`. A
     finding that names `TEMPLATE-SETUP.md` is left out;
   - each section of `docs/SPECIFICATION.md` with a line that still reads `…`;
   - step 7, while no entry under *Building blocks* of `docs/ARCHITECTURE.md` names a golden path.

   The rules run in-process on that view. It copies nothing and writes nothing (Q-8). The view is
   the repository itself without `TEMPLATE-SETUP.md`: the rules read its index, its history, and
   `origin/main`, as `nuc check` reads them. Where the rules cannot decide on the view, `--open`
   prints nothing and exits 2 with the refusal of `nuc check` (Q-1).

   It lists nothing on the budget list. The view is a tree without `TEMPLATE-SETUP.md`, where the
   budget rules report nothing (clause 4 of API-budget-silent-on-derived-trees).
5. **`--open`, the adapter's part:** while `TEMPLATE-SETUP.md` exists, it prints the script's line
   for step 6. It does so while no job of `.github/workflows/checks.yml` that runs `nuc gate` has
   a step beside the checkout, the install of `nuc`, and its gate step. A README that names `none`
   for all four of Build, Test, Lint, and Run needs no such step.
6. **`--close`, the core's part:** it removes what the core's script removed:
   - `TEMPLATE-SETUP.md`;
   - the README's note that the project still carries its template setup, and the quoted
     paragraph that starts `Setting the project up`;
   - the row of `TEMPLATE-SETUP.md` in the Project Layout of `CONTRIBUTING.md`;
   - each `[[check]]` table of `nuc.toml` whose label starts with `Setup `, with the comment lines
     directly above it and the blank line before those;
   - `.agents/skills/setup-project/` and `.claude/skills/setup-project`;
   - each file under `docs/plan/` and `docs/backlog/` that the commit which added
     `TEMPLATE-SETUP.md` added, and each directory there left empty. It prints each file removed
     there and each kept;
   - `docs/budget.txt`, wherever it stands. The close reads nothing at
     `docs/adr/NUC-rule-text-is-budgeted.md`.
     - The removal is the last step of the core's part, after `.claude/skills/setup-project`.
     - It removes a file or a link there, as it removes `TEMPLATE-SETUP.md`, and nothing where
       nothing stands. The target of a link stays.
     - No line of the output names it, and it adds no key.
7. **`--close`, the adapter's part:** it removes `.github/ISSUE_TEMPLATE/template-finding.md`.
8. **Refusals of the close:** it exits 2 before its first write in these cases:
   - with `[setup/close:title]` while the README carries the template's title;
   - with `[setup/close:commit]` while no commit holds `TEMPLATE-SETUP.md`;
   - with `[setup/close:outside]` where a path it would read, write, or remove resolves outside the
     repository (Q-8, Q-12);
   - without a key where a name under `docs/plan/` or `docs/backlog/`, or a path the commit of
     `TEMPLATE-SETUP.md` added, is no UTF-8. `nuc` does not decide such a name (Q-1).
9. **The plan:** the core of the close takes the files it edits, the listing of `docs/plan/` and
   `docs/backlog/`, and the paths the commit of `TEMPLATE-SETUP.md` added, as values. It returns
   the edits and removals as a plan, and the shell writes the plan. Where a write fails after the
   first, `nuc setup --close` exits 2 with `[setup/close:write]`. Its message names what was
   written and what is left. It restores nothing. It writes an edited file only where its bytes
   change: into a file beside it, made anew with its mode, then renamed over it. Where a path
   already stands beside the file, the write is refused, and that path is neither written through
   nor removed (Q-8, Q-12). A directory that stands where the plan removes a file stays, and no
   line names it.
10. **Output:** each line of each part goes to the standard output, the core's part first. The
    close ends with the line `Template setup closed. Run the checks: the rule docs/template-identity
    names what the setup left open.`, and then, where the adapter's part ran, `The GitHub adapter's
    part of the setup closed.` The close prints its lines once every write is done. Every refusal
    goes to the standard error, with its key where it has one. The removal of `docs/budget.txt`
    adds no line.
11. **Exit codes:** 0 once the listing is printed or the setup is closed; 2 on a usage error and
    on each refusal.
12. **Differences from the scripts,** in these ways alone:
    - one command runs both parts, the adapter's where the tree holds `.github/`;
    - it takes `--repo` and acts on that repository, not on the one the script lies in;
    - it refuses a tree that holds either script;
    - `--open` reads the rules in-process on a view of the tree, with no copy and no `tar`, and
      needs no `nuc` on the `PATH`;
    - `--open` reads the repository itself, not a fresh copy. A file git does not track is no
      tracked path. The rules that read the history or `origin/main` read them;
    - `--open` exits 2 and lists nothing where the rules cannot decide on the view, where the script
      listed the rest and exited 0;
    - `--close` refuses before its first write, and names what it wrote where a write fails;
    - `--close` prints its lines once every write is done. Where a write fails, the standard
      output stays empty, where the script had printed each removal before it;
    - `--close` replaces an edited file by a file renamed over it, where the script wrote it in
      place. A hard link to the file no longer shares it (Q-8). Its owner and its extended
      attributes are not kept. On Unix, a file the user may not write is replaced, where the
      script's `cat >` failed, since the rename asks only for the directory's write permission;
    - `--close` writes no edited file whose bytes stay, where the script wrote each anew;
    - `--close` refuses the write where a path already stands beside an edited file;
    - `--close` sorts the files it keeps by their bytes, not by the caller's locale;
    - `--close` refuses a name of no UTF-8 without a key, where the script handled its bytes;
    - `--close` leaves a directory that stands where it removes a file and says nothing of it.
      The script's `rm` printed an error there, and under `docs/plan/` and `docs/backlog/` the
      script also printed a line `removed:` for it;
    - it refuses a path that resolves outside the repository;
    - `--close` removes `docs/budget.txt`, where the script kept it;
    - the close's last line names no adapter's script to run, since the same command ran it;
    - its refusals carry the keys of `nuc`.

**Out of scope:**

- the steps of `TEMPLATE-SETUP.md` a session does by hand;
- the take-up of this command by the template;
- Dependabot's configuration, which the template's proposal names;
- `nuc upgrade`, which leaves the setup parts out of a tree without `TEMPLATE-SETUP.md`, and
  deletes the budget list there from v0.19.0 on (API-upgrade-deletes-the-budget-list);
- the budget rules and `nuc budget --lower` (API-budget-silent-on-derived-trees);
- the template's list and its ratchet on the template's tree (OPS-template-rule-text-is-budgeted).

## Latitude

How the view without `TEMPLATE-SETUP.md` is built for the rules is the implementer's: a listing
that leaves the file out, or a tree that answers its reads as missing. It needs no ADR.

## Alternatives considered

- **Two commands, `nuc setup` and `nuc setup --host github`** — the split of the scripts stays
  visible. But a session would run two commands where one does, and the template proposed the
  form with the adapter's part inside.
- **Run on a tree that still holds the scripts** — usable at once. But a tree would carry two
  implementations of one step until the template deletes the scripts, and the two could differ.
- **Refuse only `--close` there** — `--open` changes nothing. But the same two implementations
  would list what is open, and a session would not know which one to trust.
- **The view as a fresh copy: every file not ignored tracked, and no history** — the script's
  findings, a new file at the top level among them. But the view would track what the repository
  does not, and the rules that read the history would read none, where `nuc check` reads both.
- **`--open` lists the rest where the rules cannot decide,** as the script did — a listing on every
  tree. But it would say nothing of the rules that did not run, against Q-1.
- **`--open` on a copy, as the script does** — the closest parity. But the copy is written outside
  the repository, against Q-8. A copy under the git directory would write in a mode that changes
  nothing.
- **The close's core asks and acts through a trait,** as ARCH-branch-cores-act-through-shell
  decides for `nuc branch`. That form is for a core whose next question depends on an answer.
  The close asks a fixed set: three files, two listings, and one commit. So its core takes them as
  values and returns a plan, as the core of `nuc upgrade` does.
- **A rollback of a failed close** — a tree never left half closed. But it needs a copy of each
  file, and its own failure, and `git restore` brings each file back already.
- **Print each line as the close goes,** as the script did — the output shows how far it got. But a
  write that fails would leave lines that the refusal contradicts. The refusal names what was
  written instead.
- **Write an edited file in place,** as the script's `cat >` did — a hard link stays shared. But
  a write that fails half way leaves the file cut, and a hard link carries the bytes out (Q-8).
- **Sort the kept files by the caller's locale,** as the script's `sort` did — the script's order
  on each machine. But the output would differ between machines, and no test could decide it.
- **Handle a name of no UTF-8 by its bytes,** as the script did — no refusal. But `nuc` reads the
  paths of a plan as text, and a name it cannot decide is refused (Q-1).
- **Name a directory that stands where a file is removed,** as the script's `removed:` line did
  under the plan and the backlog — the user learns of it. But nothing is removed there, and that
  line said the opposite.
- **Write the file beside an edited one whatever stands there** — no refusal. But a link standing
  there would carry the bytes out of the repository, and a file of the user's there would be lost
  (Q-8, Q-12).
- **The close runs the checks afterwards** — one step less. But the script leaves that to the
  session, and a gate run belongs to `nuc gate`.
- **Keep the budget list on a closed tree, as `nuc` 0.16.10 does** — the script's parity. But the
  project keeps counts of text it may not edit, and no rule reads them there.
- **Keep the list where `docs/adr/NUC-rule-text-is-budgeted.md` stands,** as
  API-setup-close-removes-budget-list did — a tree that holds the template's budget ADR keeps what
  that ADR's clause 2 keeps. But from the floor v0.19.0 on, no release ships that file, and the
  condition keeps a constant, a read, and a value that decide nothing on a released tree.
- **Spell the budget ADR once and keep the condition** — no successor. But the close would still
  read a path that decides nothing, and its tests would hold a case that no release builds.
- **Tell the cut by the README's release line** — the close reads the README already. But a line
  `unreleased` or of a fork names no release. And from the floor v0.19.0 on, there is no cut left
  to tell.
- **A line for the removal, such as `  removed: docs/budget.txt`** — the user sees it. But those
  lines name the template's plan and backlog under their heading, and this line would read as one
  of them. The close names neither the setup file nor the skill it removes.
- **Remove the list first, beside `TEMPLATE-SETUP.md`** — the steps of the template's files
  together. But every later step would move in the message of a failed write. As the last step of
  the core's part, it moves only the list of what is left.
- **Narrow API-setup-close-removes-budget-list by an ADR of its own** — no restatement. But its
  clauses 6, 9, and 12 change, and a clause of this repository's ADRs changes only by a
  supersession (DEV-own-clauses-change-by-supersession §1).

## Sources / Prior art

- The template's `.agents/skills/setup-project/setup.sh` and `test-setup.sh`, and
  `.github/scripts/setup.sh` and `test-setup.sh`, at v0.18.0, the same as at v0.16.0 and v0.17.0.
- `TEMPLATE-SETUP.md` of v0.18.0.
- The template's proposal on nuc-tools#288, and the maintainer's decisions of 2026-12-30 on it.
- NUC-host-is-an-adapter, NUC-checks-run-by-nuc, NUC-template-bash-moves-into-nuc.
- [API-upgrade-deletes-the-budget-list](API-upgrade-deletes-the-budget-list.md), whose plan and
  refusal `write` this close follows.
- [API-setup-reads-the-repository-itself](API-setup-reads-the-repository-itself.md) and
  [API-setup-close-names-its-writes](API-setup-close-names-its-writes.md), whose differences this
  ADR names in full.
- [API-remap-names-its-differences](API-remap-names-its-differences.md), which names the sort by
  bytes for `nuc remap`.
- [API-sensors-ported-settings-read-inside](API-sensors-ported-settings-read-inside.md), the port
  of the adapter's other script, and how it names its differences.
- Decision 3 of `docs/plan/take-up-v0-19-0/spec.md`, and the maintainer's decisions of 2026-12-31
  on the scope of the removal.
- `docs/budget.txt` and `docs/adr/NUC-rule-text-is-budgeted.md` of template release v0.18.0.
- [API-setup-close-removes-budget-list](API-setup-close-removes-budget-list.md), which this ADR
  restates whole.
- [API-floor-at-v0-19-0](API-floor-at-v0-19-0.md), the floor that refuses every tree before the
  cut.
- The hand-off of #337, under *Doubts*, and ticket 01 of `docs/plan/revision-2026-12-31/`.

## Consequences

- Positive: a session sets a project up with one command, and runs no bash for it (Q-4).
- Positive: `--open` writes nothing outside the repository, and the close never leaves a half
  closed tree without saying so (Q-8).
- Negative: the command refuses every tree the template ships today. It runs once a template
  release deletes the two scripts, and only its tests run it before then.
- Negative: a fourth file the template adds for the setup needs a release of `nuc`, where today
  the template edits its script.
- Positive: from v0.19.0 on, a closed setup leaves no file of the template's ratchet behind.
- Positive: the close reads no path of a `NUC-` ADR, and the source names the file of the budget
  ADR nowhere.
- Negative: a tree that holds `docs/adr/NUC-rule-text-is-budgeted.md` by hand loses the list at
  the close, though that file's clause 2 keeps it. No template release from the floor on ships
  that file.
- Follow-ups: the criterion of the setup in the specification, beside G-12; the template's take-up,
  which deletes both scripts and their self-tests and names the command in `TEMPLATE-SETUP.md`.

## Enforcement

`tests/contract.rs` must cite this ADR with `Verifies: API-close-always-removes-budget-list`. It
must check the following, on fixture repositories with real git:

- each case of the two scripts' self-tests at v0.18.0 that a tree without the scripts can show,
  with the script's output, by its lines;
- `nuc setup` on a tree that holds either script exits 2 with `[setup/open:script]` or
  `[setup/close:script]`, names the script, and changes nothing;
- `--close` refused for the template's title, for no commit, and for a path outside the repository
  changes nothing;
- a close whose write fails after the first exits 2 with `[setup/close:write]` and names what it
  wrote. It prints nothing on the standard output and leaves the file it failed on whole;
- an edited file keeps its mode, and a hard link to it from outside keeps its bytes;
- a directory where the close removes a file stays, and no line names it;
- a link beside an edited file, leading outside the repository, refuses the write and leaves the
  file outside unchanged;
- the files the close keeps are named in the order of their bytes;
- a name of no UTF-8 under `docs/plan/` is refused with exit 2, and nothing changes;
- `--open` writes nothing, inside the repository or outside it;
- `--open` on a tree whose rules cannot decide exits 2 and lists nothing;
- a tree without `.github/` runs no adapter's part;
- the close removes `docs/budget.txt`, and its standard output stays as on a tree without the
  list;
- a tree that holds `docs/adr/NUC-rule-text-is-budgeted.md`, as a file or as a link, loses the
  list all the same;
- a link at `docs/budget.txt` is removed, and its target stays;
- a write that fails before the removal names `docs/budget.txt` among what is left;
- a directory at `docs/budget.txt` stays, and no line names it;
- `--open` prints the same lines on a tree with the list as on one without it.

The unit tests of the close's core in `src/setup/close.rs` cite this ADR. They hold the removal as
the last step of the core's part, on every tree.

`tests/functional_core.rs` must hold the core of `nuc setup` to no effect outside the shell, and
the core's part to no path of the host.
