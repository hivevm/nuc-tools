# API-gate-labels-name-no-script: From template release v0.16.0, the two entries of the GitHub adapter in the list `nuc` carries are labelled `github: adapter check` and `github: action refs sensor`, which name no script

- **Status:** 🟡 proposed
- **Date:** 2026-12-26
- **Deciders:** Markus Brigl
- **Applies to:** the labels of the entries of the GitHub adapter in the list `nuc` carries, in `src/gate/lists.rs`, what `nuc gate` shows for them, the labels `nuc gate --only` takes for them, and the release notes that name the change

## Context

API-gate-runs-runner-lists §13 has each entry of the list `nuc` carries keep the label the last
runner gave its check. A host's check keeps the label of the host loop, `<host>: <name>.sh`. So the
two entries of the GitHub adapter are labelled `github: check-github.sh` and
`github: sensor-action-refs.sh`. Each names a script under `scripts/host/github/` that no release
from v0.15.0 on ships. The rules of the first run in-process, and the second is
`nuc sense action-refs`.

The label is what a reader sees in the gate's output, what `nuc gate --only` selects by, and what a
job of `checks.yml` names to run a subset (SEC-gate-jobs-split-declared-checks §8). A label must
also differ from every label `nuc.toml` declares, or `nuc gate` exits 2
(API-command-line-and-claim-exits §2). The template names neither label in any file of v0.17.0.

From template release v0.15.0 on, a change of an entry of the list is this repository's to make
(DEV-checks-change-here-after-bash §2). The maintainer decided on 2026-12-26 that the two entries
take labels that name no script, and asked this ADR to propose them.

## Decision

We will label the two entries of the GitHub adapter by what they run, not by a script.

1. **The entries and the first release.** The change decides the list of every template release
   from v0.16.0 on, on every tree `nuc` decides.
2. **The labels.**
   - The entry of the rules `github/check-lists`, `github/opens-no-issue`, and
     `github/template-identity` is labelled `github: adapter check`. It was
     `github: check-github.sh`.
   - The entry of the sensor `nuc sense action-refs` is labelled `github: action refs sensor`. It
     was `github: sensor-action-refs.sh`.
   - Each keeps the prefix `github: ` of the host loop, so that a reader tells the adapter's entries
     from the core's. Each ends as the other entries of the list end, in `check` or `sensor`.
3. **What stays.** The rules, the sensor, their order in the list, and their verdicts stay. The old
   labels select nothing.
   - `nuc gate --only "github: check-github.sh"` exits 2 as for any label no check carries.
   - A `nuc.toml` that declares a check with a new label refuses as its label clause says.
4. **This narrows** the sentence of API-gate-runs-runner-lists §13 that keeps the label of the
   host loop. Every other entry keeps the label of the last runner.
5. **How a project moves.** A project replaces each old label it names, such as in a script or a
   job that runs `nuc gate --only`, by the new one. A project that declares a check under a new
   label renames its own. The release notes of 0.16.0 name both labels with this ADR.
6. **Parity.** No case of the copied tables names a label of the list, so none moves.

**Out of scope:**

- the labels of the other entries, which keep the last runner's;
- the labels of a project's declared checks.

## Latitude

None.

## Alternatives considered

- **Keep the labels** — nothing moves. But each names a file no release ships, and a reader who
  looks for it finds nothing.
- **`GitHub adapter` and `Action refs sensor`, without the prefix** — closer to the core's labels.
  But the prefix is what tells the adapter's entries apart, and a project on another host reads it
  as the part it deleted.
- **One word each, such as `github-adapter`** — a label a step names without quotes. But no other
  entry is one word, and SEC-gate-jobs-split-declared-checks §8 reads a label in double quotes.
- **The old labels kept as aliases of `--only` for one release** — a project's scripts would not
  break at once. But `--only` would then select by two names, and the old ones still name files no
  release ships. No job of `checks.yml` names them yet, since `--only` beside `--ci` is new in
  0.16.0.

## Sources / Prior art

- The list of template release v0.15.0 in `src/gate/lists.rs`, as it stands on 2026-12-26.
- The tree of template release v0.17.0, read at its tag: no file names either label.
- The plan of `nuc` 0.15.0, which left the labels for 0.16.0.

## Consequences

- Positive: no label of the gate names a file the project does not have.
- Negative: a script or a habit that runs `nuc gate --only "github: check-github.sh"` exits 2 under
  0.16.0 until it names the new label. The release notes name it.

## Enforcement

The tests of the gate's lists cite this ADR with `Verifies: API-gate-labels-name-no-script`. They
check two things:

- the list of every release `nuc` knows labels the two entries `github: adapter check` and
  `github: action refs sensor`;
- no label of the list names a file ending in `.sh`.
