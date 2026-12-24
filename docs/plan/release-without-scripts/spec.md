# Spec: `nuc` carries the list of template release v0.15.0, the first without scripts

## Problem

The template wants to lose its bash scripts (issue #203). Its CI already runs `nuc gate --ci`, and
`nuc gate` can run a list of its own on a release without a runner. But no such list exists, and
that is a deadlock:

- **No list.** The template cannot ship a release without a runner before a `nuc` carries its list.
  `nuc` carries no list before such a release exists.
- **Rules that read the scripts.** On a tree without `scripts/`, `docs/check-lists`,
  `github/check-lists`, and `budget/list` fail for a missing file. `traceability/coverage` loses
  nearly every test that cites a `NUC-` ADR, since those tests are the scripts' self-tests.
- **Sensors.** The `rule-load` sensor stops with exit 2 for the missing blob of a script. The
  sensor that runs the checks per commit has no port.
- **The take-up.** `nuc upgrade` keeps a runner a project changed, and the gate then refuses the
  tree. A project's own `run` lines go nowhere.
- **Who decides a check after the cut.** Today the bash of the template is the reference of every
  ported check. Without bash, nobody is named.

## Solution

`nuc` 0.12.0 carries the list of template release v0.15.0. The template tags v0.15.0 on the commit
this plan pins: its `main` without `scripts/`. On that tree, with no bash started but for checks
`nuc.toml` declares:

- `nuc gate`, `nuc gate --ci <target> <base> <head>`, and every hook pass;
- every rule decides what it decided with the scripts, or reports nothing where an ADR says so;
- `nuc sense` runs every sensor of the list; `red-commits` stays unported (drop list of #203);
- `nuc upgrade` from v0.14.5 reaches that tree, or names each line of a project it cannot move.

From then on, an ADR of this repository decides how a check changes. The template's `NUC-` clauses
state the duty and name the rule's key.

## Existing behaviour

- `nuc gate` reads the runner where the tree's release ships one, and runs a list of its own where
  it ships none. The shipped binary carries no list, so it exits 2 on a tree without a runner. The
  contract tests of the gate pin it. The core's unit tests pin the list on a fixture list.
- The hooks run their check through `nuc gate` on a release that ships no runner. The hook tests
  pin it.
- `nuc check` on a tree without `scripts/` reports `absent` for `docs/check-lists`,
  `github/check-lists`, and `budget/list`. Their unit tests pin the case of the missing file.
- `nuc sense rule-load` holds the tree's script to its blob, and `nuc sense red-commits` exits 2 as
  unknown. The sensor tests pin both.
- `nuc upgrade` deletes a runner the project left unchanged and keeps one it changed, with the
  finding `upgrade/file:kept`. Its tests pin it.
- `github/check-lists` decides a gate step as the template's check-github.sh of v0.14.5 does. It
  does not refuse an optional gate step, a shell of its own, or an operator after the step, as
  hivevm/nuc#148 does on the template's `main` (#202).
- What must stay: every verdict on a tree of v0.14.2 to v0.14.5. The parity harness holds it. A
  ticket that changes an existing test names the reason.

How a project gets there: it takes up `nuc` 0.12.0, and nothing changes for it on its release. It
then takes up template release v0.15.0 with `nuc upgrade`.

## Goals served

- G-11: `nuc gate` runs the list `nuc` carries for a release without a runner.
- G-1, G-9: the rules and sensors decide on that release as they did on the last one with bash.
- G-2: every hook passes on that tree.
- G-4: `nuc upgrade` crosses the cut and names what it cannot move.
- Q-1: no rule passes where it could not decide, and no rule fails for a script the release no
  longer ships.
- Q-2: the list keeps the parity with the last runner, and a later change is decided by an ADR.
- Q-4: on that release, the gate needs no bash.
- Q-7: `nuc sense` runs no content of the repository.

## User stories

1. As the template's maintainer, I want a `nuc` that carries the list of v0.15.0, so that I can
   tag the release without `scripts/`.
2. As a maintainer of a derived project, I want `nuc upgrade` to move my own `run` lines into
   `nuc.toml`, or name each it cannot move, so that no check of mine is lost in silence.
3. As a contributor on macOS or Windows, I want the gate and the hooks to run without bash, so
   that I install `nuc` alone.
4. As a maintainer, I want the rules that compared the workflow and the documentation with the
   runner to compare them with the list `nuc` carries, so that they still catch a missing check.
5. As a maintainer, I want the accepted `NUC-` ADRs to stay covered by tests after the self-tests
   go, so that the traceability check stays green for a true reason.
6. As a maintainer, I want to find the commit that turned the checks red, without bash, so that
   the sensor survives the cut.
7. As a maintainer of `nuc`, I want an ADR of this repository to decide each later change of a
   check, so that a rule's text has one owner.

## Implementation decisions

- The ADRs under *ADR impact* decide the behaviour. The tickets repeat none of it.
- The specification moves with this plan. The non-goal *No rules in the tool* and Q-2 name an ADR
  of this repository as the place where a check changes after the last release with bash. G-1 and
  G-9 hold a release without bash to that one.
- The list of v0.15.0 is cut from the runner of the template's `main` at the pinned commit, the
  last runner. Each entry keeps its label.
- Placement knows v0.15.0 as a release with a list. The tables and the passes of the template move
  to v0.15.0 where their blob changes.
- The pinned tree is the template's `main` at the commit this plan pins, with `scripts/` removed
  as the release will remove it. The maintainer tags v0.15.0 on the commit that removes them, and
  changes nothing else before. Where `main` moves first, `nuc` pins again before its release. A
  test holds the list's blobs to the pinned tree.
- `github/check-lists` takes up the gate step of the template's `main` (#202) before the list is
  cut, since the list keeps the last runner's verdicts.
- `nuc sense red-commits` stays unknown, as the drop list of #203 decided on 2026-12-24.
- `nuc upgrade` across the cut moves a project's own `run` line into `nuc.toml` where it can, and
  names each it cannot. It drops no line in silence.
- Out of the list, not ported: the shell lint, `sensor-repo-settings.sh`, the map script of the
  normalization, and `scripts/lib/`. v0.15.0 removes `scripts/` whole (decided 2026-12-24): what
  the template keeps of them moves out of `scripts/` before the tag, such as under
  `.agents/skills/`, or is dropped. A project declares ShellCheck in `nuc.toml` for scripts of
  its own.
- The close of a project's setup moves into a script of the template's `setup-project` skill;
  `nuc` 0.12.0 brings no command for it (decided 2026-12-24).
- The tickets gather on one `feat/` branch, worked one after another, which reaches `main` with the
  last ticket. An ADR flips to accepted there, as the maintainer decides then.

## Testing decisions

- Contract tests on the binary, on the pinned tree without `scripts/`: `nuc gate`, `nuc gate --ci`,
  every hook, and `nuc check`, each with no bash on the `PATH` but for a declared check.
- The core's unit tests of the list, as the fixture list has them today, repeated on the real list.
- The parity harness compares the list with the last runner on the pinned tree with `scripts/`,
  for every entry.
- Unit tests of each rule that reads the scripts, on a tree with and without them.
- Upgrade tests from v0.14.5 to the pinned tree, with a project's own `run` lines in its runner.

## Out of scope

- any change in the template repository; the maintainer tags v0.15.0;
- the release of `nuc` 0.12.0, its Feature, and the pin of this repository;
- this repository's take-up of v0.15.0, and its own CI, which stays on the bash runner until then
  (SEC-gates-switch-per-check);
- a port of the shell lint, `sensor-repo-settings.sh`, the map script of the normalization, or
  `scripts/lib/`;
- a list for any release after v0.15.0.

## ADR impact

The first tickets propose these ADRs, each handed to the maintainer before work against it:

- the owner of a check after the last release with bash: an ADR of this repository decides the
  change, and the spec moves with it;
- the rules that read the runner or the scripts, on a release with a list: `docs/check-lists`,
  `github/check-lists`, `budget/list`, and `traceability/coverage`;
- the `rule-load` sensor on a release without scripts, in place of a clause of
  API-sensors-ported-by-git, now API-sensors-ported-to-the-list, with `red-commits` left unported;
- `nuc upgrade` across the cut, beside API-upgrade-from-v0-14-2, now API-upgrade-across-the-cut.

These bind the work as well: API-gate-runs-runner-lists (clause 13), API-releases-nuc-knows,
API-hook-checks-without-runner, API-toml-rules-and-hooks, SEC-gate-judges-in-ci,
SEC-gates-switch-per-check, TEST-tables-copied-from-last-runner,
TEST-parity-corpus-pins-last-runner,
NUC-checks-are-bash, OPS-nuc-version-by-change, ARCH-rules-git-gate-runs-bash, and
ARCH-rules-hooks-plans-with-findings.
