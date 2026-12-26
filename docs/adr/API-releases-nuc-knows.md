# API-releases-nuc-knows: `nuc` knows the template releases from v0.14.2 on at which a ported check, sensor, or script changed, refuses a tree of an earlier release, places every other tree at the latest it knows at or before the tree's, and the parity harness and the copies of the tables hold each of them

- **Status:** ⚪ superseded by API-releases-from-v0-15-0
- **Date:** 2026-12-22
- **Deciders:** Markus Brigl
- **Applies to:** the earliest release `nuc check`, `nuc sense`, `nuc branch`, and `nuc gate` decide, the list of the releases `nuc` knows in `src/placement.rs` and the release it compares a tree at, the release a rule and a sensor check a tree as, the blobs of the template's scripts `nuc` carries per release, the rows of `tests/parity/releases.tsv`, the release of each tree `tests/parity/corpus.toml` pins, and the releases of the copies of the template's tables under `tests/tables/`

## Context

Which template releases `nuc` knows was stated in five records: the floor and the placement of a
tree in the one that couples a project to `nuc` by its `nuc.toml`, the release a sensor reports
as in the one that ports the sensors, the compared release and the blobs in the one of `nuc gate`,
the release of each pinned tree in the one of the parity corpus, and the releases before the floor
in the one of the copied tables. The code holds one list, `placement::KNOWN`, and one function,
`placement::compared`, since ticket 02 of the design revision of 2026-12-22. The survey of that
revision found the five statements apart. The human decided on 2026-12-22 to bring them together
in the normalization, rather than in a successor of its own, since each of the five records decides
more than the releases.

All of this was first decided with the floor at v0.5.0, then at v0.11.0. On 2026-12-20 each
project that runs `nuc` carried v0.14.2 on its `main`: nectar, ocelli, forager, comb, brood,
opamp-fleet, imedge, and this repository. The maintainer decided that day to move the floor to
v0.14.2. A project on an earlier release takes up v0.14.2 with `nuc` 0.8.0, the last that decides
its release.

The floor costs. Each rule, sensor, and hook that changed between v0.11.0 and v0.14.2 carried a
branch for each behaviour, with unit tests and a tree in the parity corpus. Sixteen of the corpus's
seventeen trees carried a release before v0.14.2. The parity job was the longest of the checks the
gate runs side by side.

G-1 asks that a derived project get the findings of the bash checks of its own release, Q-1 that
nothing pass when it could not decide, Q-2 that the parity harness report zero differences, and
Q-6 that an update of `nuc` alone turn no green project red.

## Decision

We will have `nuc` know the template releases from v0.14.2 on at which a ported check, sensor, or
script changed, refuse a tree of an earlier release, and place every other tree at the latest
release it knows at or before the one the tree carries.

1. **The floor.** v0.14.2 is the earliest release `nuc` decides.
   - `nuc check`, `nuc sense`, and `nuc branch` must refuse every tree whose README names an
     earlier release, with exit 2.
   - They refuse it whichever rules `nuc.toml` turns on.
   - A rule knows no behaviour of a release before v0.14.2.
   - `nuc hook` decides such a tree as v0.14.2, as
     [API-toml-rules-and-hooks](API-toml-rules-and-hooks.md) decides.
2. **The behaviour.** A rule knows the releases from v0.14.2 on at which its bash check changed. It
   checks a tree as the latest of them at or before the release the tree carries. It checks a tree
   of v0.14.2 as the bash check of v0.14.2 does. A rule whose bash check never changed from v0.14.2
   on does not read the release.
3. **A later release.** `nuc` checks a release newer than any it knows as the newest one it knows.
   The `nuc.toml` of a release that changes a check raises its minimum to a `nuc` that ports the
   change.
4. **`unreleased`.** `nuc` checks it as the newest release it knows.
5. **Not decided.**
   - `nuc` refuses a tree without a `README.md`, whatever rules are turned on.
   - It refuses a tree whose README has no `Template release` line, or a line that names no
     release, unless `docs/template-release` is turned on.
   - With that rule on, the rule fails the run with the finding the bash reports. A rule that reads
     the release then reports only the findings it reports on every release it knows. No release
     takes those findings back.
6. **The sensors.** `nuc sense` must report as the sensor of the release the tree carries, as the
   rules do. Where the README names no release, it must report as the newest release `nuc` knows.
   - A tree whose release has no such sensor is not decided. `nuc sense` must exit 2 there, with
     the key `[sense/<name>:release]`.
   - `tests/parity/releases.tsv` must name the releases at which each sensor changed, in a row
     `sense/<name>`, as it does for each rule. A change of the sensor's script, of a library it
     sources, or of its path counts.
7. **The compared release.** Where `nuc` holds a file of the tree to the template's by its blob,
   the compared release is the latest release `nuc` carries blobs for, at or before the release the
   tree carries. For a release newer than any `nuc` knows, it is the newest one `nuc` knows. A tree
   placed at the newest release compares with that release's blobs.
   - `nuc` must carry the blobs for v0.14.2 and for each later release it knows at which a ported
     script or one of its libraries changed. It may carry them for any other release from v0.14.2
     on.
   - `nuc gate` compares a script it ports, and `nuc sense rule-load` the tree's binding ADRs
     sensor, at that release, as [API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) and
     [API-sensors-ported-by-git](API-sensors-ported-by-git.md) decide.
8. **The corpus.** The parity corpus pins a tree of v0.14.2, and a tree of each later release at
   which a ported check changed.
   - Each pinned tree must carry template release v0.14.2 or later, but for one entry: the
     template at v0.11.1, whose table in `tests/parity/corpus.toml` carries the key
     `hooks = true`.
   - The harness must refuse every other entry whose tree names an earlier release or none, and must
     never compare it.
9. **The copies of the tables.** The parity harness holds each release from v0.14.2 up to the
   newest on its pinned trees.
   - No copy of the cases of a bash self-test of a release before v0.14.2 stays.
   - A self-test may keep its cases inline and have no table. A list of its cases at the release
     that brings it may then stand beside a test. That test holds the unit tests to the list.

**Out of scope:**

- what `nuc.toml` holds, the default state of a rule, and how `nuc hook` departs from these
  clauses, which [API-toml-rules-and-hooks](API-toml-rules-and-hooks.md) decides;
- how `nuc gate` holds a script to its blob and what it runs as bash, which
  [API-gate-runs-runner-lists](API-gate-runs-runner-lists.md) decides;
- which repositories form the corpus and what the harness compares on them, which
  [TEST-parity-corpus-pinned](TEST-parity-corpus-pinned.md) decides;
- how the copies of the tables are taken and run, which
  [TEST-template-tables-copied](TEST-template-tables-copied.md) decides.

## Latitude

None.

## Alternatives considered

- **The releases in each record that needs them** — what the five records said until 2026-12-22.
  Each stated the floor or a placement in its own words, and the code had four lists before
  ticket 02 made them one. A change of the floor would have to find each.
- **A successor of its own before the normalization** — ticket 06 of the design revision of
  2026-12-22. A successor supersedes whole records, and each of the five decides more than the
  releases, so it would have restated all five. The human chose the normalization.
- **Drop `Input::Release`, `on_every_release`, and `Checked::OnEveryRelease`** — no rule reads the
  release while `nuc` knows one release alone. The human kept them for a next release whose check
  changes.
- **Keep the floor at v0.11.0** — what was decided on 2026-12-13. A project on any release from
  v0.11.0 on gets the findings of its own release. But no project that runs `nuc` carries one
  before v0.14.2, and every rule, sensor, and hook carried branches, tests, and corpus trees for
  twelve releases nobody checks with it.
- **The floor at v0.14.0, the first release of its minor** — one floor per minor of the template.
  But v0.14.1 and v0.14.2 changed checks `nuc` ports, the reading of fences and of the review
  binding among them, so two more behaviours would stay for releases no project carries.
- **Keep the floor at v0.5.0** — what was decided on 2026-11-06. A project on any release from
  v0.5.0 on gets the findings of its own release. But no such project runs `nuc`, and every rule,
  sensor, and hook carries branches, tests, and corpus trees for releases nobody checks with it.
- **Only the newest release** — the floor would move with each template release. A project on an
  earlier release would get the findings of a release it does not carry until it takes up the
  newest, against G-1.
- **The floor for the rules that read the release alone** — what was decided with the floor at
  v0.5.0: `nuc check` refused an early tree only when a rule turned on read the release. But a tree
  `nuc` does not decide would then pass under a configuration of rules that ignore the release, and
  the maintainer chose one refusal for every tree.
- **The floor for `nuc check` alone** — no word on the other commands. But the sensors and the
  branch commands would keep their branches for v0.11.0 to v0.14.1, and their scenarios would keep
  needing trees of those releases.
- **A new rule ID for each changed bash check** (`docs/adr-supersessions-2`). No rule would read
  the release. But the ID of the same rule would change with every release that touches its check,
  against G-6, and `nuc explain` would have to tell the two apart.

## Sources / Prior art

- `src/placement.rs`: `KNOWN`, `newest`, and `compared`, the one list in the code.
- `tests/parity/releases.tsv`: the releases at which each ported check and sensor changed, and the
  reasons a rule checks some of them alike.
- The `Template release` line of the README on `main` of each derived project, read on 2026-12-20.
- [NUC-releases-are-semver-tags](NUC-releases-are-semver-tags.md): the `Template release` line.

## Consequences

- Positive: the releases `nuc` knows stand in one record, as they stand in one list of the code. A
  change of the floor or a new known release changes one record and one list.
- Positive: each rule, sensor, and hook keeps one behaviour up to v0.14.2. A table of the rules per
  release, as `nuc gate` needs one, starts at v0.14.2, with a row for each later release at which a
  ported check changed.
- Negative / trade-offs: a project on a release before v0.14.2 that runs `nuc check`, `nuc sense`,
  or `nuc branch` gets exit 2 where it got findings. It takes up v0.14.2 with `nuc` 0.8.0, and
  pins the Feature to 0.8 until then.
- Negative / trade-offs: a rule that changed carries both behaviours, together with tests and corpus
  trees for each. Without `docs/template-release` turned on, a tree with no readable release line
  is not decided by the rules that read it, so it exits 2 rather than 1.
- Follow-ups: when no derived project carries v0.14.2 any more, the floor can move again.

## Enforcement

The tests of the rules that read the release, and those of `tests/check.rs` and
`tests/releases.rs`, must cite this ADR with a `Verifies:` marker. They check the following:

- a rule checks a tree of each release at which its bash check changed as that bash check does;
- `nuc check`, `nuc sense`, and `nuc branch` refuse a tree of v0.14.1 with exit 2, whichever rules
  are turned on, a configuration with no rule that reads the release among them;
- `nuc check` decides a tree of v0.14.2;
- `nuc` refuses a tree whose release it cannot place;
- each row `sense/<name>` of `tests/parity/releases.tsv` is held to the template's trees, as the
  rows of the rules are (clause 6).

`tests/releases.rs` fails on a rule of `tests/parity/releases.tsv` that does not read the release
and whose bash check changed at a release from v0.14.2 on. A reason of its row covering that
release lets it pass. The parity harness runs the template at v0.14.2 and at each later release at
which a ported check changed, and refuses an entry before v0.14.2 but the hooks' entry.

`tests/bash_cases.rs` must cite this ADR with a `Verifies:` marker. It fails on a list under
`tests/bash_cases/` frozen at a release before v0.14.2 (clause 9).
