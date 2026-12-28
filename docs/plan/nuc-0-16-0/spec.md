# Spec: nuc 0.16.0, the floor at template v0.16.0 and what the template asks next

## Problem

Template release v0.16.0 ships no bash. Every derived project is on v0.15.0 or later, as the
template's table on #240 shows, and each can take up v0.16.0 or v0.17.0 with `nuc` 0.15.0. Yet
`nuc` 0.15.0 still carries what only a tree of v0.15.x needs:

- the branches for
  NUC-checks-are-bash (now NUC-checks-run-by-nuc)
  in force: the texts that cite it, the shims' fallback to it,
  the old branch of `traceability/sensor-tests`, and the clauses `traceability/coverage` counts
  for it;
- the paths that read v0.15.0 alone, and keys that no run can reach;
- the parity harness. Its one tree left is the last runner of v0.15.0. From v0.16.0 on there is no
  bash to compare with, and its CI job and declared check still cost each push.

Derived projects meet defects of `nuc` today:

- A project whose product builds in several jobs of its checks workflow must move them to a second
  workflow, with an ADR and a structural test of its own (#227, hivevm/nuc#174).
- A project on another host deletes `.github/`, as `NUC-host-is-an-adapter` allows without an ADR.
  Its gate is red: `checks/declared` fails every declared check as unmatched, and
  `github/check-lists` fails as absent (#229, point 8).
- `nuc branch claim` exits 2 both when another session was first and on a refusal of its own. A
  dispatcher that reads the code alone takes a refusal for a taken ticket (#236, point 7).
- `nuc measure` prints a sum by default, not the form the hand-off's Measures line takes (#236,
  point 8).
- `nuc explain` knows no sensor (#236, point 9).

Smaller defects stand beside them:

- Two gate entries are labelled by scripts no release ships.
- `shell/mode` cites, for a project's own scripts, a clause that does not bind them.
- `nuc branch` reads `nuc.toml` before it refuses the tree's release.
- `hooks/pin` ties neither the `release` line of the hooks' pin to its blobs, nor its rule lines to
  that release.

The template plans three ADRs for v0.18.0, the first release that uses `nuc` 0.16.0 (#240):
`NUC-handoff-has-five-sections`, `NUC-changes-take-three-lanes`, and `NUC-template-work-is-paced`.
Each asks something of `nuc`.

## Solution

A project on template v0.16.0 or later that moves to `nuc` 0.16.0 gets the following:

- it may run its declared checks in several gate jobs of its checks workflow, each a subset by
  label, as long as every declared check runs in one of them;
- on another host without `.github/`, its gate passes without an ADR of its own;
- the gate's entries name no script, and `shell/mode` cites what binds the path it fails;
- on a tree whose merge base names the template's ADR of the sections or of the lanes accepted
  (🟢), `nuc branch ready` refuses a hand-off without its five sections or its lane. The lane is
  read by the `[lanes]` table of the merge base, so a branch can neither turn a check off nor lower
  its lane.
  An empty string in that table is refused where `nuc` reads `nuc.toml`. Each refusal exits
  2 and ends in its key, `[branch/ready:sections]` or `[branch/ready:lane]`, and `nuc explain
  branch/ready` names both. `nuc.toml` takes a `[lanes]` table;
- `nuc remap` does what the template's `remap.sh` did, and `nuc hook merge-adr-index` is the
  driver of the ADR index without a shim between, as v0.18.0 asks.

The rest of what #236 asks comes with `nuc` 0.16.0 too, in tickets 06 to 08:

- `nuc branch claim` exits 3 where another session was first, and keeps 2 for a refusal of its
  own, as every command does; the release notes of 0.16.0 name the new code;
- `nuc measure` prints the hand-off's form, `tokens <n> + <n> cached`, by default;
- `nuc explain` says, for each sensor `nuc sense` ports, what it reads and what it reports;
- `nuc branch` refuses the release first, and `hooks/pin` fails a pin whose lines do not belong
  together;
- `comments/width` leaves out a file `.gitattributes` marks `linguist-vendored` (#250);
- `nuc upgrade` keeps a file the release deletes that an own script sources, and lists each line
  that sources it (#254).

A tree of v0.15.x is refused, with the advice to take up v0.16.0 with `nuc` 0.15.0 first. `nuc`
0.16.0 carries no branch for
NUC-checks-are-bash (now NUC-checks-run-by-nuc) in force, and no parity harness.

## Existing behaviour

- **The floor.** API-releases-from-v0-15-0 (now API-releases-from-v0-16-0) has `nuc` decide each
  release from v0.15.0 on. A tree of
  v0.15.0 is decided as the last runner of v0.15.0 decided it. Each command refuses an earlier
  tree with the reason `floor` and names `nuc` 0.14.0. The floor's contract tests and the
  placement's tests pin it. The same tests move to v0.16.0 and 0.15.0.
- **The verdicts of v0.16.0 and later** must stay, but where an ADR of this plan changes them. The
  copied tables of TEST-tables-copied-from-last-runner, now TEST-copied-tables-record-the-bash, pin
  them and stay, as the record of the bash. The parity tree of the last runner pins them too, and
  goes.
- **The parity harness.**
  TEST-parity-runs-as-declared-check (now TEST-copied-tables-record-the-bash) and
  OPS-toolchain-checks-held-for-gate (now OPS-toolchain-checks-held-without-parity) ran it as
  a declared check, its self-test as another, and its shards as a required job of the second
  workflow. The ruleset on `main` requires that job.
- **The declared checks in CI.** `checks/declared` and `github/check-lists` accept one step
  `nuc gate --ci` for every declared check, in one job
  (SEC-gate-runs-checks-on-files, now SEC-gate-jobs-split-declared-checks, clause 8). The rule
  tests and the declared steps' tests pin it.
- **Another host.** Clause 13 of
  API-gate-runs-runner-lists (now clause 1 of API-gate-runs-the-carried-list) has such a project
  leave the `github/` rules off. The template's `NUC-checks-run-by-nuc` keeps every rule of the
  list on, so the two disagree.
- **The command line.** API-command-line-remap-and-lanes, now API-command-line-and-claim-exits,
  decided `nuc measure`'s last line, the exits of `nuc branch`, and that `nuc branch` reads
  `nuc.toml` before the release. The contract tests, the
  branch tests, and the measure tests pin them.
- **The keys.** Clause 6 of API-command-line-and-claim-exits keeps each listed key, and the
  contract test counts the keys no run shows. Dropping one is a change of that clause.
- **What must stay:**
  - every `nuc.toml` that reads today, and every rule ID it may name;
  - every verdict on a tree of v0.16.0 or later that no ADR of this plan changes;
  - the line `claim: … another session was first`, whose exit becomes 3 in 0.16.0.

A project on v0.16.0 or later moves by updating `nuc`. A project on v0.15.x stays on `nuc` 0.15.0
until it has taken up v0.16.0. The release notes of 0.16.0 name the floor, the two refusals of
`nuc branch ready` with their keys, `nuc remap` with its one difference from the script, and each
changed check with its ADR, the new exit code of `nuc branch claim` among them.

## Goals served

- G-1, G-9, and Q-2, through
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies): each check of a
  release without bash changes only by an ADR of this repository. Q-2 no longer has a harness to
  measure it; see the ADR impact.
- G-6: `nuc explain` gives the reason of each sensor too, and each message cites what binds it.
- G-8: `nuc measure` prints the form the hand-off takes.
- G-10: `nuc branch` exits with a code that says why it stopped: `ready` with a key of the hand-off
  and a lost claim with 3.
- G-11: the gate runs the declared checks across the jobs a project chooses, and on every host.
- Q-1: a check never passes a declared check that no job runs, and `hooks/pin` fails a pin whose
  lines disagree.
- Q-6: a tree of v0.16.0 or later that is green today stays green, except where an ADR of this
  plan names the change.

## User stories

1. As the maintainer of a derived project on v0.15.0, I want `nuc` 0.16.0 to tell me to take up
   v0.16.0 with 0.15.0, so that I know the way rather than read a wrong verdict.
2. As the maintainer of nuc-tools, I want the parity harness, its job, and its corpus gone, so that
   no push waits for a comparison with bash that no release ships.
3. As the maintainer of nuc-tools, I want the code for
   NUC-checks-are-bash (now NUC-checks-run-by-nuc) in force gone, so that
   each text and rule asks for the ADR every supported release has.
4. As the maintainer of a project with product jobs, I want to run my declared checks in several
   gate jobs of `checks.yml`, so that I need no second workflow and no structural test. Until a
   template release lets `NUC-host-is-an-adapter §4` split the gate, such a project still narrows
   that clause in an ADR of its own.
5. As the maintainer of a project on another host, I want my gate green without `.github/`, so
   that I need no ADR of my own.
6. As the template's dispatcher, I want `nuc branch claim` to exit 3 only where another session
   was first, so that I can read the code alone.
7. As a session writing a hand-off, I want `nuc measure` to print the Measures line's form, so
   that I copy it as it stands.
8. As the maintainer, I want `nuc explain <sensor>` to say what the sensor reads and reports, so
   that I need not read the source.
9. As the maintainer, I want the gate's entries labelled by what they run, so that no label names a
   file I do not have.
10. As the maintainer, I want `shell/mode` to cite what binds my own scripts, so that no message
    names a clause that does not bind them.
11. As the maintainer, I want `hooks/pin` to fail a pin whose release, blobs, and rule lines
    disagree, so that a hand-edited pin cannot pass.
12. As the template's maintainer, I want `nuc branch ready` to hold the five sections and the lane,
    so that v0.18.0 can rely on it.
13. As the template's maintainer, I want the revision-due sensor to count to 150, so that the pace
    of v0.18.0 holds.
14. As the maintainer of nuc-tools, I want this repository on v0.16.0 or later before it pins
    0.16.0, so that the `nuc` it releases does not refuse its own tree.

## Implementation decisions

- **The order.** One ticket proposes the ADRs of the plan in one batch, and the maintainer reviews
  them in one batch. No ticket that implements an ADR starts before the human has accepted it. The
  floor comes next, as the tracer bullet. The parity harness goes with it, since the floor makes
  the harness's last tree one `nuc` refuses. Then the code of the old ADR, #227, point 8 of #229,
  the command line, and the small fixes. The tickets of the three template ADRs come after the
  floor, each blocked by the template's acceptance.
- **The release.** 0.16.0 goes out once tickets 02 to 10, 12, 14, and 15 are done, and the two
  changes without a ticket below; the maintainer decided on 2026-12-27 that it waits for the two
  ports and for tickets 09 and 10. The maintainer first moved tickets 06 to 08 to 0.17.0 that day,
  but for the gate labels of ticket 08, which ticket 04 renames, since a job of a split gate writes
  them. After #249 the maintainer held the release back and took tickets 06 to 08 and the two
  changes back into 0.16.0.
  The template accepted `NUC-handoff-has-five-sections` and `NUC-changes-take-three-lanes` at its
  main on 2026-12-27 (44fab3e1), so tickets 09 and 10 come into 0.16.0. Ticket 11 closed without a
  change of `nuc`:
  the revision-due sensor reads its count from the `Last design revision` line of
  `docs/ARCHITECTURE.md`, so the 150 of `NUC-template-work-is-paced` is the template's line alone.
- **The ports.** Tickets 14 and 15 port `remap.sh` and the merge driver of the ADR index, which
  the template asks for v0.18.0 (#240). Ticket 14 builds against `NUC-template-bash-moves-into-nuc`
  once the maintainer accepts it. Ticket 15 builds against the text of `NUC-hooks-and-index-run-nuc`
  at the template's main, which the maintainer confirmed on 2026-12-27; the template accepts that
  ADR only with v0.18.0. Each ticket's own ADR of this
  repository is accepted here as usual. 0.16.0 waits for both: the maintainer decided on 2026-12-27
  that they are no longer optional. The ports of `sensor-repo-settings.sh` and of the setup scripts
  go to the plan of 0.17.0, as the maintainer decided on 2026-12-27 too.
- **The ADRs of the second batch.** API-command-line-and-claim-exits and
  API-hooks-pin-matches-its-release, now API-hooks-pin-matches-sha1-blobs, decide the work of
  tickets 06 to 08.
  API-ready-judges-at-the-base, now API-ready-judges-base-and-main, and
  API-rule-comments-width-leaves-vendored decide the two changes without a ticket. The human
  accepts the four before that work starts on feat/nuc-0-16-0, and each flips with the first test
  that cites it.
- **Three changes without a ticket.** Each fits one session, so it needs no ticket file:
  - the record and the lane read at the merge base, and an empty string in `[lanes]` refused,
    after ticket 08. It implements API-ready-judges-at-the-base, now API-ready-judges-base-and-main,
    and clause 12 of API-command-line-and-claim-exits. Done, with the reading at `origin/main` too;
  - `comments/width` leaves out a file marked `linguist-vendored` (#250). It implements
    API-rule-comments-width-leaves-vendored. Done.
  - `nuc upgrade` keeps a file an own script sources (#254), last. It implements
    API-upgrade-keeps-sourced-libraries. Done.
- **The contract of the command line in 0.16.0.**
  API-command-line-remap-and-lanes, now API-command-line-and-claim-exits, superseded the ADR of
  the command line in the first batch. It carried every clause word for word, and added
  `nuc remap` among the exceptions of clause 7, the table `[lanes]`, and the refusals of the
  hand-off in clause 8.
  API-branch-commands-check-the-handoff, now API-command-line-and-claim-exits, superseded the ADR
  of the branch commands too. It carried every clause word for word but the release item, and
  made the two refusals of the hand-off the exception where `ready` leaves the bash.
  API-command-line-and-claim-exits then superseded both successors in 0.16.0. The maintainer
  decided so on 2026-12-27.
- **Branches.** One branch, feat/nuc-0-16-0, gathers the tickets in order, this repository's
  take-up of a template release with `nuc` 0.15.0 among them, in one pull request; the maintainer
  decided so on 2026-12-27. Only the pin of 0.16.0 after the release runs on a branch of its own.
- **The order.** Tickets 02 and 03 come first. Then this repository's take-up of v0.16.0 (ticket
  12) and the acceptance of the ADRs of ticket 01 land in one step, with the map. Tickets 04 and 05
  follow, and may run side by side in worktrees of their own. The branch is pushed after 03 and 12,
  and after 04 and 05, and each ticket's review runs beside the next ticket. The maintainer decided
  so on 2026-12-27. Of the eleven ADRs the maintainer accepts in that step, nine flip with ticket
  12; SEC-gate-jobs-split-declared-checks flips with the first test of ticket 04, and
  API-tree-without-adapter-reports-nothing with the first test of ticket 05.
- **The take-up.** Ticket 12 takes up template v0.16.0, not v0.17.0. v0.16.0 keeps the file of
  NUC-checks-are-bash (now NUC-checks-run-by-nuc),
  superseded, so a citation of it in a pinned copy reads `inactive`, which a
  `linguist-generated` mark exempts. v0.17.0 deletes the file, and `nuc` 0.15.0 fails each such
  citation as `unmatched`. `nuc` 0.16.0's `docs/adr-refs` reports nothing on a file
  `.githooks/nuc.blobs` pins or `.gitattributes` marks `linguist-generated`, for every reason, and
  this repository takes up v0.17.0 after the pin of 0.16.0, in a take-up of its own. The maintainer
  decided so on 2026-12-27.
- **The floor.** The decisions of the maintainer of 2026-12-26:
  - `nuc` 0.16.0 decides template releases from v0.16.0 on.
  - A tree of v0.15.x is refused by each command that decides a tree, the hooks included, with
    exit 2 and the same keys as the floor of 0.15.0. The refusal names `nuc` 0.15.0 as the release
    that takes it up to v0.16.0.
  - `nuc upgrade` takes a tree from v0.16.0 on to a later release only.
  - The code for
    NUC-checks-are-bash (now NUC-checks-run-by-nuc)
    in force goes: its texts, the shims' fallback, the old branch
    of `traceability/sensor-tests`, and its clauses in `traceability/coverage`. So do the paths
    only v0.15.0 needs, and the keys no run can reach.
  - No derived project is stranded: each is on v0.15.0 or later.
- **The parity harness** goes, with its script, its self-test and libraries, its CI job, its
  declared checks, and its corpus. The copied fixture tables stay as the record of the bash. The
  required checks of `CONTRIBUTING.md` and the ruleset on `main` drop `parity`; the ruleset is the
  human's.
- **The split of the declared checks (#227).** `nuc gate --ci` takes a subset by label.
  `checks/declared` counts a declared check as run where some job of the checks workflow runs it,
  under the conditions of today. `github/check-lists` accepts such jobs. The ADR weighs the
  alternatives of #227.
- **Another host (#229, point 8).** A project without `.github/` gets a green gate and needs no ADR
  of its own. The ADR chooses between the forms point 8 asks: the rules report nothing on such a
  tree, or they read a CI file the project names.
- **`nuc branch claim`** exits 3 where another session was first, and its refusals keep exit 2.
  The line of the lost claim stays as it reads. The maintainer decided so on 2026-12-26. It comes
  in ticket 06.
- **`nuc branch`** decides the tree's release before it reads `nuc.toml`, in ticket 06.
- **`nuc measure`** prints `tokens <n> + <n> cached` by default, or says which form the hand-off
  takes. The ADR chooses. It comes in ticket 07.
- **`nuc explain`** covers each sensor `nuc sense` ports: what it reads and what it reports, in
  ticket 07. It takes `branch/ready` too, whose text names the two reasons of the hand-off.
- **The gate entries** `github: check-github.sh` and `github: sensor-action-refs.sh` take labels
  that name no script.
- **`shell/mode`** cites, for a project's own scripts, a clause that binds them, in ticket 03.
- **`hooks/pin`** fails a pin whose `release` line does not match its blobs, and one whose rule
  lines do not match that release, in ticket 08.
- **The review nits of 0.15.0** land as tests:
  - the contract test of the hooks' pin judgment asserts the whole output;
  - a case pins that a `linguist-generated` file is still read for citations;
  - a case pins the filter of the pin list to regular files.
- **The three template ADRs** are built against their accepted text, not the proposal. Where that
  text changes a check, the ticket proposes its ADR here first, under
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies).
- **The gate of the new refusals.** `nuc` 0.16.0 knows template releases up to v0.17.0, so no
  release can open the checks of the sections and the lane. Each runs where the record holds the
  template's ADR and its `Status:` line names it accepted (🟢). A proposed status leaves it off.
  Both read the template's ADR, and the lane its table, at the merge base and at `origin/main`, as
  API-ready-judges-base-and-main decides.
- **The keys of the hand-off.** Each refusal exits 2 and ends in `[branch/ready:sections]` or
  `[branch/ready:lane]`, as clause 8 of API-command-line-and-claim-exits decides. They are the
  first keys of `nuc branch` in `tests/contract.rule-keys`. The maintainer decided so on
  2026-12-27.

## Testing decisions

- **The floor:** a contract test that each command refuses a tree of v0.15.0 and names 0.15.0; the
  copied tables keep every verdict of v0.16.0 and later. The tests that read only v0.15.0 go with
  their code, each named in the hand-off with the reason.
- **The parity harness:** its removal is proven by the gate and CI green without it, and by
  `github/check-lists` matching the required checks to the jobs.
- **The rules** that change are tested at their rule seam, with a case in the copied tables under
  the status "decided by <ADR>" for each case that moves.
- **The split and another host** are tested at the seam of `nuc gate` and the two rules, with
  workflows of two gate jobs, and with a tree without `.github/`.
- **The command line** is tested in the contract tests. In 0.16.0 they cover the two refusals of
  `nuc branch ready`, each with exit 2 and its key, the two keys in the list, `nuc explain
  branch/ready`, and `nuc remap` against the cases of the script's self-test. They also cover
  each exit code of `nuc branch claim` with its key, the default output of `nuc measure`, and
  `nuc explain` of each sensor name.
- **The template ADRs** are tested at the branch command's seam on fixture hand-offs, and at the
  sensor's seam for the count.
- **The release** is proven by `nuc gate` on this tree, and by the template's run with a branch of
  0.16.0.

## Out of scope

- The upgrade gaps:
  - `nuc upgrade` writing the hooks' pin with the hooks it writes;
  - dropping a declared check whose files a release deletes;
  - the backlog's upgrade items: the merge of the `rules` list, host scripts and `not_gates`, and
    the setup parts; libraries an own script sources came back with #254.
- A port of the shell lint beyond ShellCheck (#218).
- Points 1 to 4 of #236: the bookkeeping of `budget/size`, what `traceability/coverage` counts, rule
  IDs in ADR prose, and dropping `docs/check-lists` from a later list.
- The check of whether `nuc measure --branch` counts messages from before the branch (#236).
- The checks under the C locale, an item of the backlog.
- Any work in the template repository, and in derived projects.

## ADR impact

Ticket 01 proposes these through `propose-adr`, and the human accepts each:

- **The floor:** a successor of API-releases-from-v0-15-0 (now API-releases-from-v0-16-0), at
  v0.16.0, which refuses a tree of
  v0.15.x naming 0.15.0. With it, the supersession of each accepted ADR that
  decides only v0.15.x or
  NUC-checks-are-bash (now NUC-checks-run-by-nuc) in force. Candidates:
  the ADRs of the upgrade from v0.15.0 and from v0.16.0, then
  API-upgrade-reads-no-pinned-hook, now API-upgrade-keeps-sourced-libraries,
  API-sensor-tests-cite-successor (now API-sensor-tests-cite-one-adr) (clause 2),
  API-shims-cite-adr-in-force (now API-shims-cite-one-adr) (its fallback), and
  TEST-tables-copied-from-last-runner (now TEST-copied-tables-record-the-bash) where it reads the
  harness. The ticket names the final set and the clause table.
- **The keys:** none. The keys no run can reach stay listed, as clause 6 of
  API-command-line-and-claim-exits keeps them; the maintainer decided so on 2026-12-26.
- **The parity harness:**
  - a successor of TEST-parity-runs-as-declared-check, TEST-copied-tables-record-the-bash, that
    retires the harness;
  - a successor of OPS-toolchain-checks-held-for-gate, OPS-toolchain-checks-held-without-parity,
    whose clauses 6, 8, 10, and 11 name the parity job, check, required check, and stamp;
  - the void of each other clause that only names the harness, and a successor of each ADR whose
    duty changes with it. Such are clause 8 of the floor's ADR and clause 11 of
    API-gate-runs-runner-lists (now API-gate-runs-the-carried-list, which voids it). Clauses 1 and
    2 of DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies) name the
    harness and its rows. SEC-gates-run-a-released-nuc names the second workflow in its
    *Applies to*. The ticket names the final set.
- **The split (#227):** a successor of clause 8 of the ADR of declared checks
  (SEC-gate-runs-checks-on-files, now SEC-gate-jobs-split-declared-checks), with the
  alternatives of #227.
- **Another host (#229, point 8):** an ADR under
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies) for
  `checks/declared` and `github/check-lists`, and a successor of
  API-gate-runs-runner-lists (now API-gate-runs-the-carried-list), whose clause 13 has such a
  project turn the rules off.
- **The command line:** API-command-line-and-claim-exits, a successor of clauses 4, 7, and 8 of
  the ADR of the command line before it. It
  decides the exit code of a lost claim of `nuc branch claim`, the default form of `nuc measure`,
  and the release decided before `nuc.toml`.
- **The labels:** a successor of API-gate-runs-runner-lists (now API-gate-runs-the-carried-list),
  whose clause 13 keeps the label of the host loop.
- **Supersession, not narrowing:** the maintainer decided on 2026-12-27 that each change of a clause
  of an accepted ADR of this repository is a supersession. Ticket 01 lists the successors.
- **`hooks/pin`:** an ADR under
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies), with its rule ID
  and first release.
- **`shell/mode`** and **`nuc explain`:** the ticket reads API-shell-mode-holds-adapter-scripts and
  the clauses on `nuc explain`, and says whether either needs an ADR or is a text alone.

The tickets of the template's requests for v0.18.0 propose these in one batch, after the
template's acceptance of its ADRs and the maintainer's confirmation of
`NUC-hooks-and-index-run-nuc`:

- ticket 14: API-remap-keeps-the-script-contract, which API-remap-names-its-differences supersedes;
- tickets 09, 10, and 14: API-command-line-remap-and-lanes, now API-command-line-and-claim-exits,
  a successor of the ADR of the command line;
- tickets 09 and 10: API-branch-commands-check-the-handoff, now API-command-line-and-claim-exits,
  a successor of the ADR of the branch commands, with the two refusals of the hand-off as its
  exception;
- ticket 09: the sections' ADR, API-ready-judges-at-the-base, now API-ready-judges-base-and-main;
- ticket 10: the ADR of the lane, API-ready-judges-at-the-base, now API-ready-judges-base-and-main.
  API-toml-rules-and-hooks names what `nuc.toml` holds and refuses no table, so it stays;
- ticket 15: API-index-driver-is-nuc, and a successor of the ADR that refuses a driver naming
  `nuc`: SEC-branch-merges-through-either-driver supersedes SEC-branch-merges-through-own-driver;
- ticket 11: none, since `nuc` changes in nothing.

The human accepts this batch together.

After #249 a second batch decides tickets 06 to 08 and the two changes without a ticket:

- API-command-line-and-claim-exits, which supersedes the two ADRs of the first batch:
  - API-command-line-remap-and-lanes, now API-command-line-and-claim-exits;
  - API-branch-commands-check-the-handoff, now API-command-line-and-claim-exits.

  It cites API-remap-names-its-differences and, in their place,
  API-ready-judges-at-the-base, now API-ready-judges-base-and-main. Its clause 12 refuses an empty
  pathspec;
- API-hooks-pin-matches-its-release, now API-hooks-pin-matches-sha1-blobs, for ticket 08;
- API-ready-judges-at-the-base, now API-ready-judges-base-and-main, as one ADR in place of the
  ADRs of the sections and of the lane;
- API-rule-comments-width-leaves-vendored, which supersedes API-rule-comments-width (#250).

The reviews of ticket 08 and of the lane at the merge base led to three more:

- API-hooks-pin-matches-sha1-blobs, which supersedes API-hooks-pin-matches-its-release: a hook
  pinned by a SHA-256 name is not held to the table;
- API-upgrade-reads-no-pinned-hook (now API-upgrade-keeps-sourced-libraries), which superseded
  the ADR of the upgrade from v0.16.0: `upgrade/citation` reads no hook a pin list names;
- API-ready-judges-base-and-main, which supersedes API-ready-judges-at-the-base: each check of
  `ready` reads the record and the table at `origin/main` too, before the rebase.

Two more, accepted on 2026-12-28 after the hand-off of tickets 06 to 08, land with their first
tests:

- API-upgrade-keeps-sourced-libraries, which supersedes API-upgrade-reads-no-pinned-hook:
  `nuc upgrade` keeps a file an own script sources and lists each line that sources it (#254);
- OPS-nuc-minor-names-its-floor, which supersedes OPS-nuc-version-by-change: the minor of a release
  of `nuc` is the minor of its floor, and a release that keeps the floor is a patch.

API-remap-keeps-the-script-contract, now API-remap-names-its-differences, the two ADRs of
`nuc branch ready`, and API-branch-commands-check-the-handoff, now API-command-line-and-claim-exits,
cited clauses of API-command-line-remap-and-lanes, now API-command-line-and-claim-exits, as
deciding, and none of them held without it.

The specification names the parity corpus in G-1, G-9, Q-1, Q-2, and Q-6. The ticket of the floor
drafts their restatement as a commit of its own, which the human lands or drops.

The binding ADRs also include API-sensors-ported-to-the-list,
API-rules-read-list-without-scripts (now API-rules-read-the-carried-list),
API-toml-names-no-gate-workflows, NUC-hooks-run-nuc, NUC-releases-are-semver-tags,
OPS-nuc-version-by-change (now OPS-nuc-minor-names-its-floor), SEC-gates-run-a-released-nuc, and
TEST-copies-keep-foreign-identifiers.
