# DEV-mutants-sensor-runs-on-instruction: The review reads the mutants of the lines a change adds under `src/` that survive the tests, from a sensor over cargo-mutants pinned in the Dev Container

- **Status:** 🟡 proposed
- **Date:** 2026-12-28
- **Deciders:** Markus Brigl
- **Applies to:** `scripts/sensor-surviving-mutants.sh`, `scripts/test-sensor-surviving-mutants.sh`, the table `[[check]]` of the self-test in `nuc.toml`, `.devcontainer/install-cargo-mutants.sh`, `scripts/test-install-cargo-mutants.sh`, the installer's line in `.devcontainer/devcontainer.json`, the step of `.agents/skills/review/SKILL.md` that names the sensor, and the directory `target/mutants/`
- **Supersedes:**
  [DEV-review-reads-mutants-on-instruction](DEV-review-reads-mutants-on-instruction.md)

## Context

This ADR carries the decision of DEV-review-reads-mutants-on-instruction over word for word, with
one change. It names the template's ADR that kept the checks in bash by topic, as *the bash ADR*,
and not by its identifier. Template release v0.16.0 superseded that ADR by `NUC-checks-run-by-nuc`,
and v0.17.0 deletes its file. From then on, `docs/adr-refs` fails each mention of its identifier as
`unmatched`, and `docs/links` each link to its file. Neither reads a superseded ADR.

DEV-review-reads-mutants-on-instruction tells as history how v0.16.0 superseded the bash ADR, and
cites its clauses. A move of those mentions to `NUC-checks-run-by-nuc` by the map of v0.17.0 would
have the history read that `NUC-checks-run-by-nuc` supersedes `NUC-checks-run-by-nuc`. The clauses
keep their numbers, so a citation of a clause of DEV-review-reads-mutants-on-instruction moves to
the same clause here. Where DEV-review-reads-mutants-on-instruction named an ADR that a later change
superseded, outside its history, this ADR names its successor.

The maintainer decided on 2026-12-28 that the ADRs of this repository that tell its supersession as
history are superseded, not reworded in place (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of DEV-review-reads-mutants-on-instruction, as it stood, but
for the bash ADR named by topic.

This ADR carries the decision of DEV-review-reads-mutants-outside-gate over word for word, with the
changes below. That record drew three things from the bash ADR: the sensor's place outside
the gate, as an extension of its clause 7; a sensor that does not fail on what it counts, its clause
4; and the self-tests that the hooks and CI run, its clause 5. Template release v0.16.0 supersedes
the bash ADR by `NUC-checks-run-by-nuc`, and v0.17.0 deletes its file. The map of the notes
of v0.16.0 moves clause 7 to clause 5 of `NUC-checks-run-by-nuc`, clause 4 to its clause 4, and
clauses 5 and 6 to its clause 3. It does not carry the third kind of clause 7, a sensor that costs a
full run of the checks, nor the naming `sensor-*.sh` and the header form of clause 4.

`NUC-checks-run-by-nuc §5` keeps two kinds of the template's scripts on instruction, and its
clause 6 binds only the scripts of the template's skills, library, and adapter. Its Latitude frees a
project's scripts outside those paths. So no clause of the base is left for this ADR to extend:
this repository decides by itself that its sensor runs on instruction, and how the sensor is named
and headed. Clause 5 and the Enforcement change, and a clause 9 is added.

The maintainer decided on 2026-12-27 that a change of a clause of an ADR in force of this
repository is a supersession, not a narrowing (NUC-decisions-are-proposed-then-accepted §6).

The rest of this section is the context of DEV-review-reads-mutants-outside-gate, as it stood.

This ADR carries every clause of DEV-review-reads-surviving-mutants. It changes how the sensor
stays out of the gate and what the review reads beside it. That record named the sensor on an
`# On instruction:` line of `scripts/check-all.sh`. Template release v0.15.0 drops that runner.
`nuc gate` runs the list `nuc` carries and the checks `nuc.toml` declares, and nothing else. A
script that no table `[[check]]` declares does not run in the gate.

The rest of this section is the context of DEV-review-reads-surviving-mutants, with the names of
the runner and of the ADRs that superseded others moved.

The reviews of `nuc-v0-13` found their weightiest findings by mutants, which each reviewer built by
hand. In thirteen of its 21 tickets a review found a refusal or a reading that no test decided:
tickets 01, 04, 07, 08, 09, 12, 14 (twice), 15, 16, 17 (twice), 18, 19, and 20. Most of these
findings came from a mutant that survived the suite. The reviewers cloned the repository under
`/tmp` for their mutants. During review 1 of ticket 17 the volume was full, so every mutant ended in
a failed build, and the review could not verify its findings. In ticket 21 a round of mutants ran
against a stale build. It restored files with an older modification time, and every mutant ran
again.

[OPS-unrun-lines-as-declared-check](OPS-unrun-lines-as-declared-check.md) answered the same evidence
of 2026-11-22 with a sensor of the lines no test runs. A mutant that survives changes a line the
tests run, and no assertion fails. That sensor cannot see it. Its *Context* names mutants found by
hand as its cause, and they stayed the main cause. Its *Alternatives* left mutation testing of the
diff to a design revision that finds the undecided lines still costly; the revision of 2026-12-17
found them so. A test that does not decide a refusal lets a check pass where it should not, which is
what Q-1 of [`docs/SPECIFICATION.md`](../SPECIFICATION.md) forbids.

cargo-mutants mutates the functions of a Rust crate, runs its tests once per mutant, and names
each mutant the tests do not catch. With `--in-diff <file>` it mutates only the lines a diff
adds. It is MIT-licensed. Its release v27.1.0 of 2026-06-02 carries archives for Linux x86_64
(glibc), macOS x86_64, and Windows x86_64, each with a SHA-256 digest on the release page. It
carries none for Linux on aarch64 and no static musl build. `cargo install --locked` builds it
from source with its own `Cargo.lock`, 123 crates. Those crates pass through neither `deny.toml`
nor `cargo audit`, since
[OPS-crates-pass-deny-and-audit](OPS-crates-pass-deny-and-audit.md) leaves the tools of this
repository out of its scope. A pinned archive brings one binary whose bytes the checksum holds,
and whose crates no check of this repository reads.

**The cost, measured on the session's machine** (24 cores, 30 GB of memory, the Dev Container on
x86_64 Linux), on 2026-12-19:

- `cargo install --locked` of cargo-mutants 27.1.0 into a directory under `.scratch/`: 16 s.
- `cargo mutants --in-diff` over the diff of ticket 01 of the revision of 2026-12-17, `git diff
  1ff88b0 68deb76 -- src`, in a clone at `68deb76`, one job: 70 mutants in 410 s. The baseline
  took 9 s to build and 25 s to test. 46 mutants were caught, 22 did not build, and 2 survived,
  both `&&` turned into `||` in `src/shell/mod.rs`. Review 1 of that ticket, at `68deb76`, did
  not name them.
- The diff adds 471 lines and removes 329 in eleven files under `src/`.

The cost grows with the lines a change adds, by about one test run per mutant. A full run of
the checks took 1130 s on the same machine on 2026-12-19. The run over ticket 01
costs less than that. A larger change costs more.

The same measurement found two things a run inside the repository needs:

- The tests read the repository through git, as `tests/adr_citations.rs` does. cargo-mutants
  copies the tree without `.git` unless it is given `--copy-vcs true`. Without it, git in the copy
  found the enclosing repository and read its `HEAD`, and the baseline failed.
- cargo-mutants places its copies in the system's temporary directory, and the tests build their
  fixtures there ([TEST-fixtures-keep-own-home](TEST-fixtures-keep-own-home.md)). With `TMPDIR`
  under the repository, a fixture lay inside a git working tree, and
  `outside_a_repository_it_refuses` of `tests/check.rs` failed. Cargo's `[env]` table, set by
  `--config env.TMPDIR.value="/tmp"` and `--config env.TMPDIR.force=true`, gave the tests the
  system's directory again, and the baseline passed.

Clause 4 of the bash ADR made a sensor a script that does not fail on what it counts. Clause 7 of
the bash ADR kept three kinds of script out of the gate and `checks.yml`, run on a human's
instruction. It admitted a sensor that costs a full run of the checks or more. This one costs less
on a small change and more on a large one. So the clause as written kept it in the gate on a small
change. The superseded record extended the clause by a fourth kind, narrowed to this one sensor.

[OPS-toolchain-checks-declared-for-gate](OPS-toolchain-checks-declared-for-gate.md), the toolchain
ADR, leaves mutation testing to this ADR. A design revision called for it. The `review` skill
already hands the reviewer the output of the sensors the toolchain ADR names under *Sensors, by
kind*.

[OPS-dev-container-pins-and-reaches §2](OPS-dev-container-pins-and-reaches.md) pins a tool
the checks run the same in the container and in CI. No job of CI runs this sensor, so that clause
does not reach it, and clause 6 of the bash ADR asked CI only for the self-tests.

[DEV-one-agent-one-ticket](DEV-one-agent-one-ticket.md) has a fresh session review each change by
the `review` skill.

The maintainer chose, on 2026-12-18: cargo-mutants, "pinned in the Dev Container and CI" as
`.devcontainer/install-cargo-llvm-cov.sh` pins cargo-llvm-cov; the lines a change adds under `src/`;
a step the `review` skill names, outside the gate and CI, so the gate keeps its
time; its build and copies under the repository's ignored directories, one run at a time; and a
report of the surviving mutants that never fails.

This ADR departs from that answer in one point: CI runs the installer's self-test and installs
nothing, since no job of CI runs the sensor. The maintainer confirmed this on 2026-12-19. On the
same day the maintainer decided the machines the release has no archive for. The installer builds
the pinned version there, and the creation of the container never fails on it.

## Decision

We will have the `review` skill name a sensor of the mutants that survive in the lines a change
adds under `src/`.

1. **What it reports:** `scripts/sensor-surviving-mutants.sh` runs `cargo mutants --in-diff` on
   the diff under `src/`. The diff is the one the sensor of the unrun lines reads. Its base is the
   merge base with the remote's `main`, or a base the sensor is given. The sensor prints one line
   per mutant that survives, as cargo-mutants names it, and a count. Caught mutants, mutants that
   do not build, and timeouts it does not print.
2. **Its exits:** it exits 0 whatever it reports. It exits 2, naming the cause, where cargo-mutants
   is missing or the baseline fails. It reports nothing then (Q-1).
3. **Where it runs:** the `review` skill names it as a step. The implementer runs it before the
   hand-off. Its report is among the reviewer's inputs, beside the output of
   `nuc gate --verbose`. A review that sees fixes is handed a new run.
4. **Not in the gate:** no table `[[check]]` of `nuc.toml` declares the sensor, so it runs on
   instruction ([API-toml-names-no-gate-workflows §4](API-toml-names-no-gate-workflows.md)). No job
   of `checks.yml` runs it. Its self-test `scripts/test-sensor-surviving-mutants.sh` is a check
   `nuc.toml` declares, which the hooks and CI run (`NUC-checks-run-by-nuc §3`).
5. **On instruction, by this repository's own rule:** the `review` skill names some sensors of
   this repository whose run grows with the change. Such a sensor runs outside the gate and
   `checks.yml`. No clause of the base decides where a script of this repository outside the paths
   of `NUC-checks-run-by-nuc §6` runs, so this rule extends none. This ADR names one such sensor,
   the one of clause 1. Another takes an ADR of its own.
6. **Its directories:** its copies and its build live under `target/mutants/`. Its output lives
   there too. It runs one job, and the sensor's own lock on that directory refuses a second run.
7. **The copies:** it passes `--copy-vcs true`, so git in a copy reads the copy's repository. It
   gives the tests the system's temporary directory through Cargo's `[env]`.
8. **The tool:** `.devcontainer/install-cargo-mutants.sh` installs cargo-mutants at one version.
   Where the release has an archive for the machine, it downloads it. It refuses an archive whose
   SHA-256 is not the one it holds, as `.devcontainer/install-cargo-llvm-cov.sh` does. Where the
   release has none, it builds the same version with `cargo install --locked`. The version stands
   in the installer alone. `.devcontainer/devcontainer.json` runs it on creation, as an entry of
   its own in `postCreateCommand`. Its failure, such as a failed download or build, names its cause
   and does not fail the creation of the container. The sensor then exits 2 until the tool is
   installed. CI runs its self-test and no install.
9. **Its name and header:** the sensor is `scripts/sensor-surviving-mutants.sh`, and its self-test
   `scripts/test-sensor-surviving-mutants.sh` stands beside it. By that name
   `traceability/sensor-tests` reads the self-test as a sensor's
   (API-sensor-tests-cite-checks-adr). The first line of its header comment reads `# Sensor:
   surviving mutants (<this ADR>).` It says what the sensor counts, and that it reports and never
   fails on it.

**Out of scope:**
- mutants of the bash under `scripts/`, and of lines outside `src/`;
- a threshold, a gate, or a failure on a survivor;
- which survivor the implementer answers with a test and which it names in the hand-off, which
  [`AGENTS.md` §5](../../AGENTS.md#5-quality-bar--definition-of-done) leaves to the review.

## Latitude

None.

## Alternatives considered

- **Move the mentions by the map of v0.17.0** — the take-up's way for a citation of a clause of the
  bash ADR. But DEV-review-reads-mutants-on-instruction tells how v0.16.0 superseded the bash ADR,
  and the moved text would read that `NUC-checks-run-by-nuc` supersedes `NUC-checks-run-by-nuc`.
- **Reword DEV-review-reads-mutants-on-instruction in place** — no new identifier, and no marker
  moves. But a decision in force of this repository changes only by a supersession
  (NUC-decisions-are-proposed-then-accepted §6).
- **Name the bash ADR in a code span** — the text keeps its identifier, and no check reads it. But a
  code span is an example, not a citation (NUC-adrs-are-named-by-category §6), and a reader looks in
  vain for the ADR it names.
- **No tool at all, mutants by hand as today** — nothing to install and nothing to pin. But the
  reviews of `nuc-v0-13` found most of their weightiest findings this way, in thirteen of 21
  tickets. A reviewer finds a survivor only where it thinks to try one. A clone under `/tmp`
  failed on a full volume in ticket 17, and a stale build re-ran every mutant in ticket 21.
- **A check `nuc.toml` declares** — each change would see its survivors before it is handed
  off. But each run of the checks and each push would pay a test run per mutant, 410 s on
  ticket 01 beside 1130 s for the run. A large change would cost more than the run itself, which
  clause 7 of the bash ADR kept out of the checks, and which clause 5 keeps out of them now.
- **A job of CI** — the gate keeps its time locally. But a session reads it only after pushing,
  past the review it would save. `NUC-checks-run-by-nuc §3` also keeps CI and the local gate
  alike.
- **Failing on a survivor** — a survivor would block until a test catches it. But some mutants
  are equivalent: they change nothing the program does, and no test can catch them. A gate would
  need a list of exceptions to defend. Clause 2 keeps it from failing on what it counts, as
  `NUC-checks-run-by-nuc §4` keeps the template's sensors.
- **Every mutant of `src/`** — finds the survivors older work left behind. But it costs a test run
  for each of the crate's mutants on every change, and reports what the change did not touch.
- **Copies under `/tmp`, as the reviewers made them** — no option needed for the tests' temporary
  directory. But `/tmp` filled during ticket 17, and copies there outlive the session unseen.
- **Copies under `.scratch/`** — ignored as `target/` is. But `.scratch/` holds a session's notes
  and hand-offs, and `cargo clean` leaves it as it is.
- **`--in-place` in the working tree** — no copy at all. But it edits the files of the session's
  tree while it runs, and an interrupted run leaves a mutant there.
- **`cargo install --locked` on every machine** — one way for all, and arm64 included. But the
  container would build 123 crates at each creation, which
  [OPS-unrun-lines-sensor-in-toml](OPS-unrun-lines-sensor-in-toml.md) declined for
  cargo-llvm-cov.
  Clause 8 builds them only where no archive exists.
- **The archive alone, exit 2 elsewhere** — no build from source at all. But on Linux arm64, which
  Q-4 names and an Apple host runs the container as, the creation of the container would fail, or
  the sensor would stay missing until installed by hand.
- **The installer in CI as well, as for cargo-llvm-cov** — the maintainer's first answer. But no
  job runs the sensor, so CI would download a tool on each run that nothing uses. The self-test
  decides the installer without it.
- **An extension of `NUC-checks-run-by-nuc §5`, as the superseded record extended
  clause 7 of the bash ADR** — the base would keep deciding every script that runs on
  instruction.
  But that clause binds the template's scripts alone, and the Latitude of `NUC-checks-run-by-nuc`
  frees this repository's. An extension would narrow nothing a check reads.
- **The sensor named through the toolchain ADR** — the `review` skill already hands the reviewer the
  sensors that the toolchain ADR names, so the skill shipped by the template would stay unedited.
  But that ADR's sensors run in the gate, and this one does not. The maintainer chose a step of the
  `review` skill.

## Sources / Prior art

- The release notes of template release v0.17.0, with the map of the bash ADR, read at its tag on
  2026-12-28.
- cargo-mutants — <https://mutants.rs/> and <https://github.com/sourcefrog/cargo-mutants>: the
  options `--in-diff`, `--copy-vcs`, `--jobs`, `--in-place`, and `--cargo-arg`, the output
  directory and its lock, and the release v27.1.0 with its assets and digests, read on
  2026-12-19.
- Cargo's `[env]` configuration and `--config` —
  <https://doc.rust-lang.org/cargo/reference/config.html#env>.
- The run over the diff of ticket 01 of the revision of 2026-12-17, on 2026-12-19, measured as
  the Context names it.
- The reviews of the tickets of `nuc-v0-13`, and the ticket *Propose how a review finds surviving
  mutants* of the revision of 2026-12-17.
- [OPS-unrun-lines-sensor-in-toml](OPS-unrun-lines-sensor-in-toml.md) and
  `.devcontainer/install-cargo-llvm-cov.sh`, the pattern of a pinned installer.

## Consequences

- Positive: a session sees which lines its tests run without deciding, before a reviewer does,
  and writes the test then. The reviewer reads survivors instead of building them. The copies live
  in one place under `target/`, one run at a time, and `cargo clean` removes them. The gate keeps
  its time.
- Negative / trade-offs: one more tool in the Dev Container, whose crates no check of this
  repository reads. The checksum holds the bytes of one release, not how they were built. On a
  machine without an archive, the container builds 123 crates from crates.io at creation, held by
  the tool's `Cargo.lock` alone, and no checksum of this repository holds the binary. A run
  costs about one test run per mutant, 410 s on a change of 471 added lines, on top of the
  checks. Outside the Dev Container the sensor exits 2 until the tool is installed by hand.
  The edited `review` skill is a file of the template, which each take-up of a template release
  carries the step over into. The toolchain ADR does not name this sensor among its sensors by
  kind. An equivalent mutant survives every time, and the hand-off names it. A
  survivor in a line the change only moved is reported as the change's.
- Follow-ups: whether a later release of cargo-mutants ships an archive for Linux on aarch64; naming
  the sensor among the sensors by kind of the toolchain ADR.

## Enforcement

`scripts/test-sensor-surviving-mutants.sh` cites this ADR's identifier and
`NUC-checks-run-by-nuc`, which `traceability/sensor-tests` asks of it
(API-sensor-tests-cite-checks-adr). It
runs the sensor with a stand-in of `cargo` on `PATH` that reports one caught mutant and one that
survives. It fails unless the sensor names the second alone and exits 0. It fails unless
`.agents/skills/review/SKILL.md` names `scripts/sensor-surviving-mutants.sh`. The stand-in records
its arguments. The self-test fails unless they carry `--in-diff`, `--copy-vcs true`, an output under
`target/mutants`, one job, and the `env.TMPDIR` configuration. It also runs the sensor with a
stand-in that lacks `mutants`, and one whose baseline fails. It fails unless each ends with exit 2.

`scripts/test-install-cargo-mutants.sh` cites this ADR. It fails on an archive whose SHA-256 is not
the pinned one. It runs the installer for a machine without an archive, with a stand-in of
`cargo`. It fails unless the stand-in is asked for `install --locked` at the pinned version. A test
of the Dev Container's configuration cites this ADR. It fails unless the installer runs as an entry
of its own in `postCreateCommand`, and a failed run of it leaves the creation to pass.

**Not mechanically decidable:** that the implementer runs the sensor before the hand-off, and that
the reviewer reads its report. The header of clause 9 is held by review too: no rule of `nuc` reads
it. No check sees a session's order of work or what a reviewer reads;
the review of each change finds a hand-off without the report.
