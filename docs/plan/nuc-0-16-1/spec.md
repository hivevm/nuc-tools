# Spec: nuc 0.16.1 and 0.16.2, what derived projects asked of nuc 0.16.0

## Problem

`nuc` 0.16.0 decides template release v0.16.0 and later, and every derived project runs it. They
meet these gaps:

- A project that pins every action by commit SHA under Dependabot cannot use the Action of `nuc`.
  The tag `vX.Y.Z` names the source commit, which carries no checksums, so a pin that Dependabot
  moves installs nothing. Two projects keep an installer of their own for it (#252).
- The pre-push hook judges the working tree, not the tree it pushes. An uncommitted change outside
  the push makes a green push red, and an uncommitted fix can let a red one through (#255).
- `docs/adr/NUC.blobs` is written by hand in the template, and the fix `docs/base-blobs` prints
  names a script no release ships (#256).
- `nuc upgrade` writes the hooks but not their pin, so `hooks/pin` fails until the list is written
  by hand. It keeps a declared check whose files the release deletes, so the gate runs a check on
  files that are gone (#236). It reads a sourced library only where `source` is the first word of
  a line, so a library sourced after `&&` or behind a line continuation is deleted.
- `comments/width` does not read Python, proto, or the lines of a workflow. A project keeps a
  script of its own, 380 lines, for them (#251).
- The shell lint of template v0.14.5 beyond ShellCheck is gone: `sed -i`, which BSD sed reads
  otherwise, and a pipe into `grep -q` under `pipefail` pass every gate (#218). The record still
  says the template keeps such rules in bash, which no release from the floor on ships.

Inside `nuc-tools`, the design revision of 2026-12-28 found three readers of the gate steps of the
checks workflow, one of them dead, and an own check that prevented nothing since it was written.

The template asks more of `nuc` for the cost of its rules (#236):

- every cut of the rule text needs its budget line lowered by hand;
- a reviewer cannot see which decision rests on a single test;
- each port or rename of a rule rewrites the accepted ADRs that name it;
- `docs/check-lists` cannot fire on a tree without the runner, yet every `nuc.toml` must list it.

Three items of the backlog stand beside them: `nuc upgrade` leaves the `rules` list to a merge by
hand, it writes the setup parts into a project that has no setup guide, and `boundary/core` takes
a Unicode space between `gh` and its subcommand for no call. Whether `nuc measure --branch`
counts messages from before the branch is an open question of #236.

## Solution

The floor stays at template v0.16.0. Both releases are patches (OPS-nuc-minor-names-its-floor).

With `nuc` 0.16.1, a project:

- pins the Action by commit SHA under Dependabot, and each update still installs `nuc`, from
  release 0.16.1 on;
- pushes with an uncommitted change in its tree, and the hook judges exactly the tree it pushes;
  a clean tree runs as today;
- in the template, writes `docs/adr/NUC.blobs` with one command, which the fix of
  `docs/base-blobs` names;
- takes up a release with `nuc upgrade`, which writes the hooks' pin with the hooks, drops a
  declared check whose files the release deletes, and keeps a library its scripts source after a
  command separator or across a continuation;
- turns on rules that hold its Python, proto, and workflow lines to the width, without a script of
  its own;
- turns on two shell rules, `shell/sed-in-place` and `shell/grep-q-pipefail`, over every tracked
  shell script. The record says that `shell/root` and `shell/bash-floor` are not ported, and why.

Each new rule of 0.16.1 runs as `comments/width` does: from an entry of the list `nuc` carries,
and does not run while `nuc.toml` leaves it off, so a patch turns no green project red. The ADRs
decide which entry each joins. This repository turns them on once it runs 0.16.1, since the
released 0.16.0 that gates it refuses a rule it does not know.

With `nuc` 0.16.2, a project:

- lowers its budget lines after a cut with one command, which never raises one;
- reads, for each accepted ADR, the files that cite it;
- asks `nuc explain` for an ADR or a clause and reads the rules, keys, and sensors that decide it;
- on template v0.17.0 or later, no longer lists `docs/check-lists`, and `nuc upgrade` writes the
  release's `rules` list into `nuc.toml`, keeping the rules the project added;
- without a setup guide, gets no setup parts written by `nuc upgrade`;
- gets a verdict of `boundary/core` that a Unicode space cannot pass. On the floor and later the
  budget check counts as the template does already.

## Existing behaviour

- The release workflow tags `pinned/vX.Y.Z` on the pin commit and moves the major tag there; the
  human's tag `vX.Y.Z` stays on the source commit. The release test and the tests of the release
  tooling pin the rest.
- `nuc hook pre-push` answers the shim, and the shim runs `nuc gate --changed` on the working tree
  unless the clean tree it pushes passed before. The hook tests and the shims' blobs in the pin
  table hold the contract; a change of a shim is a new row of the release being built.
- `docs/base-blobs` compares the list with the base; its tests and the copied cases pin it.
- `nuc upgrade` writes, deletes, and lists by its keys; the contract tests and the upgrade tests pin
  each key. A key that goes or changes its meaning is named in the release notes.
- `comments/width` reads the kinds of file it names and leaves out generated and vendored files;
  its rule tests pin each kind.
- `shell/mode` already holds the adapter's own scripts (API-shell-mode-holds-adapter-scripts).
- The budget rules, `traceability/coverage`, `nuc explain`, and the carried lists are pinned by
  their rule tests, the copied cases, and the tests of the releases `nuc` knows. The list of
  v0.17.0 is the list of v0.16.0 today.

A project moves from 0.16.0 to 0.16.1 by the pin of its Dev Container, its CI, and its hooks, as
for every release.

## Goals served

- G-1, G-2, G-4, G-6, G-8, G-9, G-11
- Q-1: the hook judges the tree it pushes; a declared check of a deleted file no longer fails a
  gate for nothing.
- Q-3: a SHA pin of the Action installs the attested binary.
- Q-6: no green project turns red; the new shell and width rules run only where `nuc.toml` turns
  them on, and a tree on v0.17.0 that still names `docs/check-lists` stays green.
- Q-7: the pre-push hook reads the uncommitted paths without a command of the repository.

## User stories

1. As a maintainer of a project that pins actions by SHA, I want Dependabot's update of the
   Action's pin to keep installing `nuc`, so that I can drop my own installer.
2. As a contributor, I want the pre-push hook to say when a local edit I do not push would decide
   my push, so that I neither read a refusal wrongly nor pass a red push by an uncommitted fix.
3. As the template's maintainer, I want one command that writes `docs/adr/NUC.blobs`, so that a
   correction of a `NUC-` ADR costs no hashing by hand.
4. As a maintainer taking up a release, I want `nuc upgrade` to write the hooks' pin and drop the
   declared checks of deleted files, so that the gate is green without a hand merge.
5. As a maintainer, I want `nuc upgrade` to keep a library my scripts source after `&&`, so that a
   take-up does not delete what a script still needs.
6. As a maintainer of a project with Python and proto, I want their comments held to the width,
   so that I can drop my own script and its self-test.
7. As a maintainer of shell scripts, I want `sed -i` and a pipe into `grep -q` under `pipefail`
   refused, so that a macOS-only failure shows up in the gate.
8. As a session that cuts rule text, I want the budget lines lowered by a command, so that no
   commit is red for a line written by hand.
9. As a reviewer, I want to see which files cite an accepted ADR, so that a decision resting on
   one self-test is visible.
10. As the template's maintainer, I want `nuc explain` to list the rules of a clause, so that the
    clauses can drop rule names and a port rewrites no accepted ADR.
11. As a maintainer on v0.17.0, I want `docs/check-lists` gone from the list, and `nuc upgrade` to
    write the `rules` list, so that `nuc.toml` lists no rule that cannot fire.

## Implementation decisions

- One plan, two milestones. The tickets of 0.16.1 come first, on one `feat/` branch with one pull
  request; then those of 0.16.2, on another. The tickets run one at a time.
- Each milestone opens with a ticket that proposes all its ADRs, each after a round of questions
  with the human. One fresh review reads the batch, and the maintainer accepts it at one stop. The
  code tickets of the milestone follow without a further stop.
- An issue gets a status comment when its work is in a pull request, and closes with the link of
  the release. The release chain stops before the tag, which the maintainer approves.
- From 0.16.1 on, the release tag `vX.Y.Z` names the commit that carries the pinned checksums;
  the tags of earlier releases stay, and the README says from which release a SHA pin works. How
  the release workflow gets there from the human's tag is the ADR's.
- The pre-push hook refuses a push from a dirty working tree where its checks would run, names the
  uncommitted paths, and says to commit, stash, or push from a clean worktree (#255, option 2,
  chosen on 2026-12-28 after a review of the temporary worktree). A clean tree runs as today. The
  shims change in their header comment alone, and the row of 0.16.1 of the pin table takes them.
- One writer of blob lists serves both the blob list of the base and the hooks' pin.
- The new rules of 0.16.1 run from an entry of the carried list, and none runs while `nuc.toml`
  leaves it off, as `comments/width` does. This repository turns them on in its take-up of 0.16.1,
  after the pin, because the gate runs the released `nuc`.
- The take-up of each release by this repository runs on a branch of its own after the release,
  not on the branch of the milestone.
- The clause-to-rule lookup lives with each rule's metadata; `nuc explain` reads it.
- The list of v0.17.0 differs from the list of v0.16.0 by `docs/check-lists` alone. Its change
  and the merge of the `rules` list by `nuc upgrade` are two tickets.
- Whether `nuc measure --branch` counts messages from before the branch is found out while the
  ADRs of 0.16.2 are drafted; a change of what it prints waits for an ADR of that batch.
- The moved revision tickets keep their evidence; their originals under the revision's directory
  go in the commit that writes this plan.

## Testing decisions

- The contract tests and the rule tests of the touched rules, as for each rule today; the copied
  cases move only where an ADR says so, listed in the cases file.
- The hook tests drive the pre-push hook on a fixture with a dirty working tree, and on one whose
  record holds the tree of `HEAD`.
- The release change is tested by the release tooling's self-test and by the release test on a
  dispatch before a tag.
- The tests of the releases `nuc` knows hold the list of v0.17.0 and the floor.
- The isolation tests cover the pre-push hook's reading of the uncommitted paths.

## Out of scope

- A clause in a `Verifies:` marker, such as `Verifies: NUC-large-work-is-planned §4`. No recorded
  case has a missing citation leading to a new test, and every normalization and supersession
  would then move clause lines as well (#236, point 2). The citations sensor is the part taken.
- The sensor line that sums the rises of the budget against the base, and whether `budget/size`
  then fails only on a rise: the template's ADR (#236, point 1).
- A sensor for ADR identifiers in code spans, the drafted change of the specification, and the
  next normalization: tickets 03, 06, and 07 of the revision of 2026-12-28, with the human.
- Raising the floor to template v0.17.0.
- Any work in the template repository, and in derived projects.
- The specs of nuc-0-14-0, nuc-0-15-0, and take-up-v0-15-0, which no revision closed.

## ADR impact

Bound by, among others: OPS-feature-in-hivevm-features (now OPS-release-tag-on-pinned-commit),
API-shims-cite-checks-adr (now API-pre-push-names-uncommitted-paths), NUC-hooks-run-nuc,
NUC-base-is-fixed,
API-upgrade-writes-pin-drops-checks (now API-upgrade-merges-rules-and-setup),
API-rule-comments-width-leaves-vendored (now API-comment-width-rules-per-kind),
ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared),
API-command-line-and-claim-exits (now API-command-line-explains-clauses),
API-budget-counts-adrs-in-force, API-rules-read-the-carried-list,
API-gate-runs-the-carried-list (now API-gate-runs-lists-per-release),
API-sensors-ported-to-the-list (now API-sensors-ported-or-own), API-floor-at-v0-16-0,
API-reads-outside-measure-alone, and OPS-nuc-minor-names-its-floor.

Proposed before the code, in ticket 01 for 0.16.1:

- a successor of OPS-feature-in-hivevm-features (now OPS-release-tag-on-pinned-commit), on the
  commit the tag names (#252);
- a successor of API-shims-cite-checks-adr (now API-pre-push-names-uncommitted-paths), on the
  refusal of a dirty tree in the pre-push hook (#255);
- the command that writes a blob list, and the fix of `docs/base-blobs` (#256);
- a successor of
  API-upgrade-writes-pin-drops-checks (now API-upgrade-merges-rules-and-setup): the
  hooks' pin, the declared checks of deleted files, and the forms of `source` it reads;
- a successor of API-rule-comments-width-leaves-vendored (now API-comment-width-rules-per-kind), on
  Python, proto, and workflows (#251);
- a successor of ARCH-rules-git-gate-runs-bash (now ARCH-rules-ported-or-declared), on the rules
  left to a bash no release ships, the runner lines its clause 6 lets the gate start bash for, and
  the two shell rules ported (#218).

The ADRs of the new rules name the entry of the carried list each runs from.

Proposed in ticket 12 for 0.16.2:

- a new ADR of the command `nuc budget --lower`, under the command-line contract of
  API-command-line-and-claim-exits (now API-command-line-explains-clauses);
- a successor of API-sensors-ported-to-the-list (now API-sensors-ported-or-own), whose set of
  sensors is closed to those ported
  from the template, for the citations sensor; its report keeps
  API-command-line-and-claim-exits §5 (now API-command-line-explains-clauses);
- a successor of API-command-line-and-claim-exits (now API-command-line-explains-clauses), whose
  clause 10 takes one name, for
  `nuc explain <ADR> [§n]` and the clauses in each rule's metadata;
- a successor of API-gate-runs-the-carried-list (now API-gate-runs-lists-per-release), which owns
  the list for each template release,
  for the list of v0.17.0 without `docs/check-lists`;
- a successor of the ADR on `nuc upgrade` accepted in ticket 01, for the `rules` list and the
  setup parts;
- an ADR on the locale `boundary/core` decides in;
- where `nuc measure --branch` counts messages from before the branch, an ADR on what it counts.
