# API-gate-runs-lists-per-release: `nuc gate` runs the list `nuc` carries for the tree's template release, in-process and without bash, with the checks `nuc.toml` declares, takes a pull request's range as `--ci`, takes `--only` more than once beside `--ci`, labels the two entries of the GitHub adapter by what they run, and carries for v0.17.0 the list of v0.16.0 without `docs/check-lists`

- **Status:** 🟢 accepted
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** the `nuc gate` command and its source in the shell and in the core, the list of checks it carries for each template release it knows, in `src/gate/lists.rs`, the labels of its entries and those of the GitHub adapter among them, what `nuc gate` shows for them, its options, `--only` and the range of a pull request among them, its lock, its job control, its output and exit codes, the release notes that name a changed label, the list of v0.17.0 and the rule `docs/check-lists` it leaves out, and the test that reads each list
- **Supersedes:** [API-gate-runs-the-carried-list](API-gate-runs-the-carried-list.md)

## Context

This ADR carries the decision of API-gate-runs-the-carried-list over, with one change. `nuc` carries
a list for template release v0.17.0, and that list leaves out the rule `docs/check-lists`.

From template release v0.15.0 on, no release ships the runner. On such a tree `docs/check-lists`
reports nothing (API-rules-read-the-carried-list §2). Yet the list of v0.16.0 holds it in the
entry `Documentation consistency`. So the template's `nuc.toml` must list it, or that entry's line
names it as left off. Issue #236, point 4, asks to drop the rule from the list of the first
release after the floor, where no tree has a runner. The template's `nuc.toml` of v0.17.0 still
names it; a later template release may drop it.

The maintainer decided on 2026-12-28 how. The list of v0.17.0 is the list of v0.16.0 without
`docs/check-lists`. A tree on v0.17.0 whose `nuc.toml` still names the rule stays green (Q-6). A
tree on v0.16.0 sees no change. Clause 8 is added, and clause 1 names it. The other clauses keep
their numbers and their words. Three citations in them name an ADR that is superseded since, and
now name its successor: API-floor-at-v0-16-0 in place of API-releases-from-v0-16-0,
API-pre-push-names-uncommitted-paths in place of API-shims-cite-one-adr, and
API-command-line-explains-clauses in place of API-command-line-and-check-keys.

The rest of this section is the context of API-gate-runs-the-carried-list, as it stood.

This ADR carries the decision of API-gate-runs-runner-lists for the trees `nuc` still decides, with
three changes. API-gate-runs-runner-lists had `nuc gate` run the list of `scripts/check-all.sh` on a
tree with a runner, and a list of its own on a release without one. From `nuc` 0.16.0, `nuc` decides
the template releases from v0.16.0 on and refuses a tree with a runner
(API-releases-from-v0-16-0 §1). So its clauses 1 to 6, 11, and 12 decide only trees with a runner.
API-releases-from-v0-16-0 §10 voids such clauses, and this ADR carries none of them. Its clauses 7
to 10, 13, and 14 stand here as clauses 2 to 6 and 1, each without the sentences on the runner.

The three changes:

- **`--only` per job.** Issue #227 asks to split the declared checks between several gate jobs of
  CI. API-gate-runs-runner-lists §7 and §9 refuse `--only` beside `--ci`, and `--only` given twice.
  The maintainer decided on 2026-12-26 that a gate job runs `nuc gate --ci … --only <label>`, with
  `--only` once or more. SEC-gate-jobs-split-declared-checks decides the split. Clauses 2 and 4
  change.
- **The labels of the adapter.** API-gate-runs-runner-lists §13 has each entry keep the label the
  last runner gave its check. A host's check kept the label of the host loop,
  `<host>: <name>.sh`. So the two entries of the GitHub adapter are labelled
  `github: check-github.sh` and `github: sensor-action-refs.sh`. From v0.16.0 the template ships
  neither file. A label is what a project names in `nuc gate --only` and in a job of `checks.yml`.
  The plan of `nuc` 0.15.0 left the labels for 0.16.0. Clause 7 is added, and clause 1 names it.
- **Another host.** API-gate-runs-runner-lists §13 has a project on another host leave the rules of
  the adapter off in `nuc.toml`. API-tree-without-adapter-reports-nothing has those rules report
  nothing on a tree without `.github/`. Clause 1 changes.

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6). So
this ADR supersedes API-gate-runs-runner-lists, which four ADRs of the plan nuc-0-16-0 change.

## Decision

We will have `nuc gate` run the list `nuc` carries for the tree's template release, in-process,
with the checks `nuc.toml` declares.

1. **The list.** `nuc` must carry a list of checks for each template release it knows. No release
   from v0.16.0 on ships `scripts/check-all.sh`.
   - The list's release is the latest release `nuc` knows at or before the release the tree
     carries. `nuc` knows each release it carries a list for. For a release newer than any `nuc`
     knows, it is the newest one `nuc` knows.
   - A tree whose line says `unreleased` is run by the newest list.
   - A tree with a runner is refused, as API-floor-at-v0-16-0 §1 decides.
   - A tree without a README, with one that cannot be read, or without a release line has no list's
     release. Nor has a tree whose line names no release, or a tag `nuc` cannot place. Such a tree
     is not decided, but as API-floor-at-v0-16-0 §5 says.
   - Each entry of the list is a label and one of three ports: rules of `nuc check`, a sensor of
     `nuc sense` with its arguments, or the fixups check.
   - An entry must keep the label the last runner gave the check, but the two entries of the GitHub
     adapter, which clause 7 labels.
   - `nuc gate` must run every entry in-process. It reads no script and no blob for it, and starts
     no bash.
   - Every rule `nuc check` runs at that release must stand in exactly one entry, but these:
     - `checks/declared`, which `nuc gate` runs with the declared checks;
     - the `hook/` rules, which `nuc hook` runs;
     - a rule that reports nothing at that release, such as `docs/adr-numbering`, and
       `docs/check-lists` in the list of v0.17.0, as clause 8 decides.
   - The rule `shell/mode` stood in the shell lint of the last runner. It gets an entry of its own,
     with a label of its own.
   - An entry of rules runs the rules `nuc.toml` turns on. Its line must name each rule of the
     entry that `nuc.toml` leaves off. An entry without any rule on is shown as skipped, with that
     reason.
   - `nuc check` refuses a `nuc.toml` that is missing, cannot be read, names a minimum above the
     running `nuc`, or lists an unknown rule. Each entry of rules is then a check that cannot run,
     and it fails (clause 4). No entry is skipped for it.
   - The entries of the GitHub adapter stand in every such list. On a tree without `.github/`,
     their rules report nothing, as API-tree-without-adapter-reports-nothing decides.
   - The list carries no self-test and no shell lint. A project declares each check of its own in
     `nuc.toml`, a script among them as an argument to `bash`.
   - Besides the list, `nuc gate` runs the checks `nuc.toml` declares, as
     SEC-gate-jobs-split-declared-checks decides.
2. **Options.** `nuc gate` takes `--changed` and `--verbose`, each as `scripts/check-all.sh` read
   it.
   - `--only <label>` runs one check by its label, as API-pre-push-names-uncommitted-paths
     decides. A label of the list counts as any other. Beside `--ci`, the run adds what
     SEC-gate-jobs-split-declared-checks §10 adds.
   - Beside `--ci`, `--only` may be given once or more, as SEC-gate-jobs-split-declared-checks §10
     decides. Each option names one check.
   - `--ci <target> <base> <head>` hands it the range of a pull request, as clause 6 decides.
3. **Job control and lock.** `nuc gate` runs as many checks at once as `NUC_GATE_JOBS` names, by
   default as many as the machine has processors. It holds a lock while it runs, and a second run
   waits for it.
   - The lock lies in the git directory by default.
   - `NUC_GATE_LOCK` may name another place. That place is the user's own choice.
   - A run started beneath the holder inherits `NUC_GATE_LOCK_HOLDER` and takes no lock.
   - `nuc gate` reads none of the variables `CHECK_ALL_` of the runner.
   - The lock is released when its run ends. `nuc gate` must not delete the file it locks.
     Deleting it lets a second run lock a new file while the first holds the old one. Windows
     refuses the delete.
   - `nuc gate` must install no signal handler. Ctrl-C in a terminal reaches it and its checks at
     once, as one foreground process group.
   - The operating system releases the lock when `nuc gate` ends, however it ends.
   - The next run takes over the `pid` file a run left behind, and says so.
   - A TERM sent to `nuc gate` alone, such as by `kill <pid>` or `timeout --foreground`, ends it
     alone. A forced end on Windows does the same.
   - On Unix, a check left running dies of SIGPIPE at its next write. A silent check runs on.
4. **Output and exit codes.** Each finding of a check `nuc gate` runs in-process stands on the
   standard output, in the line form of
   [API-command-line-explains-clauses](API-command-line-explains-clauses.md).
   - Everything else stands on the standard error: each check's line in the order of the list, the
     slowest check, and the summary. With `--verbose`, the whole output of each check stands there
     as well.
   - The runner printed these lines on the standard output. `nuc gate` moves them on purpose, since
     its standard output carries findings alone.
   - `nuc gate` exits 0 when every check passes, 1 when one of them fails, and 2 when it cannot
     decide.
   - A check that cannot run is a check that fails.
   - It cannot decide in these cases:
     - an unknown argument;
     - an option without its value, or one given twice, such as `--only` without `--ci`;
     - `--ci` without its three values, or beside `--changed`;
     - a job count that is no number from 1 up;
     - a `scripts/check-all.sh` in the tree;
     - an `--only` label that no check or two checks carry, or one given twice;
     - an `--only` label while `nuc.toml` cannot be read;
     - a declared label equal to the label of a check of the list.
   - A `nuc.toml` that cannot be read fails a full run with exit 1. One check fails there in place
     of the checks it declares. Under `--only` the same file is exit 2, since it hides the labels
     it declares.
5. **The callers.** What the shims run, `nuc gate` among it, is decided by
   API-pre-push-names-uncommitted-paths. Whether a CI job may run `nuc gate --ci` as a gate, and
   how gate jobs split the checks, is decided by SEC-gate-jobs-split-declared-checks. This ADR
   gives the options their meaning and turns no job over.
6. **The range of a pull request.** `nuc gate --ci <target> <base> <head>` runs the list for a pull
   request into the branch `<target>`, as the runner did with that option.
   - With an empty `<target>`, as on a push, there is no pull request. Each check runs without a
     range.
   - Else an entry of a sensor takes `<base>` and `<head>`, and the fixups check takes all three, as
     the runner's range arrays handed them. An entry of rules takes none.
   - The fixups check judges the commits of `<base>..<head>` where `<target>` is `main`. It fails
     on each whose subject starts with `fixup! `, `squash! `, or `amend! `, under the key
     `[history/fixups:fixup]`. A `<base>` or `<head>` that names no commit fails the check.
   - The location of such a finding is the commit. `nuc explain history/fixups` gives its reason.
     It is no rule of `nuc check`, so `nuc.toml` cannot list it.
7. **The labels of the GitHub adapter.** From template release v0.16.0 on, on every tree `nuc`
   decides, the two entries of the adapter are labelled by what they run, not by a script.
   - The entry of the rules `github/check-lists`, `github/opens-no-issue`, and
     `github/template-identity` is labelled `github: adapter check`. It was
     `github: check-github.sh`.
   - The entry of the sensor `nuc sense action-refs` is labelled `github: action refs sensor`. It
     was `github: sensor-action-refs.sh`.
   - Each keeps the prefix `github: ` of the host loop, so that a reader tells the adapter's entries
     from the core's. Each ends as the other entries of the list end, in `check` or `sensor`.
   - The rules, the sensor, their order in the list, and their verdicts stay. The old labels select
     nothing: `nuc gate --only "github: check-github.sh"` exits 2 as for any label no check carries.
   - A `nuc.toml` that declares a check with a new label refuses as clause 4 says.
   - A project replaces each old label it names, such as in a script or a job that runs
     `nuc gate --only`, by the new one. The release notes of 0.16.0 name both labels with this ADR.
   - No case of the copied tables names a label of the list, so none moves.
8. **The list of v0.17.0.** `nuc` must carry a list for template release v0.17.0. A tree on
   v0.17.0 or a later release is run by it, as clause 1 decides.
   - The list equals the list of v0.16.0, but for the rule `docs/check-lists`. That rule stands in
     no entry of it. It cannot fire on a tree without the runner, as
     API-rules-read-the-carried-list §2 decides.
   - The entry `Documentation consistency` keeps its label, its place in the list, and its other
     rules. Every other entry stays as in the list of v0.16.0.
   - `docs/check-lists` stays a known rule ID. A `nuc.toml` that names it still reads, and the rule
     reports nothing. So a tree on v0.17.0 whose `nuc.toml` still names it stays green (Q-6).
   - On such a tree, `nuc gate` runs the rule in no entry. No line names it as left off, whether
     `nuc.toml` names it or not.
   - A tree on v0.16.0 sees no change. Its list keeps the rule in the entry
     `Documentation consistency`.
   - `nuc` carries the list of v0.17.0 from release 0.16.2 on. A tree on v0.17.0 needs no
     `minimum` above the one its release names. An older `nuc` runs it by the list of v0.16.0.
     That list stays green whether `nuc.toml` names the rule or not.
   - The change decides from template release v0.17.0 on. It changes an entry of a list, as
     DEV-checks-change-here-against-copies §2 asks to name. No case of the copied tables moves:
     the rule reports nothing on either release, and no label changes.
   - The release notes of the `nuc` that carries the list name this ADR and `docs/check-lists`
     (DEV-checks-change-here-against-copies §4).

**Out of scope:**

- what `nuc gate` may execute, whether it may gate a change in CI, and how gate jobs split the
  declared checks ([SEC-gate-jobs-split-declared-checks](SEC-gate-jobs-split-declared-checks.md));
- the shim contract, what `nuc hook` answers, and the keys of `nuc.toml`;
- which jobs CI runs, and which `nuc` they install;
- what the rules that read the list report, such as `github/check-lists`, which
  API-rules-read-the-carried-list decides;
- the release before which `nuc` refuses a tree, which API-floor-at-v0-16-0 decides;
- the labels of a project's declared checks;
- the gates of derived projects, which their own ADRs and the template decide;
- the part of `docs/adr-refs` that reads the header of `scripts/check-docs.sh` on a tree without
  that script (#236, point 4), which a comment on #236 notes for later.

## Latitude

None.

## Alternatives considered

- **Keep `docs/check-lists` in every list** — nothing moves. But every `nuc.toml` must keep naming
  a rule that cannot fire, or read a line that names it as left off.
- **Drop the rule ID itself from v0.17.0 on** — the rule would be gone. But a `nuc.toml` that still
  names it would refuse as an unknown rule, and a green tree would turn red (Q-6).
- **Drop it from the list of v0.16.0 as well** — one list for both. But a tree on v0.16.0 whose
  `nuc.toml` leaves the rule off would see its line change, and the maintainer chose no change on
  v0.16.0.
- **Narrow API-gate-runs-runner-lists in each ADR that changes it** — four ADRs of the plan would
  each name the sentence they change, and no clause would be restated. But
  NUC-decisions-are-proposed-then-accepted §6 has a project change an ADR in force only by
  superseding it. The maintainer chose on 2026-12-27 to supersede.
- **Carry the clauses on the runner word for word** — no clause leaves the text. But
  API-releases-from-v0-16-0 §10 voids them, and a reader would weigh some three hundred lines that
  decide no tree.
- **Keep the labels of the adapter** — nothing moves. But each names a file no release ships, and a
  reader who looks for it finds nothing.
- **`GitHub adapter` and `Action refs sensor`, without the prefix** — closer to the core's labels.
  But the prefix is what tells the adapter's entries apart, and a project on another host reads it
  as the part it deleted.
- **One word each, such as `github-adapter`** — a label a step names without quotes. But no other
  entry is one word, and SEC-gate-jobs-split-declared-checks §8 reads a label in quotes.
- **The old labels kept as aliases of `--only` for one release** — a project's scripts would not
  break at once. But `--only` would then select by two names, and the old ones still name files no
  release ships. No job of `checks.yml` names them yet, since `--only` beside `--ci` is new in
  0.16.0.
- **A failure for each rule `nuc.toml` leaves off** — no rule goes missing. But a project could no
  longer turn a rule off for a reason of its own, and an update could turn it red (Q-6).
- **The fixups check as a rule `history/fixups` of `nuc check`** — one more rule ID, but
  `nuc check` takes no pull request, so the rule could never fire there.
- **The whole list in `nuc.toml`** — every project would carry the template's list as a copy, and a
  check the template adds would reach it only by an edit of that copy.
- **Catch TERM, INT, and HUP through FFI (`signal` and `kill`)** — it closes the gap of a TERM to
  `nuc gate` alone. But it puts `unsafe` and a foreign block into `src/`. A crate such as `libc` or
  `signal-hook` reaches a process, which
  [OPS-crates-pass-deny-and-audit §1](OPS-crates-pass-deny-and-audit.md) refuses.

## Sources / Prior art

- API-gate-runs-the-carried-list, as it stands on 2026-12-28.
- hivevm/nuc-tools#236, point 4, and the maintainer's answers of 2026-12-28 on the ADRs of 0.16.2.
- `src/gate/lists.rs`, `src/rules/docs_check_lists.rs`, and `src/gate/lists/tests.rs` as they stand
  on 2026-12-28.
- API-gate-runs-runner-lists, as it stands on 2026-12-27, and the record it holds of the runner.
- Issue #227 and the maintainer's answers of 2026-12-26 and 2026-12-27 on the plan nuc-0-16-0.
- The list of template release v0.15.0 in `src/gate/lists.rs`, as it stands on 2026-12-26.
- The tree of template release v0.16.0, read at its tag: no file names either label of clause 7.
- `scripts/check-all.sh` of template release v0.12.3: its options, its lock, its job control, and
  its summary lines, which `nuc gate` follows.

## Consequences

- Positive: on every tree `nuc` decides, the gate starts bash only where a project declares it, on
  Linux, macOS, and Windows alike (Q-4).
- Positive: CI can run the same program as the hooks, with the range of the pull request, and split
  its checks between jobs.
- Positive: no label of the gate names a file the project does not have.
- Negative: a check the template adds needs a release of `nuc`.
- Negative: without the shell lint, a project's shell scripts go unchecked until it declares one.
- Negative: a script or a habit that runs `nuc gate --only "github: check-github.sh"` exits 2 under
  0.16.0 until it names the new label. The release notes name it.
- Negative: the hooks hand `nuc gate` no range. A fixup a pull request into `main` carries shows
  only in CI.
- Negative: the lock is per repository. Two clones, or two repositories, run their gates at once and
  may overload the machine.
- Negative: `nuc gate` installs no signal handler. A TERM sent to it alone ends it alone. A check it
  left running dies at its next write, of SIGPIPE, and a silent one runs on.
- Negative: `nuc gate` prints its check lines and its summary on the standard error, where the
  runner printed them on the standard output.
- Positive: a tree on v0.17.0 lists no rule in `nuc.toml` that cannot fire, and one that still
  lists it stays green.
- Negative: `nuc` carries two lists that differ by one rule, and the test of the lists reads both.
- Follow-ups: the next normalization of the record restates the gate's clauses with this ADR.

## Enforcement

- Tests of the core hold the list of clause 1. Contract tests repeat them on the binary, with no
  bash on the `PATH`. They cite this ADR with `Verifies: API-gate-runs-lists-per-release`. They
  hold:
  - every entry run in-process, and a declared check run after them;
  - a rule left off named on its line, and an entry without a rule on shown as skipped;
  - every entry of rules failed where `nuc.toml` is missing, unreadable, too new, or names an
    unknown rule;
  - `unreleased` run by the newest list;
  - a release newer than any `nuc` knows run by the newest list.
- A test of each list holds every rule of that release but the exceptions of clause 1 to exactly
  one entry. `src/gate/lists/tests.rs` reads each list `nuc` carries:
  - the list of v0.16.0 against the last runner, as before. The test holds each label to the last
    runner's, but that of `shell/mode` and those of clause 7. It names each check of that runner
    the list leaves out, with its reason;
  - the list of v0.17.0 against the list of v0.16.0, which it equals but for exactly
    `docs/check-lists` (clause 8).
- The tests of the lists hold clause 7. The list of every release `nuc` knows labels the two
  entries `github: adapter check` and `github: action refs sensor`. No label of the list names a
  file ending in `.sh`.
- Contract tests hold the options, the output streams, and the exit codes (clauses 2 and 4),
  `--only` given twice beside `--ci` and without it among them. They cite this ADR.
- Contract tests hold `--ci` (clause 6). They cite this ADR. They hold:
  - the words a sensor and the fixups check take;
  - an empty target read as no pull request;
  - a fixup in a pull request into `main` failed, and one into another branch passed;
  - a base that names no commit failed by the fixups check;
  - exit 2 on fewer than three values, and beside `--changed`.
- Contract tests hold clause 8 on a tree on v0.17.0. `nuc check` and `nuc gate` pass where
  `nuc.toml` names `docs/check-lists`, and where it does not. They cite this ADR.
