# Ticket: The parity corpus pins the template at v0.13.0, v0.13.1, and v0.13.2

## What to build

The parity harness compares `nuc` with the bash on the template's trees of the three releases, now
that the rules and sensors that changed there read them (tickets 03 to 09):

| Name | Commit | Why |
|---|---|---|
| `nuc-v0-13-0` | 38797bf67915a27811ab673395bf34eb72bbe17c | the rules and sensors of v0.13.0 |
| `nuc-v0-13-1` | ebbd5386c93d1ef8127a2474ad96a69d9b0d5fda | the host adapter and the hand-off commit |
| `nuc-v0-13-2` | 794fc0ac7dd8a5d382f6cff030f189203903af5c | the runner of the gate's parity, rule load |

Each entry carries its `cost`, measured as the header of `tests/parity/corpus.toml` says. Where no
runner of CI is at hand, it is measured on a workstation and scaled, as the entry of nectar was,
and the hand-off says so.

What the pins bring:

- **The rows.** Every function and library that changed at the three releases stands in
  `tests/parity/releases.tsv`, with its release or a reason:
  - `scripts/lib/adr.sh` changed at v0.13.0, and `scripts/lib/git.sh` and `scripts/lib/root.sh`
    at v0.13.1. Each sensor that sources them and reports alike, such as tests-kept, backlog,
    plan-frontier, and action-refs, gets the reason.
  - Comment-only changes, such as the documentation check and the revision-due sensor at v0.13.2,
    need none.
- **The moved sensor.** The action references sensor lies at `scripts/host/github/` from v0.13.1
  on. Its row names its path per release, or a second row holds the new path. The harness runs it
  from where the tree has it.
- **The libraries of a host script.** `scripts/check-parity.sh` resolves a `source` line
  `../../lib/<file>` of a host script to `scripts/lib/<file>`, for the rows and for the blob list.
- **The rows and variants that exist.** Each runs on every template tree of the corpus where it
  names none, so the new pins reach them. The ticket scopes each to the trees before v0.13.x, or
  adapts it to them:
  - every row of `tests/parity/gates.tsv` names `-` as its trees, so it runs on the pins, where
    `nuc gate` reads the runner of ticket 01;
  - `bash-self-tests-red` lists `Repository settings sensor self-test`, which v0.13.1 labels
    `github: test-sensor-repo-settings.sh`, and lacks the new bash self-tests of Budget,
    Boundary, Fixups, Rule load, and the host;
  - `library-changed` lists the checks that source a library, which v0.13.x changed;
  - the variant `check-lists-job-unnamed` of `tests/parity/variants.tsv` names no trees. From
    v0.13.1 on, `docs/check-lists` reads no workflow, so the bash reports nothing on it there.

  Ticket 12 adds the gate scenarios and variants of v0.13.x.
- **The branch scenarios** run on the new trees with the readiness message of ticket 10.
- **The sensors' scenarios** run on the three trees, with the rows tickets 06 to 09 added.
- **The two rows of the hand-off README.** Ticket 08 changed the rows
  `review-binding tree --hand-off README.md` and `... HEAD HEAD` of `tests/parity/sensors.tsv` to
  name `.github/PULL_REQUEST_TEMPLATE.md`, and ticket 09 removed both. On a tree without a release
  line, the harness ran the bash of v0.12.0, which reads `--hand-off`, while `nuc` reports as
  v0.13.1, which refuses it with exit 2 as the bash of v0.13.1 does. Once the corpus has the trees
  of v0.13.x, the bash of the newest tree refuses it too: this ticket adds both rows back as
  `--hand-off README.md`, and the comment above them goes.

## Acceptance criteria

- [ ] Given the corpus with the three pins, when `scripts/check-parity.sh` runs every shard, then it
  passes: no difference in findings, exits, reports, or branch scenarios.
- [ ] Given `tests/parity/releases.tsv`, when the harness compares the template's trees, then every
  function and library that changed at v0.13.0, v0.13.1, or v0.13.2 stands in a row with its
  release or a reason, and `tests/releases.rs` passes.
- [ ] Given the action references sensor of v0.13.1 at its new path, when the harness runs it, then
  it compares it with `nuc sense action-refs` as on v0.12.0.
- [ ] Given the gate rows and the variants that name no trees, when the harness runs on the pins,
  then each is scoped to the trees before v0.13.x or agrees on the pins.
- [ ] Given a `source ../../lib/<file>` line the blob list leaves out, when
  `scripts/check-parity.sh` checks the list, then it fails and names it.

## Read first

- Touches: `tests/parity/corpus.toml`, `tests/parity/releases.tsv`, `scripts/check-parity.sh`,
  `scripts/test-check-parity.sh`, `scripts/lib/sensor-parity.sh`, `scripts/lib/branch-parity.sh`,
  `scripts/lib/gate-parity.sh`, `tests/parity/branches.tsv`, `tests/parity/gates.tsv`,
  `tests/parity/gate-scenarios.sh`, `tests/parity/variants.tsv`, `tests/parity/sensors.tsv`,
  `tests/releases.rs`
- `docs/adr/TEST-parity-corpus-from-v0-11.md`: *Decision*, clauses 1 to 5;
  `docs/adr/API-sensors-ported-while-git-only.md`: *Release* and *Parity*;
  `docs/adr/API-gate-reads-closed-runner-forms.md`: clause 11
- The header of `scripts/check-parity.sh` and of `tests/parity/corpus.toml`
- The seam: the parity harness and its self-test

## Blocked by

- docs/plan/nuc-v0-13/01-tracer-gate-reads-v0-13-runner.md
- docs/plan/nuc-v0-13/03-docs-rules-of-v0-13-0.md
- docs/plan/nuc-v0-13/04-docs-rules-leave-the-host-adapter.md
- docs/plan/nuc-v0-13/05-traceability-and-mode-of-host-scripts.md
- docs/plan/nuc-v0-13/06-plain-rules-and-binding-adrs-of-v0-13.md
- docs/plan/nuc-v0-13/07-revision-due-leaves-closed-specs-out.md
- docs/plan/nuc-v0-13/09-review-binding-reads-the-hand-off-commit.md
- docs/plan/nuc-v0-13/10-readiness-message-per-release.md

## Mode

with the human: DEV-one-agent-one-ticket allows no unattended work, and the harness holds the
parity of every gate. The stop: where a pin shows a difference that no port of tickets 03 to 09
covers and no reason explains, the session leaves the pin out, writes the difference here, and
hands off.
