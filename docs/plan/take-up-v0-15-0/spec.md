# Spec: nuc-tools takes up template release v0.15.0

## Problem

nuc-tools is a derived project of the template and still stands on template release v0.14.5. Its
checks run through the template's bash runner and the template's bash scripts, which v0.15.0 no
longer ships. The tool it builds has carried the list of v0.15.0 since 0.12.0, and 0.13.0 carries
the declaration of workflows that are no gate. nuc-tools itself does not use either yet. So the
project that ships the cut has not taken the cut itself, and other projects take it up with steps
nobody here has walked.

## Solution

A contributor to nuc-tools runs `nuc gate` locally and in CI, as every project on v0.15.0 does.
The template's scripts are gone from the tree. The project's own checks, sensors, and self-tests
are declared in the project's configuration. The four workflows that are no gate are declared
there too. The guides and the project's own ADRs name the commands in place of the runner. What
`nuc upgrade` did wrong or left undone on this tree is written down as findings for the next
release of nuc.

## Existing behaviour

- The checks workflow runs the bash runner with `--ci`. Locally the pre-push hook hands its work
  to the released nuc, which runs the same runner on a tree of v0.14.5.
- The runner runs the template's checks, then about forty lines of the project's own: the build,
  the dependency audit, the parity harness and its self-test, the comment-width, wait-on-
  substitution, accepted-ADR-text, dashboard, and compose checks, the unrun-lines sensor, the
  install self-tests, and the self-tests of the release tooling and the hook-latency benchmark.
  It also runs each script of the GitHub adapter by its name, the project's four host checks
  among them.
- Four lines of the runner declare a workflow that is no gate: parity-and-platforms, benchmark,
  release, and release-test. Two declare a sensor that runs on instruction, red commits and
  surviving mutants.
- The project changed four of the template's scripts: the Dev Container check holds the four git
  settings to one entry of the start command, ShellCheck covers the reference shims, the git hooks
  self-test strips the declared checks, and the runner self-test knows two own scripts that read
  the base. These changes leave with the scripts.
- Own scripts source the template's libraries, the check, git, host, and helpers libraries among
  them, which v0.15.0 no longer ships.
- The parity harness runs the bash checks of the trees in its corpus, never the copies in this
  tree, so the take-up does not move a verdict. What must stay: every verdict of the parity
  harness, every self-test of the project's own scripts, and the gate on each pull request.

How the project gets there: one branch takes up the release, as `nuc upgrade v0.15.0` writes it,
and moves the rest by hand.

## Goals served

- G-4: `nuc upgrade` meets a real derived project across the cut, and its gaps become findings.
- G-11: the project's gate is `nuc gate`, locally and in CI.
- Q-1: no check of the runner is lost on the way; each runs as a declared check or by nuc.
- Q-6: the corpus verdicts do not move.

## User stories

1. As a contributor, I want `nuc gate` to run the same checks the runner ran, so that a green
   gate means what it meant before.
2. As a contributor, I want the project's own checks declared in one place, so that a new check
   is one table and one script.
3. As the maintainer, I want CI to run `nuc gate --ci`, so that CI and the hooks judge with one
   tool.
4. As the maintainer, I want the four workflows that are no gate declared, so that the gate
   check of the workflows stays on.
5. As the maintainer, I want the project's own rule on the Dev Container's git settings kept, so
   that the take-up drops no rule nobody decided to drop.
6. As the maintainer, I want each own ADR that names the runner or a moved path superseded, so
   that the record says what the tree does.
7. As the maintainer of a derived project, I want what `nuc upgrade` got wrong here filed, so
   that the next release of nuc does it right.
8. As a contributor, I want the guides to name the commands, so that nobody looks for a script
   that is gone.

## Implementation decisions

- The mechanical steps run through `nuc upgrade v0.15.0` of the pinned nuc, from the two template
  tags fetched into their own namespace. What it lists, gets wrong, or leaves out is a finding
  for nuc 0.14.0, and the step is then done by hand.
- The project's own scripts stay where they are, under the scripts directory. The host checks of
  the GitHub adapter move beside the template's host scripts, with their self-tests and fixtures.
- An own script that sources a library v0.15.0 drops keeps a copy of that library at v0.14.5. The
  five libraries the release keeps are sourced from the release's place.
- The minimum version of nuc stays at 0.13.0, which the declaration of the workflows that are no
  gate needs.
- The Dev Container rule on the git settings becomes a check of the project's own, with a
  self-test. ShellCheck on the project's own scripts covers the reference shims.
- A `Verifies:` citation of an own ADR that leaves with a template self-test moves to a test of
  the project's own.
- The two sensors on instruction: surviving mutants stays a step of the review skill; red commits
  has no successor in v0.15.0, as the release notes say.
- The list of template blobs, which two own checks read to leave the template's files out, is
  written anew at v0.15.0.

## Testing decisions

- The seam is the gate itself: `nuc gate` locally and `nuc gate --ci` in CI pass, with the same
  labels the runner printed for the project's own checks.
- Each moved script keeps its self-test, run as a declared check.
- The new Dev Container check copies the shape of the project's other small checks: a script, its
  fixture table, and its self-test.
- The workflow tests of the project that read the checks workflow follow its new step.

## Out of scope

- nuc 0.14.0 and template release v0.15.1, and the successor of the template's ADR that says the
  checks are bash.
- A port of the red commits sensor.
- The revision tickets of 2026-12-24 and the drafts of the template findings.
- Moving the project's own scripts out of the scripts directory.
- Any change in the template's repository.

## ADR impact

- Binding: NUC-releases-are-semver-tags §6, NUC-base-is-fixed, NUC-host-is-an-adapter,
  NUC-checks-are-bash (now NUC-checks-run-by-nuc),
  API-toml-names-no-gate-workflows, SEC-bash-defaults-keep-the-step,
  SEC-gate-runs-checks-on-files (now SEC-gate-jobs-split-declared-checks).
- Before the implementation, a successor replaces each own ADR whose decision names the runner, a
  template script, or a path that moves. The first ticket found nine, and the maintainer accepted
  them on 2026-12-25; the commit that accepts them carries their map. OPS-crates-pass-deny-and-audit
  needs none, since the script it names is the project's own and stays.
- The ADRs that decide what nuc does in a derived project, such as
  API-gate-runs-runner-lists (now API-gate-runs-the-carried-list),
  name the runner of such a project and stay.
