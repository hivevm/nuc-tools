# API-gate-ci-holds-review-binding: `nuc gate --ci` with `--author` fails a pull request into `main` whose head no hand-off binds, under `history/review-binding`

- **Status:** 🟡 proposed
- **Date:** 2027-01-02
- **Deciders:** Markus Brigl
- **Applies to:** the option `--author` of `nuc gate --ci` and the check `history/review-binding` in `src/shell/gate.rs` and `src/gate.rs`, the check's explain text, and its tests in `tests/`

## Context

NUC-main-only-via-pr §8 has the review bind a pull request into `main`. `nuc sense review-binding
--require` decides it (API-review-binding-fails-unbound), but only on the range it is given. A
declared check takes no range (SEC-checks-and-gh-spawned-directly §3). So this repository, scout,
and ocelli each carry a bash script with its self-test. Each reads the range and the author from
the gate step's environment, passes a pull request of Dependabot, and holds the workflow to the
variables it reads.

`nuc gate --ci <target> <base> <head>` already holds that range, with the pull request's own head.
API-gate-runs-lists-at-floor §6 runs one check on it in-process, `history/fixups`, which is no rule
of `nuc check`. The review binding takes the same form. Unlike the fixups check, it must start off:
a workflow that passes no author would fail each pull request of Dependabot (Q-6). The `rules`
array names only rules of `nuc check`, and API-command-line-explains-clauses §1 admits no other
table in `nuc.toml`. So the call turns it on: the check runs where the workflow passes the author.

Only the author is missing from the call. Dependabot's pull requests carry no hand-off, as the
maintainer decided on 2027-01-02. Anyone who pushes a commit can forge its author. So the pass
reads the login of the pull request, which GitHub reserves to the app.

## Decision

We will have `nuc gate --ci`, where the call names the author, fail a pull request into `main`
whose head no hand-off commit binds.

1. **The check.** The check's key is `history/review-binding`, with the one reason `unbound`.
   - `nuc gate --ci` runs it in-process beside the list of API-gate-runs-lists-at-floor, as it
     runs `history/fixups`. `nuc gate` without `--ci` and `nuc check` never run it.
   - It runs only where the call gives `--author`. No template release's workflow gives it, so
     it ships off (Q-6). `nuc.toml` does not change.
   - `nuc explain history/review-binding` gives its reason.
2. **The author.** `nuc gate --ci` takes an option `--author <login>`, the login of the pull
   request's author, which the workflow passes on every run. It adds to the options that
   API-gate-runs-lists-at-floor §2 lists. `--author` without `--ci` is an unknown argument, and
   stops the gate with exit 2, as API-gate-runs-lists-at-floor §4 says. `nuc` reads the login
   from its arguments alone. An empty login, as on a push, passes nobody: the check decides as for
   any author.
3. **The order.** The check decides in this order, and the first case that holds wins. Two cases
   depart from what API-gate-runs-lists-at-floor §6 gives the fixups check. An empty target with a
   base or head stops the gate, where that clause reads no pull request. A base or head git cannot
   resolve stops it too, where that clause fails the fixups check. Both stop, since the check
   cannot decide (Q-1).
   - An empty target with an empty base and head is no pull request, as on a push. It passes and
     says so.
   - An empty target with a base or a head stops the gate with exit 2 (Q-1). A workflow lost the
     target, and the check cannot tell a pull request into `main` from another.
   - A target other than `main` passes, and says so.
   - The login `dependabot[bot]` passes, and says so.
   - An empty base or head, or one git cannot resolve, stops the gate with exit 2 (Q-1).
   - Otherwise it decides as `nuc sense review-binding --require <base> <head>` decides. It fails
     with the reason `unbound` where the sensor exits 1, and prints the sensor's report.

**Out of scope:** the template's workflow, which passes `--author` only once a template release
takes it up. The sensor's own report and its reading of a hand-off stay with
API-review-binding-fails-unbound. So does the list `nuc gate` runs, which this check stands beside.

## Latitude

None.

## Alternatives considered

- **Keep a script per project.** Three projects would keep three copies of the same range logic
  and of its test.
- **A rule of `nuc check`, named in the `rules` array.** A rule takes no range
  (API-gate-runs-lists-at-floor §6), and `nuc check` would skip it.
- **A table of `nuc.toml` that turns it on.** It needs a successor of
  API-command-line-explains-clauses, and a `minimum` for the file that holds it.
- **On by default, like `history/fixups`.** Each project whose workflow passes no author would see
  every pull request of Dependabot fail.
- **Read the author from a variable of the environment.** The call would not show it, and a local
  run could set it by accident.
- **Pass Dependabot by the author of its commits.** Anyone can forge a commit's author.
- **Hold the workflow to the names of its variables, as the scripts do.** It parses the workflow
  for one check. The second case of clause 3 catches a lost target instead.

## Sources / Prior art

- `.github/scripts/check-review-binding.sh` of this repository, `check-review-binding.sh` of
  hivevm/scout, and `check-hand-off.sh` of hivevm/ocelli, as the GitHub API lists them on
  2027-01-02.
- The fixups check in `src/gate.rs`.
- The maintainer's answers of 2027-01-02.

## Consequences

- Positive: a project drops its script and its self-test, and passes one option instead.
- Positive: the gate holds the binding with the range it already reads.
- Negative / trade-offs: a workflow that drops `--author` turns the check off without a finding,
  as a deleted declared check would.
- Negative / trade-offs: the scripts' check of the workflow's variable names goes. A workflow that
  renames all three variables at once makes every run look like a push, and the check passes it.
  A workflow that loses only the target stops the gate.
- Follow-ups: a finding to the template that its workflow passes `--author`, once a release of
  `nuc` carries the check.

## Enforcement

Tests in `tests/` cite this ADR with a `Verifies:` marker. They cover each case of clause 3, a
bound head, a run without `--ci`, a run with `--ci` but without `--author`, and `--author`
without `--ci`.
