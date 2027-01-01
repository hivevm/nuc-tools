# API-repo-settings-reads-dependabot: `nuc sense repo-settings` reports Dependabot alerts and Dependabot security updates as two points, each expected on, after the three points of the script

- **Status:** 🟢 accepted
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the two points of the Dependabot settings in the report of `nuc sense repo-settings`, the two calls of `gh` that read them, in `src/sense/repo_settings.rs` and in its part of `src/shell/sense.rs`, the sensor's explain text, its tests and the stand-in `gh` of its contract tests, and the list under *Repository settings* of `CONTRIBUTING.md`

## Context

`nuc sense repo-settings` reports each setting of the host's repository that differs from
*Repository settings* of `CONTRIBUTING.md`, as the template's script of v0.18.0 reported it (G-12).
It reads three points: the rules in effect on `main`, push protection of secret scanning, and
private vulnerability reporting.

Issue #325 found that it reads neither Dependabot alerts nor Dependabot security updates. A
project that pins its actions to a commit SHA and locks its dependencies relies on both, and no
file of the repository holds them. So a setting turned off goes unseen. The issue proposes to
read both through the REST API, `GET /repos/{owner}/{repo}/vulnerability-alerts` and
`GET /repos/{owner}/{repo}/automated-security-fixes`.

Issue #332 lists it as its seventh check. hivevm/ocelli wrote a sensor of its own for it,
`.github/scripts/sensor-dependabot-settings.sh`:

- It asks `gh api repos/<repo>/vulnerability-alerts --silent`. GitHub answers 204 where the
  alerts are on, and 404 where they are off or the token may not read them. `gh` exits 0 on the
  first alone.
- It asks `gh api repos/<repo>/automated-security-fixes` with the expression
  `"\(.enabled) \(.paused)"` for `--jq`. It reports the updates as off, as paused, or as
  unreadable.

API-sensors-join-by-own-adrs lets an ADR of its own that names it add points to the report of
`repo-settings`, after the script's. Its other items hold: `nuc` hands `gh` an expression for
`--jq`, reads only the lines `gh` prints, and counts a call that fails as a setting it cannot
read.

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`:

- both settings are expected on, as fixed points;
- `CONTRIBUTING.md` of this repository names both under *Repository settings*;
- the settings walk of the `normalize` skill is the template's, and this plan does not change it.

## Decision

We will have `nuc sense repo-settings` report Dependabot alerts and Dependabot security updates as
two points, each expected on.

1. **The calls.** After the script's four calls, the sensor asks `gh` two more, each from the root
   of the repository, as the other calls are asked:
   - `gh api repos/<repo>/vulnerability-alerts --silent`, whose exit alone it reads;
   - `gh api repos/<repo>/automated-security-fixes --jq '"\(.enabled) \(.paused)"'`, whose standard
     output it reads.
2. **The alerts.** Where the first call exits 0, the alerts are on, and the point matches.
   - Otherwise the point reads `Dependabot alerts are off, or could not be read`.
   - GitHub answers an alert that is off as it answers a token that may not read it, so the point
     names both.
3. **The security updates.** The second call's line decides the point.
   - `true false` matches.
   - `true true` reads `Dependabot security updates are paused`.
   - A line that starts `false ` reads `Dependabot security updates are off`.
   - Any other line, and a call that fails, reads `Dependabot security updates are off, or could
     not be read`. GitHub answers 404 where the updates are not enabled, as it answers a token
     that may not read them.
4. **The order.** The two points follow the three points of the script, the alerts first.
   - The headline counts them with the script's points.
   - Where all five match, the report is the script's report of no difference.
5. **The expectation.** Both settings are expected on, whatever `CONTRIBUTING.md` says. The sensor
   reads no line of `CONTRIBUTING.md` for them.
6. **`CONTRIBUTING.md`.** This repository's *Repository settings* names both settings, each
   enabled, beside the other settings, so that the points compare with a line a maintainer reads.
7. **The rest.** Every other item of the sensor holds as API-sensors-join-by-own-adrs decides it:
   - the key `[sense/repo-settings:gh]` where the `PATH` holds no `gh`;
   - the key `[sense/repo-settings:repo]` where `gh` resolves no repository;
   - no call and no report on a tree without `.github/`;
   - exit 0 where it reported, whatever the points.

**Out of scope:**

- the settings walk of the `normalize` skill, and the template's `CONTRIBUTING.md`, which the
  template's maintainer decides;
- a setting a project turns off on purpose, which the point reports all the same;
- Dependabot's version updates, which `.github/dependabot.yml` holds in the tree.

## Latitude

None.

## Alternatives considered

- **Read the expectation from a line of `CONTRIBUTING.md`, as #325 proposes** — a project that
  turns a setting off says so once. But no other point reads its expectation from a line, and the
  sensor would need a grammar for it.
- **A sensor of its own, as hivevm/ocelli's** — the template's sensor unchanged. But G-12 names
  one sensor for the settings, and a take-up that follows the settings walk runs only that one.
- **Both settings as one point** — a shorter report. But each setting is turned on and off alone,
  and the point would not say which.
- **Tell alerts that are off from a token that may not read them** — a more exact point. But
  GitHub answers both with 404, and no other call tells them apart.

## Sources / Prior art

- Issue #325 and issue #332, check 7.
- hivevm/ocelli: `.github/scripts/sensor-dependabot-settings.sh`, read on 2027-01-01 through
  `gh api`.
- GitHub's REST API, *Check if vulnerability alerts are enabled for a repository* and *Check if
  Dependabot security updates are enabled for a repository*: the answers 204 and 404, and the
  fields `enabled` and `paused`, read on 2027-01-01.
- `src/sense/repo_settings.rs`, the calls, the points, and the report.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: a maintainer who runs the sensor sees a Dependabot setting turned off (G-12).
- Positive: hivevm/ocelli deletes its sensor and its self-test.
- Negative: the report of a repository where either setting is not on, or cannot be read, changes
  from the script's. G-12
  names the script's report, so its text changes with this ADR.
- Negative: a project that turns a setting off on purpose sees the point on every run.
- Negative: the sensor asks `gh` six calls, two more than the script.
- Follow-ups: the change of G-12, which the human lands; the settings walk of the `normalize` skill
  in the template.

## Enforcement

The unit tests of the core of `repo-settings` and its contract tests in `tests/contract.rs` must
cite this ADR with `Verifies: API-repo-settings-reads-dependabot`. On a stand-in `gh` first on the
`PATH`, they must check the following:

- The stand-in checks the arguments and the `--jq` expression of each of the two calls.
- Alerts on and updates `true false` match, and the report of the script's cases keeps its bytes.
- Alerts off reads the point of item 2.
- Updates `true true`, `false false`, an empty line, and a failed call each read the point of
  item 3.
- The two points follow the script's points, and the headline counts all five.
- On a tree without `.github/`, neither call is asked.
