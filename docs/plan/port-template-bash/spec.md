# Spec: Port the template's remaining bash into nuc

## Problem

Template release v0.18.0 still ships three bash scripts that no command of `nuc` replaces, with
their self-tests and the library they source (nuc-tools#288):

- the sensor of the repository settings, which every project on `nuc.toml` carries, in eleven
  repositories byte for byte;
- the core's setup script of the `setup-project` skill, with `--open` and `--close`;
- the GitHub adapter's setup script, with the same two options, run after the core's.

The template's NUC-template-bash-moves-into-nuc asks that each become a command of `nuc`, decided by
an ADR of this repository, so that a template release can delete them. Until then a project keeps
bash, the library, and their self-tests, and the template may add no new script.

## Solution

A maintainer runs `nuc sense repo-settings` on instruction and reads the same report as the
script's, with the same exit codes. A session that sets a new project up runs `nuc setup --open` to
list what the setup still leaves open, and `nuc setup --close` to close it. Each runs the core's
part and then the GitHub adapter's part in one call. The template release whose `minimum` names the
`nuc` that carries a command deletes the script, its self-test, their `[[check]]` tables, and each
library file nothing else sources.

## Existing behaviour

- `nuc sense repo-settings` exits 2 today with the key `[sense/unknown:name]`, by a clause that
  API-sensors-ported-settings-read-inside replaced with the port. A contract test pins it in a loop
  beside `red-commits` and an unknown name; the port takes `repo-settings` alone out of that loop.
- `nuc` starts no process but git, and in `nuc gate` the program of a declared check
  (ARCH-rules-ported-or-declared, now ARCH-rules-ported-gh-for-settings, and
  SEC-gate-jobs-split-declared-checks, now SEC-checks-and-gh-spawned-directly). A functional test
  holds the places in the source that start a process to those two. The sensor is the first command
  that starts `gh`.
- `nuc` has no `setup` command; the name is free.
- This repository carries the template's copy of the sensor with its self-test, which its `nuc.toml`
  runs. It stays until this repository takes up the template release that deletes it.
- The cases of the three self-tests, 29 of the sensor, 89 of the core's setup, and 47 of the
  adapter's, decide what each script prints and writes. They are the record the ports are held to.
  The sensor's self-test answers with the lines `gh`'s `--jq` prints, not with GitHub's JSON, and
  leaves what the expressions make of that JSON to review.
- `nuc upgrade` keeps a library file that a project's own script sources and lists each `source`
  line (API-upgrade-merges-rules-and-setup, #254). Two contract tests decide it already, as point 4
  of #288 asks; no ticket of this plan changes it.

## Goals served

- G-12: `nuc sense repo-settings` reports as the template's script did (maintainer, 2026-12-30).
- G-13: `nuc setup --open|--close` lists or closes the setup as the two setup scripts did
  together, and refuses a tree that still ships either (maintainer, 2026-12-30).
- Q-1: each command stops with exit 2 where it cannot decide, as the scripts do.
- Q-8 and Q-12: the close writes and removes inside the repository alone.
- Q-10: `nuc` holds no token; what `gh` prints reaches no output beyond the report the script
  printed.
- Q-11: neither command is a check, a hook, or a take-up; the network belongs to `gh`, which the
  sensor starts only on instruction.

## User stories

1. As a maintainer, I want `nuc sense repo-settings` to report each repository setting that differs
   from *Repository settings* of the contributing guide, so that I need no bash for it.
2. As a maintainer of a project with one maintainer, I want the report to name the Code Owners
   review all the same, so that a reviewer reads it against the maintainers the harness names.
3. As a maintainer whose token cannot read secret scanning, I want the report to say it could not
   read it, not that it is off.
4. As a project on another host, I want the sensor to report nothing on a tree without the GitHub
   adapter and to say so, as the `github/` rules do.
5. As a template maintainer, I want each command to keep the script's interface, so that the take-up
   only moves the mentions of the script to the command.
6. As a session that resumes a project's setup, I want `nuc setup --open` to list what the setup
   still leaves open, the GitHub adapter's step 6 included, and to list nothing once the setup file
   is gone.
7. As a session that closes a setup, I want `nuc setup --close` to remove the setup file and what
   exists only for it, the adapter's issue template included, and to refuse on the template's own
   tree.
8. As a project with its own files in its plan or backlog, I want the close to keep them and remove
   only the template's, so that none of my work goes.
9. As a project whose tree still ships the core's setup script, I want `nuc setup` to name that
   script, so that no project runs two implementations of one step.

## Implementation decisions

- The commands are `nuc sense repo-settings` and `nuc setup --open|--close`, as the template
  proposed on #288; this repository's ADRs decide them.
- `nuc sense repo-settings` starts `gh`, the second program `nuc` starts beside git, for this sensor
  alone and only on instruction; no gate, hook, or CI job runs it. As the template proposed, it
  hands `gh` the script's `--jq` expressions and reads only what `gh` prints, so the 29 cases carry
  over and `nuc` needs no HTTP client and holds no token. The tests put a stand-in of `gh` first on
  the `PATH`, so `nuc` honours no variable that names a program to run. The ADRs of ticket 02 decide
  each of these, and who may name the program.
- The sensor is the GitHub adapter's: on a tree without the adapter it reports nothing and notes it
  (API-tree-without-adapter-reports-nothing).
- The port keeps the three points of the script; the Dependabot settings that hivevm/ocelli found
  unread come after, as a change of their own (maintainer, 2026-12-30).
- `nuc setup` runs the core's part and then the GitHub adapter's part with the same option, in one
  command, the adapter's where the tree carries it. The core's part names no file of the host; the
  adapter's part lives beside the other code of the GitHub adapter (NUC-host-is-an-adapter §2, §5).
- `--open` reads the rules in-process on a view of the tree without the setup file, where the script
  copied the tree. `--close` asks and acts through a trait, as the cores of `nuc branch` do
  (ARCH-branch-cores-act-through-shell), and refuses before its first write. The close finds the
  template's plan and backlog by the commit that added the setup file, through git.
- Each command names in its ADR each way it differs from its script, as `nuc remap` does
  (API-remap-names-its-differences), and the template's take-up names them in its hand-off.
- Two milestones: the sensor ships in `nuc` 0.16.7, and the setup in 0.16.8, both patches under
  OPS-nuc-minor-names-its-floor (maintainer, 2026-12-30). The template's comment on #288 named
  0.17.0; the minor of `nuc` follows the floor, which stays v0.16.0.
- `.agents/lib/` is not ported. It goes with the last script that sources it, in the template.

## Testing decisions

- The cases of the three self-tests move into the tests of this repository, each named by what it
  decides. The sensor's cases run against a stand-in of `gh` that answers the lines of its fixtures,
  as the script's self-test does. The stand-in must run on Linux, macOS, and Windows (Q-4).
- The setup's cases run against fixture repositories with real git, since the close needs the commit
  that added the setup file (TEST-fixtures-keep-own-home). The contract tests are the seam, as for
  `nuc branch` and `nuc remap`.
- Prior art: the tests of `nuc remap`, which port the map script's self-test with its differences
  named, and those of `nuc branch claim`.

## Out of scope

- The Dependabot settings in the sensor, a change after the port.
- The template's take-up: deleting the scripts, the library, and their mentions is the template's
  release, and this repository's take-up of it comes after.
- A host other than GitHub for either command.
- A port of `.agents/lib/`, and any change of `nuc upgrade`.
- Running the sensor in `nuc gate` or in CI.

## ADR impact

Bound by ARCH-rules-ported-gh-for-settings, SEC-checks-and-gh-spawned-directly,
API-sensors-ported-settings-read-inside, API-command-line-explains-clauses,
API-remap-names-its-differences, API-tree-without-adapter-reports-nothing,
ARCH-branch-cores-act-through-shell, SEC-git-transport-on-users-route, and the template's
NUC-template-bash-moves-into-nuc, NUC-host-is-an-adapter, NUC-checks-run-by-nuc, and
NUC-main-only-via-pr.

New ADRs are due before the work starts:

- for the sensor: `nuc` starts `gh` for it, which supersedes the clause of
  ARCH-rules-ported-or-declared, now ARCH-rules-ported-gh-for-settings, on the processes and the
  clause that leaves `repo-settings` unported, which API-sensors-ported-settings-read-inside
  replaced with the port; how `nuc` finds `gh` and what of the environment reaches it, a decision of
  security; and the command with its interface and its differences;
- for the setup: the command, its split into the core's and the adapter's part, and its differences
  from the two scripts.
