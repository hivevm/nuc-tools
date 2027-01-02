# Spec: A leaner process for nuc-tools and the projects it serves

## Problem

An analysis of the derived projects of `hivevm` and `mbrigl` on 2027-01-02 showed the process
costing more than the product. About one in three merged pull requests was product work. One in
seven was a pin, a dependency bump, or a release chore, each reviewed like code. Three projects
carry the same bash script to hold the review binding of a pull request, since a declared check
knows no range. The ADRs a session reads held a median of 2018 words in this repository.

## Solution

The maintainer sees pins that cost a run of the checks and no session, a review binding that
`nuc gate --ci` holds without a script, and new ADRs kept short by a rule.

## Existing behaviour

- The lanes of the project's configuration name no routine path.
  DEV-fresh-review-but-routine replaces DEV-one-agent-one-ticket, under which a fresh session
  reviewed every change. `nuc branch ready` already refuses a `Lane:` below the paths' lane, and
  its tests pin that.
- `nuc gate --ci <target> <base> <head>` runs the list, the declared checks, and the fixups check,
  which judges the range in-process. The declared check of the review binding is a bash script of
  the GitHub adapter with its self-test, which reads the range and the author from the gate step's
  environment.
- `nuc sense review-binding --require` exits 1 on an unbound head; its tests pin the report.
- No rule bounds the length of an ADR. `docs/adr-applies-paths` shows how a rule off by default
  reads the proposed project ADRs.

What must stay: every check and hook that passes today passes after (Q-6). The length rule ships
off, and no template release names it. The review binding runs only where a call passes the
author, which no template release's workflow does.

## Goals served

- Q-14: review rounds and fresh tokens per hand-off do not rise; the routine lane and short ADRs
  lower them.
- Q-1: the review binding fails closed in the gate itself.
- G-14: a derived project drops a script it needs today by one update of `nuc`.

## User stories

1. As the maintainer, I want a bump of the Dev Container's lock or of the gate's pin to pass on its
   checks alone, so that it costs no session's review.
2. As the maintainer of a derived project, I want `nuc gate --ci` to fail a pull request into
   `main` whose head no hand-off binds, so that I can delete my own script and its self-test.
3. As the maintainer, I want a pull request of Dependabot to pass that check by its login, so that
   dependency bumps need no hand-off.
4. As a session, I want each ADR I propose held to a length, so that the sessions after me read
   less.
5. As the maintainer, I want this repository to turn both checks on and drop its own script, so
   that it shows the derived projects the way.

## Implementation decisions

- The template's pace stays suspended, as the maintainer decided on 2027-01-02: it resumes only
  once the project reaches a stable version 1.0. This plan does not touch it.
- The routine lane is opened by a successor ADR, DEV-fresh-review-but-routine. The routine paths
  are the Dev Container's lock and the gate's pin, as the maintainer chose on 2027-01-02. The lock
  of the Rust dependencies stays reviewed, as a protected part.
- The review binding moves into the gate as the check `history/review-binding`, beside the fixups
  check. A new option `--author` of `nuc gate --ci` turns it on and lets Dependabot pass by its
  login (API-gate-ci-holds-review-binding). The project's configuration does not change.
- The length bound is the rule `docs/adr-length`, at 1500 words per ADR and 600 per Decision, as
  the maintainer chose on 2027-01-02 (API-proposed-adrs-stay-short).
- Both are features, so they come in a patch of `nuc` 0.19, as OPS-nuc-minor-names-its-floor keeps
  the minor to the floor.
- This repository turns both on only once a released `nuc` carries them and the gate's pin names
  it, since its CI runs a released `nuc` (SEC-gates-never-run-their-build), which refuses a rule or
  an option it does not know. Its script of the review binding goes then too.

## Testing decisions

- The length rule is tested at the seam of `nuc check`, as the tests of `docs/adr-applies-paths`
  are, with its key in the contract lists beside them.
- The review binding is tested at the seam of `nuc gate --ci`, as the fixups check is.
- The routine paths are held by a test that reads the lanes of this repository's configuration and
  fails where a routine path names a protected part.

## Out of scope

- The template's pace, which stays suspended until version 1.0.
- The take-ups in the derived projects, and the deletion of their scripts. The analysis of
  2027-01-02 lists them for each project.
- The template's workflow, which passes `--author` only after a template release; a finding to the
  template proposes it once a `nuc` release carries the check.
- A mutants sensor in `nuc`, and a port of the rules `shell/bash-floor` and `shell/root`, which
  the maintainer left out on 2027-01-02.
- The release of `nuc` that carries both, which takes the release procedure of the contributing
  guide.
- Shortening the ADRs in force, which a normalization may take up.

## ADR impact

Three ADRs come with this plan, and bind the tickets that implement them:
DEV-fresh-review-but-routine, API-gate-ci-holds-review-binding, and API-proposed-adrs-stay-short.
DEV-fresh-review-but-routine replaces DEV-one-agent-one-ticket, and the maintainer accepted it on
2027-01-02. Each ticket starts only once the maintainer has accepted its ADR. The tickets are
bound as well by NUC-changes-take-three-lanes, NUC-main-only-via-pr,
API-review-binding-fails-unbound, API-gate-runs-lists-at-floor, API-command-line-explains-clauses,
API-applies-paths-stand-in-backticks, SEC-checks-and-gh-spawned-directly, and
SEC-gates-never-run-their-build.
