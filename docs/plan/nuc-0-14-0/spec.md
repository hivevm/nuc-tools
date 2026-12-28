# Spec: nuc 0.14.0, three rules, three keys of a declared check, and two fixes of the upgrade

## Problem

Derived projects that took up template release v0.15.0 with nuc 0.13.0 keep checks of their own
for what `nuc` lets through. Those checks run to hundreds of lines with their self-tests, and the
gate has waits written by hand:

- a `Verifies:` marker may name one identifier twice, as a move of citations by a map leaves it
  (#224);
- nothing holds a comment line of code to the width that holds Markdown prose (#225);
- `nuc sense tests-kept` misses a skipped test with a reason, and one skipped inside `cfg_attr`
  (#219);
- a declared check cannot ask to run alone, so a timed test shares the cores with the builds
  (#221);
- a declared check takes no glob, so a lint over the project's scripts is a script of its own;
- the gate shows a declared sensor as a check that passed;
- nothing holds a script that a workflow under `not_gates` runs to what the gate runs, so such a
  script may run nowhere else (#220).

The take-up of v0.15.0 in this repository also showed two faults of `nuc upgrade`. It writes
comments past 100 columns into `nuc.toml`, and it leaves `minimum` below the `nuc` that reads what
it wrote.

## Solution

A project on v0.15.0 that moves to nuc 0.14.0 gets the following:

- `traceability/citations` fails a marker that names one identifier twice.
- A new rule, `comments/width`, holds the comment lines of code to the width of prose.
- `nuc sense tests-kept` reports every form of a Rust `ignore`.
- `github/check-lists` holds each script that a workflow under `not_gates` runs.
- A `[[check]]` table of `nuc.toml` may say:
  - `files`, a pathspec that `nuc gate` expands by git into arguments;
  - `sensor = true`, so the gate shows the check as a sensor;
  - `alone = true`, so the gate runs the check after every other check has ended and runs nothing
    beside it.
- `nuc upgrade` writes `nuc.toml` within 100 columns and raises its `minimum`.

The project then drops its own checks for the same things. This repository does so too, once
0.14.0 is released and pinned.

## Existing behaviour

- **The four checks that change:**
  - `traceability/citations` reads a marker as v0.14.4 does: the rest of the line after its last
    marker, and a list that goes on over the next lines of the same comment opener. It fails
    neither a repeated identifier nor two markers that name one identifier.
  - The `rs` marker of `tests-kept` matches the bare `#[ignore]` alone, as `sensor-tests-kept.sh`
    of v0.14.5 does.
  - `github/check-lists` holds no workflow under `not_gates` to any list. API-toml-names-no-gate-
    workflows leaves that out of scope.
  - These three decide each release up to v0.14.5 by its bash, and a tree held to the list
    (v0.15.0 on) as the last bash, v0.14.5, does. That must stay for every release with bash.
    The parity harness and the copied tables pin it.
- **A `[[check]]` table** holds exactly the two keys `label` and `run`, under the ADR of the
  command line that the successor ticket 01 proposed supersedes. The keys `files`, `sensor`, and
  `alone` stand in API-command-line-and-claim-exits (now API-command-line-explains-clauses). Any
  other key refuses `nuc.toml` as unreadable, and that refusal pins it. `nuc gate` starts the
  declared checks side by side and shows each as a check.
- **`nuc upgrade` across the cut** writes `# Moved by nuc upgrade` above each table it moves. It
  writes a comment naming the runner, longer than 100 columns, above the lines it did not move.
  It leaves `minimum` as the project's file has it. Its tests under the upgrade module and the
  replay of this repository's take-up pin what it writes.
- **What must stay:**
  - every verdict of the parity harness on a release with bash;
  - every `nuc.toml` that reads today, which reads the same;
  - every check a table of two keys declares, which runs as today.

Existing projects move by choice. A new key or a new rule takes effect only where the project's
`nuc.toml` writes it. The three changed checks decide otherwise only on a tree held to the list,
and the release notes of 0.14.0 name them with their ADRs
(DEV-checks-change-here-after-bash §4 (now DEV-checks-change-here-against-copies)).

## Goals served

- G-1, G-9, and Q-2, through
  DEV-checks-change-here-after-bash (now DEV-checks-change-here-against-copies): the checks of a
  release without
  bash change only by an ADR of this repository.
- G-4: `nuc upgrade` writes a `nuc.toml` that passes the project's checks and names the `nuc` it
  needs.
- G-11: `nuc gate` runs the declared checks as their tables ask.
- Q-1: a script that a workflow which is no gate runs is held, and a skipped test is shown.
- Q-6: a tree that is green today stays green when `nuc` updates, unless its `nuc.toml` opts in.
  The three changed checks are the exception, and their ADRs name it.
- Q-7: `files` expands by git, with no shell.

## User stories

1. As the maintainer of a derived project, I want `traceability/citations` to fail a marker that
   names one identifier twice, so that I can drop my own check of it.
2. As the maintainer, I want a comment line of code held to the width of prose, so that a diff
   shows the sentence that changed, and I can drop my own check of it.
3. As a reviewer, I want `nuc sense tests-kept` to list a test skipped with a reason or under
   `cfg_attr`, so that no skip escapes the review.
4. As the maintainer, I want a timed check to run alone, so that its bound in milliseconds holds
   without a wait of my own.
5. As the maintainer, I want to declare ShellCheck over every shell script by a pathspec, so that
   the list never falls behind a new script, and no script of mine lists them.
6. As a contributor, I want a declared sensor shown as a sensor, so that I do not read its report
   as a pass.
7. As the maintainer, I want each script that a workflow under `not_gates` runs held to a declared
   check or the carried list, so that a release does not fail on a script nobody checks.
8. As the maintainer taking up a release, I want `nuc upgrade` to write `nuc.toml` within the width
   and with a `minimum` that reads it, so that I fix nothing by hand afterwards.
9. As the maintainer of nuc-tools, I want this repository to use what 0.14.0 adds, so that the tool
   is proven on its own tree before another project relies on it.

## Implementation decisions

- **The order.** One ticket proposes every ADR first. No ticket that implements one starts before
  the human has accepted it.
- **The changed checks.** Each of the three decides as today up to v0.14.5. From v0.15.0 on, on a
  tree held to the list, it decides as its ADR says.
- **`comments/width`.** The new rule takes the scope #225 asks for:
  - the files: those git lists, `linguist-generated` files and the pinned files of `nuc.blobs`
    exempt;
  - the comments: those of the `//` family and of the `#` family;
  - the lines that pass: a line that cannot break, the `# Inputs:` line of a self-test, and a
    comment that follows code on its line;
  - the measure: columns are characters.
  - Its width is the width of `docs/prose-width`. It is off until a project names it in `rules`, and
    the list of v0.15.0 gains an entry of its own for it.
- **`tests-kept`.** It reports `#[ignore = "<reason>"]` and an `ignore` inside `cfg_attr`, beside
  the bare form.
- **The keys of a `[[check]]` table.** The three keys are optional, and each stands in
  API-command-line-and-claim-exits (now API-command-line-explains-clauses):
  - `files` is an array of strings, read as git pathspecs, magic such as `:!` included. `nuc gate`
    lists the files with git, tracked and untracked, ignored files left out. It appends them to
    `run` in git's order, with no shell. An empty expansion runs the check without them.
  - `sensor = true` shows the check as a sensor, as the runner showed one. Its exit still decides,
    as under the runner (Q-1).
  - `alone = true` starts the check only after every other check has ended, and starts nothing
    beside it. Two such checks run one after the other, in the order of the file.
- **`not_gates`.** On a tree held to the list, `github/check-lists` reads each script that a
  workflow under `not_gates` runs. It holds the script to a `run` value of a `[[check]]` table or to
  an entry of the carried list. It reports a script that neither names, with a reason key of its
  own, as the runner's check did.
- **`nuc upgrade`:**
  - It writes no comment above a table it moved.
  - It wraps the comment above the lines it left at 100 columns.
  - It raises `minimum` to the oldest `nuc` that reads what it wrote, and names the raise in its
    output. It never lowers `minimum`.
- **This repository.** After the release of 0.14.0 and its pin:
  - it lists `comments/width`, and drops its comment-width check and that check's self-test;
  - it declares its own ShellCheck by `files`, and drops its script and that script's self-test;
  - it declares the unrun-lines sensor with `sensor = true`;
  - it moves to the successor of its ADR,
    OPS-toolchain-checks-held-for-gate (now OPS-toolchain-checks-held-without-parity), the successor
    that takes the hold on the scripts of `not_gates` back into its enforcement.

## Testing decisions

- **The rules.** Each rule is tested at its rule seam. The fixtures copy those of
  `docs/prose-width` for `comments/width`, and those of the existing marker tests for
  `traceability/citations`.
- **The changed checks:**
  - Each gets a case in the copied tables, `tests/tables.cases`, with the status "decided by
    <ADR>" for the rows that move.
  - The parity rows the ADRs name stay as they are, since the harness compares releases with bash.
  - A case on a tree of v0.14.5 pins that the bash still decides there.
- **The keys of a declared check** are tested at the seam of `nuc gate`, through `tests/check.rs`
  and the gate module's tests:
  - for `files`, a fixture tree with git and a stand-in program that prints its arguments;
  - for `alone`, a stand-in check that records which checks ran beside it;
  - a refusal of each key's malformed form, at the contract seam.
- **`nuc upgrade`** is tested at the upgrade module's seam. Every comment it writes is at most 100
  columns, and `minimum` is raised.
- **The take-up in this repository.** It is proven by `nuc gate` on the tree, with the
  own scripts gone.

## Out of scope

- The other four entries of the `nuc upgrade` backlog: the setup parts, the libraries, the `rules`
  list, and the host scripts with `not_gates`.
- A port of the shell lint beyond ShellCheck (#218).
- A decision on the locale of the ported checks.
- Raising the support floor of template releases.
- Any work in the template repository.
- A glob of `nuc`'s own. `files` is git's pathspec, nothing else.

## ADR impact

Ticket 01 proposed these, and the human accepted them on 2026-12-26:

- the successor of the ADR of the gate in CI, which lets `nuc gate` expand `files` by git and holds
  a check with `files` to the step `nuc gate --ci`
  (SEC-gate-runs-checks-on-files, now SEC-gate-jobs-split-declared-checks);
- the successor of the ADR of the command line before it, which adds `files`, `sensor`, and
  `alone` to the `[[check]]` table and carries every other clause word for word. In 0.16.0
  API-command-line-and-claim-exits (now API-command-line-explains-clauses), superseded it;
- the first ADR of `comments/width`
  (now API-comment-width-rules-per-kind), for
  `comments/width`;
- under DEV-checks-change-here-after-bash §2 (now DEV-checks-change-here-against-copies),
  API-citations-refuse-a-repeated-identifier,
  API-tests-kept-reads-every-ignore, and API-not-gates-scripts-held, for `traceability/citations`,
  `tests-kept`, and `github/check-lists`. Each names the first release, v0.15.0, and the parity
  rows it moves.

The successor of the ADR of the toolchain checks,
OPS-toolchain-checks-held-for-gate (now OPS-toolchain-checks-held-without-parity), follows in the
last ticket, once `nuc` holds the scripts. The two fixes of `nuc upgrade` stay within the ADR of
the upgrade across the cut, which names the raise of `minimum` as a follow-up. Its successors are
the ADRs of the upgrade from v0.15.0 and from v0.16.0, then
the ADR that read no pinned hook
(now API-upgrade-writes-pin-drops-checks (now API-upgrade-merges-rules-and-setup)). Ticket 01
confirmed
that they need no ADR.

The binding ADRs also include
API-gate-runs-the-carried-list (now API-gate-runs-lists-per-release),
API-rules-read-list-without-scripts (now API-rules-read-the-carried-list),
API-toml-names-no-gate-workflows,
the ADR of the upgrade across the cut
(then the ADRs of the upgrade from v0.15.0 and from v0.16.0, then
the ADR that read no pinned hook
(now API-upgrade-writes-pin-drops-checks (now API-upgrade-merges-rules-and-setup))), the ADR of the
toolchain checks
(now OPS-toolchain-checks-held-without-parity), the ADR of declared checks
(now SEC-gate-runs-checks-on-files, then SEC-gate-jobs-split-declared-checks), and
TEST-tables-copied-from-last-runner (now TEST-copied-tables-record-the-bash).
