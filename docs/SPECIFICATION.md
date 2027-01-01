# Specification — nuc-tools

> The **specification** of this project: the problem it solves, where it is going, and what has to
> be true for it to have succeeded, written in the vocabulary of [`GLOSSARY.md`](GLOSSARY.md). It
> is the **constitution**: every Architecture Decision Record in [`adr/`](adr/) derives from it and
> must not contradict it
> ([NUC-decisions-are-proposed-then-accepted §7](adr/NUC-decisions-are-proposed-then-accepted.md)).

## Problem

Up to template release v0.15.0, every project derived from the NUC template carried its own copy
of the template's mechanics: about 11,000 lines of bash in checks, sensors, git hooks, the ADR
index merge driver, and the scripts run by hand. Their maintainers and the agents working in them
lived with four costs:

- **Fixes did not propagate.** A defect fixed in one copy stayed in every other: the leak of
  `GIT_DIR` from a git hook into the self-tests was fixed in one derived repository and still
  present in the others.
- **Taking up a template release was a manual checklist.** For v0.5.0 it was ten steps, worked
  by hand in each project.
- **The checks were not portable.** They needed bash 4.4 or later and GNU tools, which macOS and
  Windows lack outside the Dev Container.
- **Every project paid for the template's own tests.** The template's self-tests ran in each
  project's `check-all` and CI, although they test the template, not the project.

From v0.16.0 on the template ships no bash, and `nuc` carries its mechanics. The costs return
wherever a project copies a mechanic back into its tree, or `nuc` lags a template release: each
release the template cuts must reach every derived project through one update of `nuc`.

## Mission

Make the NUC template's checks, hooks, and migrations a dependency that is fixed once and updated
by version, not a copy maintained per project, and evolve the template itself, so that what a
derived project carries is only what it needs to work, and every finding of a project comes back as
a fix in a release.

## Vision

A derived project carries only the template's rules and a thin shim per hook; a fix reaches it
with a Dependabot update, taking up a template release is one `nuc upgrade` plus the judgment
calls it lists, and the checks behave the same on Linux, macOS, and Windows without bash. The
template ships only rules for projects; how it is planned, paced, and budgeted lives in nuc-tools,
and a project reports to hivevm/nuc without knowing more.

## Strategy

`nuc` ported the bash scripts one by one, each proved by a parity harness against the bash of the
matching template release, on the template and on derived repositories. The bash scripts stayed
in the template up to v0.15.0, which ships the list `nuc` carries in their place. From v0.16.0 on
no release ships bash: the harness is retired, and the copies of the fixture tables of the last
runner of v0.15.0 are the record of the bash. A script `nuc` did not port left with them, the
shell lint among them; a project that wants one keeps its copy or declares the check in
`nuc.toml`. The hooks run `nuc` for every check of a release from v0.19.0 on. Each later
template release is taken up into `nuc`, as a release of `nuc` that knows it, before a derived
project takes it up.

## Goals / Success Criteria

Acceptance criteria a test can decide, where it helps in the form *When <trigger>, the system
shall <response>*. Each starts with a bold `G-n`, which a test cites with `Verifies: G-n`. Until
that test exists the criterion is pending work, and the traceability check lists it
([NUC-decisions-cite-tests §5](adr/NUC-decisions-cite-tests.md)). Identifiers are never reused.
Only a normalization renumbers them
([NUC-decisions-cite-tests §1](adr/NUC-decisions-cite-tests.md)).

1. **G-1** — When a derived project runs `nuc check` on a tree of template release v0.19.0 or
   later, it reports the findings the bash checks of the last runner of v0.15.0 report on the same
   tree, as Q-2 holds them, or refuses a tree the bash would read otherwise than by its bytes, or a
   tree of an earlier release (Q-1).
2. **G-2** — When git runs a hook, the shim in `.githooks/` hands over to `nuc hook <name>`,
   which refuses or passes exactly as the bash hook of the last runner of v0.15.0 does, and
   refuses a tree of an earlier release than v0.19.0; a `hook/` rule that ports no bash hook
   refuses only where `nuc.toml` lists it, as its ADR decides; a hook runs its check through
   `nuc gate`.
3. **G-3** — When git merges `docs/adr/README.md`, `nuc` writes the index both sides imply, or
   stops with a conflict when both sides changed its prose.
4. **G-4** — When a project takes up a template release, `nuc upgrade` writes into the working
   tree every migration the two releases and the project's tree decide, lists each judgment as a
   finding, and exits 0 without one and 1 with one.
5. **G-5** — When the `nuc` binary is older than the project's `nuc.toml` requires, every hook and
   check fails closed with a message naming how to install it. When it is missing, the hooks refuse
   a commit or a merge on `main` and a push to the remote's `main`, and pass everything else
   without running a check. Each refusal, and each pass but that of a ref update, names how to
   install it.
6. **G-6** — When a check fails, its output names a stable rule ID and its location, `file:line`,
   the ref a hook guards, or the commit a pull request carries, and `nuc explain <id>` gives the
   reason. The output cites each `NUC-` clause by its home in force, as template releases from the
   floor on hold it: the `NUC-` ADR that holds the clause, or its home in nuc-tools where the
   clause moved there.
7. **G-7** — When a check runs with `--format json` or `--format sarif`, it reports the same
   findings as its text output.
8. **G-8** — When a maintainer hands off a change, `nuc measure` prints the tokens the harness's
   sessions on that branch read and wrote, each request counted toward the branch its message
   names, or stops with exit 2 where it cannot read them.
9. **G-9** — When a project runs `nuc sense <name>` for a sensor of the template that needs only
   git, on a tree of template release v0.19.0 or later, it prints the report its contract test
   expects, which the bash sensor of the last runner of v0.15.0 printed on a twin of that tree, or
   stops with exit 2 where it cannot decide or the release is earlier, configuration of the
   caller's environment that names no command aside.
10. **G-10** — When a maintainer runs `nuc branch ready`, `nuc branch drop`, or
    `nuc branch claim <ticket> [<remote>]`, it leaves the refs, `HEAD`, the index, the working
    tree, the remote's refs, and the standard output as the ADR of its command decides, runs no
    hook of the repository it runs in, and stops with exit 2 where it cannot decide.
11. **G-11** — When a user, a shim, or a CI job runs `nuc gate`, it runs the list `nuc` carries
    for the release the tree is read as, the latest at or before its own, and for `unreleased` the
    newest; it runs the checks `nuc.toml` declares too, and fails where one of them fails or where
    no step of the workflow runs it; and it stops with exit 2 where it cannot decide.
12. **G-12** — When a maintainer runs `nuc sense repo-settings`, it reports each setting of the
    host's repository that differs from *Repository settings* of `CONTRIBUTING.md`, as the
    template's script of v0.18.0 reported it, and each of Dependabot alerts and Dependabot security
    updates that is not on, starting `gh` as its one program beside git, and stops with exit 2
    where `gh` is missing or cannot resolve the repository.
13. **G-13** — When a session runs `nuc setup --open` or `nuc setup --close` on a project's tree, it
    lists what the template setup still leaves open, or closes it, as the core's and the GitHub
    adapter's setup scripts of v0.18.0 did together, and stops with exit 2 on a tree that still
    ships either script.
14. **G-14** — When the template cuts a release, `nuc` already carries its list, its migrations,
    and its take-up, so that a derived project takes it up by one update of `nuc` and one
    `nuc upgrade`.
15. **G-15** — When `nuc upgrade` runs on a twin of a derived project, the tree passes `nuc gate`
    once the project has done the judgments `nuc upgrade` lists. The release notes name no step
    beyond them, but the update of `nuc` of G-14 and the hand work an accepted ADR of this
    repository names.
16. **G-16** — When the template cuts a release, no file of its tree and no clause of a `NUC-` ADR
    binds only the template's own repository; the release line, the take-up, and the channel for
    findings aside. *(Guards the cut; may be dropped once it decides nothing.)*
17. **G-17** — When an issue of the template-finding form is open in hivevm/nuc at a template
    release, nuc-tools has recorded on it a plan that takes it up, or the reason it declines it.

## Quality Goals

The few properties that drive decisions, in priority order. Every ADR weighs its *Consequences*
against them. Each has a measure concrete enough to settle a disagreement and starts with a bold
`Q-n`, cited like a goal. Security goals, what the system must never do, belong here, derived
from the threats below.

- **Q-1** — Integrity of the gates: a check or hook never passes when it could not decide, but for
  a hook without `nuc`, which G-5 decides. For each class of failure — git missing or failing, an
  unreadable or malformed input, an unknown rule, an internal error or panic — a fixture shows a
  non-zero exit and a message naming the cause; on every case of the copied fixture tables, `nuc`
  exits 0 only where the bash reported no finding of a ported rule.
- **Q-2** — Agreement with the record of the bash: on every case of the copied fixture tables of
  the last runner of v0.15.0, each pinned by its blob, `nuc` reports the keys, subjects, and exit
  the case expects. A case that does not agree is listed with its cause: pending on a ticket, not
  ported, or decided by an accepted ADR of this repository that changes the check.
- **Q-3** — Supply chain: every release artifact carries a SHA-256 checksum and a
  build-provenance attestation that `gh attestation verify` accepts; `cargo deny check` and
  `cargo audit` pass on every pull request, and every ignored advisory names its reason.
- **Q-4** — Portability: the full test suite passes in CI on Linux x64, Linux arm64, macOS, and
  Windows x64, with no bash on the `PATH` of the process under test, but for the tests of the
  checks `nuc.toml` declares, which put bash on the `PATH` of the process under test. A hook git
  for Windows runs gets the bash git bundles, and only the checks a shim runs when `nuc hook`
  answers 3 or 4, and the checks `nuc.toml` declares, may use it.
- **Q-5** — Hook latency: `nuc hook reference-transaction` adds at most 2 ms median per call over
  a no-op hook on Linux x64, measured over 1,000 updates of a branch other than `main`; an update
  of `main` is measured and reported beside it.
- **Q-6** — Compatibility: a tool update never turns a green project red. Every case of the copied
  fixture tables and every contract fixture that passes with the last release of `nuc` passes with
  the new one under an unchanged `nuc.toml` and template release, but where an accepted ADR of this
  repository names the change; a new check ships off, and only a template release turns it on.
- **Q-7** — No execution of repository content: fixtures carrying content that would run if
  interpreted leave a canary file uncreated after every command but `nuc gate`, but for the hooks of
  the remote that `nuc branch claim` pushes to, which run as they run for the script's push
  (API-command-line-explains-clauses). `nuc gate` executes only the checks `nuc.toml` declares,
  each spawned directly and never through a shell. A fixture leaves
  the canary uncreated and shows a non-zero exit where a declared check names its program by a path,
  or as a `.bat` or `.cmd` on Windows, or carries an argument a shell would read. Where an empty or
  relative entry of the `PATH` holds a program of the declared name that would write it, the canary
  stays uncreated.
- **Q-8** — Writes stay inside: across the test suite, no file outside the repository and its
  git directory is created or changed, but for the refs and objects the push of
  `nuc branch claim` hands the remote it names. `nuc gate` writes only its lock, inside the git
  directory unless the user names another place; what a process it spawns writes is that
  process's own, and the fixtures' processes write inside the repository, so the measure holds.
- **Q-9** — One repository: with `GIT_DIR`, `GIT_WORK_TREE`, `GIT_INDEX_FILE`, and
  `GIT_CONFIG_PARAMETERS` set to a decoy repository, every command leaves the decoy untouched and
  reports on the repository it was pointed at; a hook that would decide on the git state does not
  decide where it is handed a git directory other than the one it finds, a reference transaction
  that touches no `main` passes as it would without the decoy, and the merge driver merges the
  files git names it in the repository git runs it in.
- **Q-10** — No token disclosure: a canary token in the environment and in the git configuration
  appears in no output of `nuc` and in no file it writes. What a process `nuc gate` spawns prints
  is that process's own, and `nuc gate` passes it on unchanged.
- **Q-11** — No network in checks, hooks, and take-ups: with network access blocked, every check
  `nuc` runs in-process and every hook reports the same findings as with it, but for what a process
  `nuc gate` spawns, and `nuc upgrade` writes the same files and lists the same findings.
- **Q-12** — Reads stay inside: no command of `nuc` reads a file or lists a directory of the tree
  that resolves outside the repository; a fixture whose link, symbolic link, or listed path leads a
  read outside shows exit 2 and a message naming it. `nuc remap` shows exit 1 there, since its
  exit 2 means references left (API-remap-lists-what-it-leaves). A test of existence, as the
  bash's `-e`, follows the path and reads nothing. Git's own configuration, attribute, and exclude
  files are git's to read. Outside the repository, `nuc` reads only what an ADR in force names:
  `nuc measure` the transcripts of a harness in one directory, where a symbolic link shows exit 2 as
  in the tree (API-reads-outside-measure-alone), and `nuc remap` the one map file its argument names
  (API-remap-lists-what-it-leaves §3).
- **Q-13** — The rule text a session of a derived project starts from, as `nuc sense rule-load`
  counts it, does not grow from one template release to the next but by a rise the maintainer
  accepted; each release names its figure.
- **Q-14** — Across the derived projects, the median review rounds and fresh tokens per hand-off,
  as `nuc sense work-measures` reads them, do not rise from one template release to the next; each
  release names both. For scale: from template v0.13 to v0.17/v0.18 the median fresh tokens per
  hand-off fell from about 537k to 116-196k, and the rounds from 3.16 to 1.5-2.2.
- **Q-15** — A derived project needs at most one take-up of a minor in 14 days, and a patch only
  where it fixes a check or a hook. *(OPS-template-pace-suspended-until-asked §1, and
  NUC-template-work-is-paced §2 from the project's side.)* Suspended since 2026-12-31 with the
  pace of template releases, by the maintainer's decision on nuc-tools#300; it holds again once
  that pace resumes.

## Non-Goals

What this project explicitly does not try to do.

- **No rules in the tool.** `AGENTS.md`, the ADRs, and the skills of the template stay the
  source of every rule a derived project follows; `nuc` decides only what is mechanical and makes
  no judgment — no review, no design revision, no ADR content. A rule that binds only the
  template's own repository is stated by an `OPS-` ADR of this repository instead
  (OPS-nuc-tools-governs-the-template). For every release from v0.16.0 on, an ADR of this
  repository decides how a check decides its rule; the template's `NUC-` clause, or for a rule of
  the template's repository alone its `OPS-` home, states the duty and names the rule's key.
- **No agent- or editor-specific mechanism.** Enforcement runs through git hooks and CI only,
  so it holds for every agent and every human alike. An LSP or MCP front end is a later
  option, never the enforcement path. `nuc measure` reads one harness's transcripts to report a
  cost; it enforces nothing.
- **No release automation for projects.** How a derived project releases is the template's
  ADR on releases, not this tool's.
- **No writes beyond the repository without a human's instruction.** `nuc` pushes nothing,
  writes nothing to GitHub, and applies no repository settings unless a human explicitly
  instructs it; the one push it makes is the claim of a ticket, which a harness ADR may grant as a
  standing instruction; sensors only read. A lock the user places elsewhere with `NUC_GATE_LOCK`,
  and what a process `nuc gate` spawns writes, are the user's.
- **No network access in checks, hooks, and take-ups,** except in a sensor that names it, and in
  a process `nuc gate` spawns.

## Constraints

What the solution has to live with regardless of the better choice: platforms, standards,
systems to interoperate with, limits of time, budget, and team. A constraint not written here is
rediscovered as a rejected alternative in an ADR.

- **Language:** Rust stable, with the toolchain pinned.
- **Runtime dependency:** the git CLI, spawned as a process rather than linked through
  libgit2, so that `nuc` behaves exactly as git does. `nuc gate` also spawns the programs the
  checks a project declares name.
- **Distribution formats:** GitHub Releases, the Dev Container Feature specification, and
  GitHub Actions.
- **Consumer:** the NUC template (`hivevm/nuc`) and the projects derived from it, coupled to
  `nuc` by a minimum version in their `nuc.toml`.
- **Migration:** done with v0.16.0, the first release that ships no bash. `nuc` runs each check of
  a release from v0.19.0 on in-process, where `nuc.toml` turns on its rules; a project declares in
  `nuc.toml` each check it keeps that `nuc` does not port, the shell lint among them.
- **Team:** one maintainer; agents work the tickets, and the maintainer reviews and decides.

## Threats & Forbidden Actions

The assets, the actors who threaten them, and the trust boundaries between the parts. Then what
the system must never do, regardless of what a task asks. A prohibition not written here does not
exist for an agent. One a test can decide is restated as a `Q-n`, so that it is verified.

- **Assets:** the gates — checks and hooks — of every project derived from the template; those
  repositories, their trees, git directories, and refs; the tokens present in the environments
  `nuc` runs in, such as CI's; and the transcripts of a harness, which hold its sessions' prompts,
  code, and tool output.
- **Actors and trust boundaries:**
  - *The supply chain:* a compromised dependency, or a compromised build or release pipeline,
    reaches every derived project through its hooks and CI. The boundary is the published
    artifact.
  - *Repository content:* ADR files, Markdown, YAML, and `nuc.toml` are untrusted input, since
    they may come from a fork's pull request. The boundary is every parser of `nuc`. What
    `nuc gate` executes is trusted as the hooks of the checkout are: it runs only where a user,
    a shim, or a job of CI calls it, and a job that runs it as the gate of a change runs a released
    `nuc` and holds no secret and no write access.
  - *The inherited environment:* variables git sets for hooks, such as `GIT_DIR` and
    `GIT_CONFIG_PARAMETERS`, can point `nuc` and the git it spawns at another repository or
    another configuration. The boundary is the environment of every process `nuc` starts.
  - *Harness transcripts:* the lines a harness writes, read by `nuc measure`, are untrusted and
    private. The boundary is the adapter of each harness, which reads numbers and names and lets no
    other text out: a subagent's type and description, the names of tools and skills, and session
    identifiers, as API-reads-outside-measure-alone allows.
- The system shall never execute repository content, but as Q-7 allows for `nuc gate` and for the
  hooks of the remote that `nuc branch claim` pushes to (Q-7).
- The system shall never write outside the repository and its git directory, but as Q-8 allows
  (Q-8).
- The system shall never act on a repository other than the one it was pointed at (Q-9).
- The system shall never print or store a token, but as Q-10 allows `nuc gate` to pass on what
  it spawns (Q-10).
- The system shall never read through the tree outside the repository (Q-12).
- The system shall never pass when it could not decide (Q-1).

## Assumptions

What is believed true today and would invalidate the decisions above if it turned out false:
expected scale, the shape of the data, who operates the result, which dependency stays
maintained.

- The fixture tables of the last runner of v0.15.0 record what the bash decided, and no later
  release changes them: the template ships no bash from v0.16.0 on.
- Projects run the checks, sensors, and hooks of `nuc` from template release v0.19.0 on. A
  project on an earlier release takes up v0.19.0 with `nuc` 0.16.15 first, a project before
  v0.16.0 with `nuc` 0.15.0 before that, or pins `nuc` 0.16.15 until it does; `nuc upgrade` takes
  up a project from v0.19.0 on. `nuc check`, `nuc sense`, and `nuc branch` decide a tree of
  v0.19.0 or later and refuse an earlier one (Q-1).
- A git CLI is present wherever `nuc` runs, and its output is stable across the versions in use;
  a git before 2.45.0 does not decide a partial clone (SEC-git-transport-on-users-route).
- `nuc` reads the template release a project carries from the `Template release` line of its
  README, and that line keeps the form the template's rule `docs/template-release` holds.
- The template keeps its rules in `AGENTS.md`, the ADRs, and the skills.
- Claude Code keeps its transcripts as JSON Lines under a directory it names for the working tree,
  as its release 2.1.325 does; where a later release changes either, `nuc measure` stops with exit
  2 until its adapter follows.
- The targets of Q-4 build with the pinned Rust toolchain, and an arm64 build serves the macOS
  users, so no x64 build for macOS is released.
