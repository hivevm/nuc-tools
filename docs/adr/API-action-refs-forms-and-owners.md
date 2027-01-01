# API-action-refs-forms-and-owners: `nuc sense action-refs` takes five options of `nuc`'s own, each opt-in: the workflows a form holds for, an allowlist of owners, a first party on a major tag, the version comment of a SHA, and the Dependabot entry under `--require sha`

- **Status:** 🟡 proposed
- **Date:** 2027-01-01
- **Deciders:** Markus Brigl
- **Applies to:** the options `--files`, `--owners`, `--first-party`, `--version-comment`, and `--dependabot` of `nuc sense action-refs`, in `src/sense/action_refs.rs` and in its part of `src/shell/sense.rs`, what each adds to the failed list, the usage errors of their combinations, the sensor's explain text, and their tests

## Context

`nuc sense action-refs` ports the template's sensor. It reads each `uses:` line of every workflow
under `.github/workflows`. It counts the references on a major tag, on a full version tag, and on
a commit SHA. With `--require sha` it fails a reference on a tag. With `--require major-tag` it
fails a reference on a SHA, and a `.github/dependabot.yml` without a `github-actions` entry.

Issue #332 found five projects that hold the form of their references in scripts of their own,
around the sensor or in its place:

- hivevm/brood runs the sensor twice on temporary repositories: `--require sha` on the release
  workflow, which holds the rights to publish, and `--require major-tag` on the rest. Each SHA of
  the release workflow must carry a comment `# v<version>`.
- hivevm/nectar checks the `github-actions` entry of `.github/dependabot.yml` before it runs the
  sensor with `--require sha`.
- hivevm/scout fails an action whose owner is neither `actions` nor `hivevm`. Another owner joins
  by an ADR.
- mbrigl/opamp-fleet holds `actions` on a major tag and every other owner on a SHA with a comment
  `# vX.Y.Z`. It checks the Dependabot entry, and with `--resolve` the tag of each comment over the
  network.
- hivevm/ocelli's `check-dependabot.sh` asks for the entry under `--require sha`, with a
  `directory: /`, without `open-pull-requests-limit: 0`, and without a `target-branch`.

API-sensors-join-by-own-adrs lets an option of `nuc`'s own on a ported sensor join by an ADR of
its own that names it. Without such an option, the sensor reports and exits as without the ADR.
A declared check of today thus keeps its result (Q-6). This repository declares
`nuc sense action-refs --require sha` (SEC-action-shas-declared-in-toml).

The maintainer decided on 2027-01-01, in `docs/plan/nuc-0-16-15/spec.md`, that the five are
options, each opt-in, and that a form per workflow is two declared checks.

## Decision

We will have `nuc sense action-refs` take five options of `nuc`'s own, each changing nothing
unless it is given.

1. **`--files <pathspec>`.** The option may be given more than once. Each value is a git pathspec,
   its magic such as `:!` included, as a string of `files` of a `[[check]]` table takes it.
   - The sensor lists the workflows as it does today. It then reads only each workflow that git
     lists for the pathspecs, as `git ls-files -- <pathspec>…` lists it.
   - The option combines with no `--require`, with either form, and with every other option.
   - Where no workflow is left, the sensor reports as on a tree without workflows.
   - The option changes no reading of `.github/dependabot.yml`.
   - A form per workflow is two declared checks, one with the pathspec of the workflow, one with
     its exclusion `:!`.
2. **`--owners <owner>[,<owner>]`.** The value is a list of owners, separated by commas, without
   blanks. The owner of a reference is its part before the first `/`.
   - A reference whose owner the list does not name is outside the decided form.
   - The owners are compared byte for byte.
   - A local action `./…` and an image `docker://…` name no owner and are not held.
   - The option needs a `--require`, of either form.
3. **`--first-party <owner>[,<owner>]`.** The value is a list of owners, as for `--owners`.
   - A reference of such an owner must be on a major tag, as `--require major-tag` reads one.
   - A reference of such an owner on a commit SHA is outside the form. So is one on a full version
     tag, as today.
   - A reference of every other owner keeps the form of `--require sha`.
   - The option needs `--require sha`.
4. **`--version-comment`.** Each reference on a commit SHA that the form holds must be followed,
   on its line, by a comment that names a version.
   - The comment is blanks, `#`, optional blanks, `v`, and numbers joined by dots, such as
     `# v4.2.2` or `# v4`, with nothing but blanks after it.
   - A reference on a SHA without such a comment is outside the form.
   - A reference of a first party on a major tag needs no comment.
   - The option needs `--require sha`.
5. **`--dependabot`.** A `.github/dependabot.yml` without a `github-actions` entry is outside the
   form, as `--require major-tag` reads the entry today.
   - The option needs `--require sha`. `--require major-tag` asks for the entry already.
6. **The outcome.** Each reference or file outside the form adds one line to the failed list. The
   list stands on the standard error, as today.
   - Each line names the file, the line, and the reference, and says which option it breaks.
   - The headlines keep their wording. Their counts count the workflows `--files` leaves and the
     lines the options add. The wording of a new line is `nuc`'s.
7. **Usage errors.** `nuc sense action-refs` exits 2 as a usage error, where:
   - an option that needs a `--require` is given without it, or with the other form;
   - `--owners`, `--first-party`, `--version-comment`, or `--dependabot` is given twice;
   - the value of `--owners` or `--first-party` is empty, or holds an empty owner;
   - `--files` has no value, or an empty one.
8. **Without the options.** Without any of the five, the sensor's report, its failed list, and its
   exit keep their bytes on every tree. API-sensors-join-by-own-adrs decides so for a ported
   sensor.
9. **The parts not taken.** The sensor does not take these parts of the projects' scripts:
   - the tag of each comment resolved over the network, as mbrigl/opamp-fleet's `--resolve` does.
     A command a gate runs needs no network (Q-11);
   - a version comment of three numbers alone, as mbrigl/opamp-fleet asks. hivevm/brood passes a
     comment of one or two numbers, and a release of an action may carry such a tag;
   - hivevm/ocelli's stricter reading of the Dependabot entry: its `directory: /`, and an entry
     with `open-pull-requests-limit: 0` or a `target-branch` that does not count. One reading of
     the entry serves both forms, and the stricter one would change the result of
     `--require major-tag` (Q-6);
   - the temporary repositories of hivevm/brood. `--files` reads the workflows in place.

**Out of scope:**

- a table of forms in `nuc.toml`;
- the first party of `--require major-tag`, where every owner is already on a major tag;
- the wording of each new line of the failed list;
- the Dependabot entries of other ecosystems.

## Latitude

None.

## Alternatives considered

- **A table in `nuc.toml` that maps workflows to forms** — one declared check for every form. But
  it widens the contract of `nuc.toml` for one sensor (API-command-line-explains-clauses), where
  two declared checks with `--files` say the same.
- **The version comment and the Dependabot entry always under `--require sha`** — no options. But
  that turns a green project red, such as one whose SHAs carry no comment (Q-6).
- **`--owners` without a `--require`, as a count in the report** — a report of the owners. But the
  projects asked for a failure, and a sensor fails only under `--require`.
- **The owners compared without regard to case, as GitHub compares them** — a reference written
  in another case passes. But the scripts compare byte for byte, and a workflow writes an owner as
  its repository names it.
- **The workflows read by `--files` matched in-process, without git** — no process beside the
  listing. But a pathspec and its magic are git's, and `nuc gate` asks git for `files` too.
- **The first party named by `actions` alone, as mbrigl/opamp-fleet's script fixes it** — no
  value to write. But hivevm/brood holds its own workflows on major tags too, and an owner list
  serves both.

## Sources / Prior art

- Issue #332, check 5, and the survey of 2027-01-01.
- `.github/scripts/check-action-refs.sh` of hivevm/brood, hivevm/scout, hivevm/nectar, and
  mbrigl/opamp-fleet, and hivevm/ocelli's `.github/scripts/check-dependabot.sh`, read on
  2027-01-01 through `gh api`.
- `src/sense/action_refs.rs`, how the sensor reads a reference, its forms, and the entry.
- SEC-action-shas-declared-in-toml, this repository's form.
- The plan `docs/plan/nuc-0-16-15/spec.md` and the maintainer's decisions of 2027-01-01.

## Consequences

- Positive: the five projects can delete their scripts of the form and declare the sensor with
  options instead.
- Positive: a declared check without the options keeps its result (Q-6, G-9).
- Negative: a form per workflow is two declared checks, whose pathspecs the project keeps
  complementary. A workflow that neither names is read by none.
- Negative: hivevm/ocelli keeps its script for the stricter Dependabot entry, or drops that part.
- Negative: mbrigl/opamp-fleet keeps its `--resolve` over the network, or drops it.
- Negative: a `nuc.toml` that declares an option needs `minimum` 0.16.15.
- Follow-ups: whether this repository declares `--version-comment` and `--dependabot`, which
  SEC-action-shas-declared-in-toml asks in prose.

## Enforcement

The unit tests of `src/sense/action_refs.rs` and the contract tests in `tests/contract.rs` must
cite this ADR with `Verifies: API-action-refs-forms-and-owners`. They must check the
following:

- With `--files` naming one workflow, a reference on a tag in another workflow passes under
  `--require sha`. With its exclusion `:!`, the one workflow is not read.
- With `--owners actions,hivevm`, a reference of another owner fails under either form. A local
  action and an image pass.
- With `--first-party actions` and `--require sha`, `actions/checkout@v4` passes, and the same
  action on a SHA fails. A reference of another owner on a major tag fails.
- With `--version-comment`, a SHA followed by `# v4.2.2` passes, and a SHA without a comment, or
  with a comment that names no version, fails.
- With `--dependabot`, a tree without the `github-actions` entry fails under `--require sha`.
- Each usage error of item 7 exits 2.
- Without the options, each case of the copied table of the sensor and each existing contract case
  keeps its bytes.

`nuc explain action-refs` prints a text that names each option.
